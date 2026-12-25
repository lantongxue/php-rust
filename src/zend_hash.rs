#[repr(C)]
pub struct _zend_function_entry {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_ini_entry {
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
#[repr(C)]
pub struct _zend_vm_stack {
    _private: [u8; 0],
}
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{__m128i, _mm_cmpeq_epi8, _mm_setzero_si128, _mm_storeu_si128};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{__m128i, _mm_cmpeq_epi8, _mm_setzero_si128, _mm_storeu_si128};

// __m128i_u is the unaligned 128-bit vector type from emmintrin.h
// (typedef __m128i __m128i_u); c2rust used it without defining it.
pub type __m128i_u = __m128i;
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
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc2(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
        copy_size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _ferealloc2(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
        copy_size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_mm_delayed_error_or_panic(delay: bool, format: *const ::core::ffi::c_char, ...);
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn gc_remove_from_buffer(ref_0: *mut zend_refcounted);
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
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
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_hash_key {
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_hash_key = _zend_hash_key;
pub type merge_checker_func_t = Option<
    unsafe extern "C" fn(
        *mut HashTable,
        *mut zval,
        *mut zend_hash_key,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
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
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
pub type apply_func_args_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        ::core::ffi::c_int,
        ::core::ffi::VaList,
        *mut zend_hash_key,
    ) -> ::core::ffi::c_int,
>;
pub type bucket_compare_func_t =
    Option<unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int>;
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const MAX_LENGTH_OF_LONG: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_MASK: uint32_t = -(2 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const HT_MAX_SIZE: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_INFO_MASK: ::core::ffi::c_uint = 0xfffffc00 as ::core::ffi::c_uint;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_NULL: ::core::ffi::c_int = IS_NULL | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_ARRAY: ::core::ffi::c_int = IS_ARRAY;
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
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
pub unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
pub unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_delref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_delref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_init(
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
pub unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub unsafe extern "C" fn zend_string_equals_cstr(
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
pub unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && crate::zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
pub unsafe extern "C" fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong);
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong);
        }
    } else if crate::zend_type_core::value_is_nonzero(len) {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
}
pub const HASH_UPDATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const HASH_ADD: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const HASH_UPDATE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_ADD_NEW: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const HASH_ADD_NEXT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const HASH_LOOKUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const HASH_FALLIBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const HASH_FLAG_HAS_EMPTY_IND: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const HASH_FLAG_MASK: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_STOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_iterators_update(
    mut ht: *const HashTable,
    mut from: HashPosition,
    mut to: HashPosition,
) {
    if (crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _zend_hash_iterators_update(ht, from, to);
    }
}
#[inline(always)]
pub unsafe extern "C" fn _zend_handle_numeric_str(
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
pub unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key as *mut zend_string);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
pub unsafe extern "C" fn i_zval_ptr_dtor(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int) {
        let mut ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if zend_gc_delref(&raw mut (*ref_0).gc) == 0 {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
}
pub const HT_POISONED_PTR: *mut HashTable =
    -(1 as ::core::ffi::c_int) as intptr_t as *mut HashTable;
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_find_ptr_lc(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut result: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut lc_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut use_heap: bool = false;
    use_heap = (len.wrapping_add(1 as size_t)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    lc_str = zend_str_tolower_copy(
        (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
            if 0 != 0 {
                if len.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if len.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if len.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if len.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if len.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if len.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if len.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if len.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if len.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if len.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if len.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if len.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if len.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if len.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if len.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if len.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if len.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if len.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if len.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if len.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if len.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if len.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if len.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if len.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if len.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if len.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if len.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if len.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if len.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if len.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(len.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(len.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(len.wrapping_add(1 as size_t))
            }
        } else {
            alloca_allocations.push(::std::vec::from_elem(
                0,
                len.wrapping_add(1 as size_t) as usize,
            ));
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut ::core::ffi::c_char,
        str,
        len,
    );
    result = zend_hash_str_find_ptr(ht, lc_str, len);
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(lc_str as *mut ::core::ffi::c_void);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_find_ptr_lc(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut result: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut lc_key: *mut zend_string = zend_string_tolower(key);
    result = zend_hash_find_ptr(ht, lc_key as *mut zend_string);
    zend_string_release(lc_key as *mut zend_string);
    return result;
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_check_size(mut nSize: uint32_t, mut fallible: bool) -> uint32_t {
    if nSize <= HT_MIN_SIZE as uint32_t {
        return HT_MIN_SIZE as uint32_t;
    } else if (nSize > 0x40000000 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error in zend_alloc.rs).
        let overflow_args: [u64; 3] = [
            nSize as u64,
            ::core::mem::size_of::<Bucket>() as u64,
            ::core::mem::size_of::<Bucket>() as u64,
        ];
        zend_mm_delayed_error_or_panic(
            fallible,
            b"Possible integer overflow in memory allocation (%u * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            overflow_args[0] as ::core::ffi::c_uint,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return 0 as uint32_t;
    }
    return (0x2 as uint32_t)
        << (nSize.wrapping_sub(1 as uint32_t).leading_zeros() as i32 ^ 0x1f as ::core::ffi::c_int);
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_finit_packed_ex(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if (zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        data = if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
    } else if ((*ht).nTableSize == 8 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        data = if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (8 as ::core::ffi::c_int as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (8 as ::core::ffi::c_int as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (8 as ::core::ffi::c_int as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (8 as ::core::ffi::c_int as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
    } else {
        data = if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
    }
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    (*ht).c2rust_unnamed.arData = (data as *mut ::core::ffi::c_char).offset(
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
    ) as *mut Bucket;
    (*ht).u.v.flags = (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint8_t;
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(-(2 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(-(1 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
    return SUCCESS;
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_init_packed_ex(mut ht: *mut HashTable) {
    zend_hash_real_finit_packed_ex(ht, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_finit_mixed_ex(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut nSize: uint32_t = (*ht).nTableSize;
    if (zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        data = if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && crate::zend_type_core::ptr_is_absent(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    } else if (nSize == 8 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        data = if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (8 as ::core::ffi::c_int as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                            .wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (8 as ::core::ffi::c_int as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                        .wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (8 as ::core::ffi::c_int as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                                .wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (8 as ::core::ffi::c_int as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                                .wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (8 as ::core::ffi::c_int as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((-(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t)
                            .wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && crate::zend_type_core::ptr_is_absent(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        (*ht).nTableMask = -(8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as uint32_t;
        (*ht).c2rust_unnamed.arData = (data as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        (*ht).u.v.flags = HASH_FLAG_STATIC_KEYS as uint8_t;
        let mut xmm0: __m128i = _mm_setzero_si128();
        xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
        _mm_storeu_si128(
            (data as *mut uint32_t).offset(0 as ::core::ffi::c_int as int32_t as isize)
                as *mut uint32_t as *mut __m128i_u,
            xmm0,
        );
        _mm_storeu_si128(
            (data as *mut uint32_t).offset(4 as ::core::ffi::c_int as int32_t as isize)
                as *mut uint32_t as *mut __m128i_u,
            xmm0,
        );
        _mm_storeu_si128(
            (data as *mut uint32_t).offset(8 as ::core::ffi::c_int as int32_t as isize)
                as *mut uint32_t as *mut __m128i_u,
            xmm0,
        );
        _mm_storeu_si128(
            (data as *mut uint32_t).offset(12 as ::core::ffi::c_int as int32_t as isize)
                as *mut uint32_t as *mut __m128i_u,
            xmm0,
        );
        return SUCCESS;
    } else {
        data = if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && crate::zend_type_core::ptr_is_absent(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    (*ht).nTableMask = nSize.wrapping_add(nSize).wrapping_neg();
    (*ht).c2rust_unnamed.arData = (data as *mut ::core::ffi::c_char).offset(
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
    ) as *mut Bucket;
    (*ht).u.flags = HASH_FLAG_STATIC_KEYS as uint32_t;
    let mut p: *mut ::core::ffi::c_char = (*ht)
        .c2rust_unnamed
        .arHash
        .offset((*ht).nTableMask as int32_t as isize)
        as *mut uint32_t as *mut ::core::ffi::c_char;
    let mut size: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
    if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        memset(
            p as *mut ::core::ffi::c_void,
            HT_INVALID_IDX as ::core::ffi::c_int,
            size,
        );
    } else {
        let mut xmm0_0: __m128i = _mm_setzero_si128();
        xmm0_0 = _mm_cmpeq_epi8(xmm0_0, xmm0_0);
        loop {
            _mm_storeu_si128(p as *mut __m128i_u, xmm0_0);
            _mm_storeu_si128(
                p.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            _mm_storeu_si128(
                p.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            _mm_storeu_si128(
                p.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            p = p.offset(64 as ::core::ffi::c_int as isize);
            size = size.wrapping_sub(64 as size_t);
            if !(crate::zend_type_core::value_is_nonzero(size)) {
                break;
            }
        }
    }
    return SUCCESS;
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_init_mixed_ex(mut ht: *mut HashTable) {
    zend_hash_real_finit_mixed_ex(ht, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_finit_ex(
    mut ht: *mut HashTable,
    mut packed: bool,
    mut fallible: bool,
) -> zend_result {
    if packed {
        return zend_hash_real_finit_packed_ex(ht, fallible);
    } else {
        return zend_hash_real_finit_mixed_ex(ht, fallible);
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_real_init_ex(mut ht: *mut HashTable, mut packed: bool) {
    zend_hash_real_finit_ex(ht, packed, false_0 != 0);
}
static mut uninitialized_bucket: [uint32_t; 2] = [HT_INVALID_IDX, HT_INVALID_IDX];
#[no_mangle]
pub static mut zend_empty_array: HashTable = _zend_array {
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
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_finit_int(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut pDestructor: dtor_func_t,
    mut persistent: bool,
    mut fallible: bool,
) -> zend_result {
    zend_gc_set_refcount(&raw mut (*ht).gc, 1 as uint32_t);
    (*ht).gc.u.type_info = (GC_ARRAY
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            (GC_PERSISTENT | GC_NOT_COLLECTABLE) << GC_FLAGS_SHIFT
        } else {
            0 as ::core::ffi::c_int
        })) as uint32_t;
    (*ht).u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*ht).nTableMask = HT_MIN_MASK;
    (*ht).c2rust_unnamed.arData = (&raw const uninitialized_bucket as *mut ::core::ffi::c_char)
        .offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
    (*ht).nNumUsed = 0 as uint32_t;
    (*ht).nNumOfElements = 0 as uint32_t;
    (*ht).nInternalPointer = 0 as uint32_t;
    (*ht).nNextFreeElement = ZEND_LONG_MIN as zend_long;
    (*ht).pDestructor = pDestructor;
    (*ht).nTableSize = zend_hash_check_size(nSize, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && (crate::zend_type_core::value_is_zero((*ht).nTableSize)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return SUCCESS;
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_init_int(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut pDestructor: dtor_func_t,
    mut persistent: bool,
) {
    _zend_hash_finit_int(ht, nSize, pDestructor, persistent, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_hash_init(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut pDestructor: dtor_func_t,
    mut persistent: bool,
) {
    _zend_hash_init_int(ht, nSize, pDestructor, persistent);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_new_array_0() -> *mut HashTable {
    let mut ht: *mut HashTable = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init_int(
        ht,
        HT_MIN_SIZE as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn _zend_fnew_array_0() -> *mut HashTable {
    let mut ht: *mut HashTable = (if 1 as ::core::ffi::c_int != 0 {
        _femalloc(::core::mem::size_of::<HashTable>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    if crate::zend_type_core::ptr_is_absent(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<HashTable>();
    }
    if (_zend_hash_finit_int(
        ht,
        8 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _efree(ht as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<HashTable>();
    }
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_new_array_singleton() -> *mut HashTable {
    let mut ht: *mut HashTable = _zend_new_array_0();
    (*ht).nTableSize = 1 as uint32_t;
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn _zend_new_array(mut nSize: uint32_t) -> *mut HashTable {
    let mut ht: *mut HashTable = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init_int(
        ht,
        nSize,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn _zend_fnew_array(mut nSize: uint32_t) -> *mut HashTable {
    let mut ht: *mut HashTable = (if 1 as ::core::ffi::c_int != 0 {
        _femalloc(::core::mem::size_of::<HashTable>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    if crate::zend_type_core::ptr_is_absent(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<HashTable>();
    }
    if (_zend_hash_finit_int(
        ht,
        nSize,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _efree(ht as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<HashTable>();
    }
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_new_pair(
    mut val1: *const zval,
    mut val2: *const zval,
) -> *mut HashTable {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ht: *mut HashTable = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init_int(
        ht,
        HT_MIN_SIZE as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    (*ht).nNextFreeElement = 2 as zend_long;
    (*ht).nNumOfElements = (*ht).nNextFreeElement as uint32_t;
    (*ht).nNumUsed = (*ht).nNumOfElements;
    zend_hash_real_init_packed_ex(ht);
    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
    let mut _z1: *mut zval = zv;
    let mut _z2: *const zval = val1;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    zv = zv.offset(1);
    let mut _z1_0: *mut zval = zv;
    let mut _z2_0: *const zval = val2;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_packed_fgrow(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    if (*ht).nTableSize >= HT_MAX_SIZE as uint32_t {
        // Round 19: explicit integer args (see zend_mm_delayed_error in zend_alloc.rs).
        let overflow_args: [u64; 3] = [
            (*ht).nTableSize.wrapping_mul(2 as uint32_t) as u64,
            ::core::mem::size_of::<Bucket>() as u64,
            ::core::mem::size_of::<Bucket>() as u64,
        ];
        zend_mm_delayed_error_or_panic(
            fallible,
            b"Possible integer overflow in memory allocation (%u * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            overflow_args[0] as ::core::ffi::c_uint,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return FAILURE;
    }
    let mut newTableSize: uint32_t = (*ht).nTableSize.wrapping_mul(2 as uint32_t);
    let mut newData: *mut ::core::ffi::c_void = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_realloc(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
            (newTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _ferealloc2(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
            (newTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                ),
        )
    } else {
        _erealloc2(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
            (newTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                ),
        )
    };
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(newData.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    (*ht).c2rust_unnamed.arData = (newData as *mut ::core::ffi::c_char).offset(
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
    ) as *mut Bucket;
    (*ht).nTableSize = newTableSize;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_packed_grow(mut ht: *mut HashTable) {
    zend_hash_packed_fgrow(ht, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_init(mut ht: *mut HashTable, mut packed: bool) {
    zend_hash_real_init_ex(ht, packed);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_finit(
    mut ht: *mut HashTable,
    mut packed: bool,
    mut fallible: bool,
) -> zend_result {
    return zend_hash_real_finit_ex(ht, packed, fallible);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_init_packed(mut ht: *mut HashTable) {
    zend_hash_real_init_packed_ex(ht);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_finit_packed(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    return zend_hash_real_finit_packed_ex(ht, fallible);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_init_mixed(mut ht: *mut HashTable) {
    zend_hash_real_init_mixed_ex(ht);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_real_finit_mixed(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    return zend_hash_real_finit_mixed_ex(ht, fallible);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_fconvert_packed_to_hash(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    let mut new_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut old_data: *mut ::core::ffi::c_void =
        ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
            -(((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize),
        ) as *mut ::core::ffi::c_void;
    let mut src: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
    let mut dst: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut i: uint32_t = 0;
    let mut nSize: uint32_t = (*ht).nTableSize;
    new_data = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(
            (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    } else if 0 != 0 {
        if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (nSize as size_t)
            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
            .wrapping_add(
                (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else {
            _emalloc_huge(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }
    } else {
        _emalloc(
            (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    };
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(new_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    (*ht).u.flags &= !HASH_FLAG_PACKED as uint32_t;
    (*ht).nTableMask = (*ht)
        .nTableSize
        .wrapping_add((*ht).nTableSize)
        .wrapping_neg();
    (*ht).c2rust_unnamed.arData = (new_data as *mut ::core::ffi::c_char).offset(
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
    ) as *mut Bucket;
    dst = (*ht).c2rust_unnamed.arData;
    i = 0 as uint32_t;
    while i < (*ht).nNumUsed {
        let mut _z1: *mut zval = &raw mut (*dst).val;
        let mut _z2: *const zval = src;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*dst).h = i as zend_ulong;
        (*dst).key = ::core::ptr::null_mut::<zend_string>();
        dst = dst.offset(1);
        src = src.offset(1);
        i = i.wrapping_add(1);
    }
    if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        free(old_data);
    } else {
        _efree(old_data);
    };
    zend_hash_rehash(ht);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_packed_to_hash(mut ht: *mut HashTable) {
    zend_hash_fconvert_packed_to_hash(ht, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_to_packed(mut ht: *mut HashTable) {
    let mut new_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut old_data: *mut ::core::ffi::c_void =
        ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
            -(((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize),
        ) as *mut ::core::ffi::c_void;
    let mut src: *mut Bucket = (*ht).c2rust_unnamed.arData;
    let mut dst: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: uint32_t = 0;
    new_data = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(
            ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    } else if 0 != 0 {
        if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 8 as size_t
        {
            _emalloc_8()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 16 as size_t
        {
            _emalloc_16()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 24 as size_t
        {
            _emalloc_24()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 32 as size_t
        {
            _emalloc_32()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 40 as size_t
        {
            _emalloc_40()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 48 as size_t
        {
            _emalloc_48()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 56 as size_t
        {
            _emalloc_56()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 64 as size_t
        {
            _emalloc_64()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 80 as size_t
        {
            _emalloc_80()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 96 as size_t
        {
            _emalloc_96()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 112 as size_t
        {
            _emalloc_112()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 128 as size_t
        {
            _emalloc_128()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 160 as size_t
        {
            _emalloc_160()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 192 as size_t
        {
            _emalloc_192()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 224 as size_t
        {
            _emalloc_224()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 256 as size_t
        {
            _emalloc_256()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 320 as size_t
        {
            _emalloc_320()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 384 as size_t
        {
            _emalloc_384()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 448 as size_t
        {
            _emalloc_448()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 512 as size_t
        {
            _emalloc_512()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 640 as size_t
        {
            _emalloc_640()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 768 as size_t
        {
            _emalloc_768()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 896 as size_t
        {
            _emalloc_896()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else {
            _emalloc_huge(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }
    } else {
        _emalloc(
            ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        )
    };
    (*ht).u.flags |= (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t;
    (*ht).nTableMask = HT_MIN_MASK;
    (*ht).c2rust_unnamed.arData = (new_data as *mut ::core::ffi::c_char).offset(
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
    ) as *mut Bucket;
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(-(2 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(-(1 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
    dst = (*ht).c2rust_unnamed.arPacked as *mut zval;
    i = 0 as uint32_t;
    while i < (*ht).nNumUsed {
        let mut _z1: *mut zval = dst;
        let mut _z2: *const zval = &raw mut (*src).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        dst = dst.offset(1);
        src = src.offset(1);
        i = i.wrapping_add(1);
    }
    if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        free(old_data);
    } else {
        _efree(old_data);
    };
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_fextend(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut packed: bool,
    mut fallible: bool,
) -> zend_result {
    if crate::zend_type_core::value_is_zero(nSize) {
        return SUCCESS;
    }
    if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if nSize > (*ht).nTableSize {
            let mut newTableSize: uint32_t = zend_hash_check_size(nSize, fallible);
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && (crate::zend_type_core::value_is_zero(newTableSize)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            (*ht).nTableSize = newTableSize;
        }
        let mut status: zend_result = zend_hash_real_finit(ht, packed, fallible);
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && (status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            return FAILURE;
        }
    } else if packed {
        if nSize > (*ht).nTableSize {
            let mut newTableSize_0: uint32_t = zend_hash_check_size(nSize, fallible);
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && (crate::zend_type_core::value_is_zero(newTableSize_0)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            let mut new_data: *mut ::core::ffi::c_void = if zval_gc_flags((*ht).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                __zend_realloc(
                    ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                        -(((*ht).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                            as isize),
                    ) as *mut ::core::ffi::c_void,
                    (newTableSize_0 as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _ferealloc2(
                    ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                        -(((*ht).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                            as isize),
                    ) as *mut ::core::ffi::c_void,
                    (newTableSize_0 as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_add(
                            ((*ht).nNumUsed as size_t)
                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                        ),
                )
            } else {
                _erealloc2(
                    ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                        -(((*ht).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                            as isize),
                    ) as *mut ::core::ffi::c_void,
                    (newTableSize_0 as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_add(
                            ((*ht).nNumUsed as size_t)
                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                        ),
                )
            };
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && crate::zend_type_core::ptr_is_absent(new_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            (*ht).c2rust_unnamed.arData = (new_data as *mut ::core::ffi::c_char).offset(
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize,
            ) as *mut Bucket;
            (*ht).nTableSize = newTableSize_0;
        }
    } else if nSize > (*ht).nTableSize {
        let mut new_data_0: *mut ::core::ffi::c_void =
            ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut old_data: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        let mut old_buckets: *mut Bucket = (*ht).c2rust_unnamed.arData;
        nSize = zend_hash_check_size(nSize, fallible);
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && (crate::zend_type_core::value_is_zero(nSize)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        new_data_0 = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && crate::zend_type_core::ptr_is_absent(new_data_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        (*ht).nTableSize = nSize;
        (*ht).nTableMask = (*ht)
            .nTableSize
            .wrapping_add((*ht).nTableSize)
            .wrapping_neg();
        (*ht).c2rust_unnamed.arData = (new_data_0 as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        memcpy(
            (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            old_buckets as *const ::core::ffi::c_void,
            (::core::mem::size_of::<Bucket>() as size_t).wrapping_mul((*ht).nNumUsed as size_t),
        );
        if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(old_data);
        } else {
            _efree(old_data);
        };
        zend_hash_rehash(ht);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_fextend(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut packed: bool,
) -> zend_result {
    return _zend_hash_fextend(ht, nSize, packed, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_extend(
    mut ht: *mut HashTable,
    mut nSize: uint32_t,
    mut packed: bool,
) {
    _zend_hash_fextend(ht, nSize, packed, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_discard(mut ht: *mut HashTable, mut nNumUsed: uint32_t) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut nIndex: uint32_t = 0;
    arData = (*ht).c2rust_unnamed.arData;
    p = arData.offset((*ht).nNumUsed as isize);
    end = arData.offset(nNumUsed as isize);
    (*ht).nNumUsed = nNumUsed;
    while p != end {
        p = p.offset(-1);
        if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            continue;
        }
        (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_sub(1);
        nIndex = ((*p).h | (*ht).nTableMask as zend_ulong) as uint32_t;
        *(arData as *mut uint32_t).offset(nIndex as int32_t as isize) = (*p).val.u2.next;
    }
}
pub unsafe extern "C" fn zend_array_recalc_elements(mut ht: *const HashTable) -> uint32_t {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num: uint32_t = (*ht).nNumOfElements;
    let mut __ht: *const HashTable = ht;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            val = _z;
            if zval_get_type(val) as ::core::ffi::c_int == IS_INDIRECT {
                if (crate::zend_type_core::value_is_zero(zval_get_type((*val).value.zv) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    num = num.wrapping_sub(1);
                }
            }
        }
        _p = _p.offset(1);
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn zend_array_count(mut ht: *mut HashTable) -> uint32_t {
    let mut num: uint32_t = 0;
    if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        num = zend_array_recalc_elements(ht);
        if ((*ht).nNumOfElements == num) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*ht).u.flags &= !HASH_FLAG_HAS_EMPTY_IND as uint32_t;
        }
    } else if (ht == &raw mut executor_globals.symbol_table) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        num = zend_array_recalc_elements(ht);
    } else {
        num = zend_hash_num_elements(ht);
    }
    return num;
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_get_valid_pos(
    mut ht: *const HashTable,
    mut pos: HashPosition,
) -> HashPosition {
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        while pos < (*ht).nNumUsed
            && zval_get_type((*ht).c2rust_unnamed.arPacked.offset(pos as isize) as *mut zval)
                as ::core::ffi::c_int
                == IS_UNDEF
        {
            pos = pos.wrapping_add(1);
        }
    } else {
        while pos < (*ht).nNumUsed
            && zval_get_type(&raw mut (*(*ht).c2rust_unnamed.arData.offset(pos as isize)).val)
                as ::core::ffi::c_int
                == IS_UNDEF
        {
            pos = pos.wrapping_add(1);
        }
    }
    return pos;
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_get_current_pos(mut ht: *const HashTable) -> HashPosition {
    return _zend_hash_get_valid_pos(ht, (*ht).nInternalPointer as HashPosition);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_pos(mut ht: *const HashTable) -> HashPosition {
    return _zend_hash_get_current_pos(ht);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_pos_ex(
    mut ht: *const HashTable,
    mut pos: HashPosition,
) -> HashPosition {
    return _zend_hash_get_valid_pos(ht, pos);
}
pub unsafe extern "C" fn zend_hash_remove_iterator_copies(mut idx: uint32_t) {
    let mut iterators: *mut HashTableIterator = executor_globals.ht_iterators;
    let mut iter: *mut HashTableIterator = iterators.offset(idx as isize);
    let mut next_idx: uint32_t = (*iter).next_copy;
    while next_idx != idx {
        let mut cur_idx: uint32_t = next_idx;
        let mut cur_iter: *mut HashTableIterator = iterators.offset(cur_idx as isize);
        next_idx = (*cur_iter).next_copy;
        (*cur_iter).next_copy = cur_idx;
        zend_hash_iterator_del(cur_idx);
    }
    (*iter).next_copy = idx;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterator_add(
    mut ht: *mut HashTable,
    mut pos: HashPosition,
) -> uint32_t {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
    let mut end: *mut HashTableIterator = iter.offset(executor_globals.ht_iterators_count as isize);
    let mut idx: uint32_t = 0;
    if !((*ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*ht).u.v.nIteratorsCount =
            ((*ht).u.v.nIteratorsCount as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint8_t;
    }
    while iter != end {
        if crate::zend_type_core::ptr_is_absent((*iter).ht.is_null()) {
            (*iter).ht = ht;
            (*iter).pos = pos;
            idx =
                iter.offset_from(executor_globals.ht_iterators) as ::core::ffi::c_long as uint32_t;
            (*iter).next_copy = idx;
            if idx.wrapping_add(1 as uint32_t) > executor_globals.ht_iterators_used {
                executor_globals.ht_iterators_used = idx.wrapping_add(1 as uint32_t);
            }
            return idx;
        }
        iter = iter.offset(1);
    }
    if executor_globals.ht_iterators
        == &raw mut executor_globals.ht_iterators_slots as *mut HashTableIterator
    {
        executor_globals.ht_iterators = (if 0 != 0 {
            if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<HashTableIterator>() as usize).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as usize,
            ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<HashTableIterator>() as size_t).wrapping_mul(
                        executor_globals
                            .ht_iterators_count
                            .wrapping_add(8 as uint32_t) as size_t,
                    ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<HashTableIterator>() as size_t).wrapping_mul(
                        executor_globals
                            .ht_iterators_count
                            .wrapping_add(8 as uint32_t) as size_t,
                    ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<HashTableIterator>() as size_t).wrapping_mul(
                    executor_globals
                        .ht_iterators_count
                        .wrapping_add(8 as uint32_t) as size_t,
                ),
            )
        }) as *mut HashTableIterator;
        memcpy(
            executor_globals.ht_iterators as *mut ::core::ffi::c_void,
            &raw mut executor_globals.ht_iterators_slots as *mut HashTableIterator
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<HashTableIterator>() as size_t)
                .wrapping_mul(executor_globals.ht_iterators_count as size_t),
        );
    } else {
        executor_globals.ht_iterators = _erealloc(
            executor_globals.ht_iterators as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<HashTableIterator>() as size_t).wrapping_mul(
                executor_globals
                    .ht_iterators_count
                    .wrapping_add(8 as uint32_t) as size_t,
            ),
        ) as *mut HashTableIterator;
    }
    iter = executor_globals
        .ht_iterators
        .offset(executor_globals.ht_iterators_count as isize);
    executor_globals.ht_iterators_count = executor_globals
        .ht_iterators_count
        .wrapping_add(8 as uint32_t);
    (*iter).ht = ht;
    (*iter).pos = pos;
    memset(
        iter.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<HashTableIterator>() as size_t).wrapping_mul(7 as size_t),
    );
    idx = iter.offset_from(executor_globals.ht_iterators) as ::core::ffi::c_long as uint32_t;
    (*iter).next_copy = idx;
    executor_globals.ht_iterators_used = idx.wrapping_add(1 as uint32_t);
    return idx;
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_iterator_find_copy_pos(
    mut idx: uint32_t,
    mut ht: *mut HashTable,
) -> bool {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators.offset(idx as isize);
    let mut next_idx: uint32_t = (*iter).next_copy;
    if (next_idx != idx) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut copy_iter: *mut HashTableIterator = ::core::ptr::null_mut::<HashTableIterator>();
        while next_idx != idx {
            copy_iter = executor_globals.ht_iterators.offset(next_idx as isize);
            if (*copy_iter).ht == ht {
                if crate::zend_type_core::ptr_is_present((*iter).ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && ((*iter).ht != -(1 as ::core::ffi::c_int) as intptr_t as *mut HashTable)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    && !((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int
                        == 0xff as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                {
                    (*(*iter).ht).u.v.nIteratorsCount =
                        ((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int) as uint8_t;
                }
                if !((*ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    (*ht).u.v.nIteratorsCount = ((*ht).u.v.nIteratorsCount as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int)
                        as uint8_t;
                }
                (*iter).ht = (*copy_iter).ht;
                (*iter).pos = (*copy_iter).pos;
                zend_hash_remove_iterator_copies(idx);
                return true_0 != 0;
            }
            next_idx = (*copy_iter).next_copy;
        }
        zend_hash_remove_iterator_copies(idx);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterator_pos(
    mut idx: uint32_t,
    mut ht: *mut HashTable,
) -> HashPosition {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators.offset(idx as isize);
    if ((*iter).ht != ht) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && !zend_hash_iterator_find_copy_pos(idx, ht)
    {
        if crate::zend_type_core::ptr_is_present((*iter).ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && ((*iter).ht != -(1 as ::core::ffi::c_int) as intptr_t as *mut HashTable)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            && !((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int
                == 0xff as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            (*(*iter).ht).u.v.nIteratorsCount =
                ((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as uint8_t;
        }
        if !((*ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            (*ht).u.v.nIteratorsCount = ((*ht).u.v.nIteratorsCount as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as uint8_t;
        }
        (*iter).ht = ht;
        (*iter).pos = _zend_hash_get_current_pos(ht);
    }
    return (*iter).pos;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterator_pos_ex(
    mut idx: uint32_t,
    mut array: *mut zval,
) -> HashPosition {
    let mut ht: *mut HashTable = (*array).value.arr as *mut HashTable;
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators.offset(idx as isize);
    if ((*iter).ht != ht) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && !zend_hash_iterator_find_copy_pos(idx, ht)
    {
        if crate::zend_type_core::ptr_is_present((*iter).ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && ((*iter).ht != -(1 as ::core::ffi::c_int) as intptr_t as *mut HashTable)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            && !((*ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            (*(*iter).ht).u.v.nIteratorsCount =
                ((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as uint8_t;
        }
        if (zend_gc_refcount(&raw mut (*ht).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(ht) as *mut zend_array;
            let mut __z: *mut zval = array;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*ht).gc);
            iter = executor_globals.ht_iterators.offset(idx as isize);
            ht = (*array).value.arr as *mut HashTable;
        }
        if !((*ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            (*ht).u.v.nIteratorsCount = ((*ht).u.v.nIteratorsCount as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as uint8_t;
        }
        (*iter).ht = ht;
        (*iter).pos = _zend_hash_get_current_pos(ht);
    }
    return (*iter).pos;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterator_del(mut idx: uint32_t) {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators.offset(idx as isize);
    if crate::zend_type_core::ptr_is_present((*iter).ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && ((*iter).ht != -(1 as ::core::ffi::c_int) as intptr_t as *mut HashTable)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        && !((*(*iter).ht).u.v.nIteratorsCount as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        (*(*iter).ht).u.v.nIteratorsCount = ((*(*iter).ht).u.v.nIteratorsCount
            as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as uint8_t;
    }
    (*iter).ht = ::core::ptr::null_mut::<HashTable>();
    if ((*iter).next_copy != idx) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_hash_remove_iterator_copies(idx);
    }
    if idx
        == executor_globals
            .ht_iterators_used
            .wrapping_sub(1 as uint32_t)
    {
        while crate::zend_type_core::value_is_positive(idx)
            && (*executor_globals
                .ht_iterators
                .offset(idx.wrapping_sub(1 as uint32_t) as isize))
            .ht
            .is_null()
        {
            idx = idx.wrapping_sub(1);
        }
        executor_globals.ht_iterators_used = idx;
    }
}
#[inline(never)]
pub unsafe extern "C" fn _zend_hash_iterators_remove(mut ht: *const HashTable) {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
    let mut end: *const HashTableIterator =
        iter.offset(executor_globals.ht_iterators_used as isize);
    while iter != end as *mut HashTableIterator {
        if (*iter).ht == ht as *mut HashTable {
            (*iter).ht = HT_POISONED_PTR;
        }
        iter = iter.offset(1);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_iterators_remove(mut ht: *const HashTable) {
    if (crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _zend_hash_iterators_remove(ht);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterators_lower_pos(
    mut ht: *const HashTable,
    mut start: HashPosition,
) -> HashPosition {
    let mut iter: *const HashTableIterator = executor_globals.ht_iterators;
    let mut end: *const HashTableIterator =
        iter.offset(executor_globals.ht_iterators_used as isize);
    let mut res: HashPosition = (*ht).nNumUsed as HashPosition;
    while iter != end {
        if (*iter).ht == ht as *mut HashTable {
            if (*iter).pos >= start && (*iter).pos < res {
                res = (*iter).pos;
            }
        }
        iter = iter.offset(1);
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn _zend_hash_iterators_update(
    mut ht: *const HashTable,
    mut from: HashPosition,
    mut to: HashPosition,
) {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
    let mut end: *const HashTableIterator =
        iter.offset(executor_globals.ht_iterators_used as isize);
    while iter != end as *mut HashTableIterator {
        if (*iter).ht == ht as *mut HashTable && (*iter).pos == from {
            (*iter).pos = to;
        }
        iter = iter.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_iterators_advance(
    mut ht: *const HashTable,
    mut step: HashPosition,
) {
    let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
    let mut end: *const HashTableIterator =
        iter.offset(executor_globals.ht_iterators_used as isize);
    while iter != end as *mut HashTableIterator {
        if (*iter).ht == ht as *mut HashTable {
            (*iter).pos = (*iter).pos.wrapping_add(step);
        }
        iter = iter.offset(1);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_find_bucket(
    mut ht: *const HashTable,
    mut key: *const zend_string,
) -> *mut Bucket {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    arData = (*ht).c2rust_unnamed.arData;
    nIndex = ((*key).h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    if (idx == -(1 as ::core::ffi::c_int) as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return ::core::ptr::null_mut::<Bucket>();
    }
    p = arData.offset(idx as isize);
    if ((*p).key == key as *mut zend_string) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    loop {
        if (*p).h == (*key).h
            && crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && zend_string_equal_content((*p).key, key as *const zend_string) as ::core::ffi::c_int
                != 0
        {
            return p;
        }
        idx = (*p).val.u2.next;
        if idx == HT_INVALID_IDX {
            return ::core::ptr::null_mut::<Bucket>();
        }
        p = arData.offset(idx as isize);
        if (*p).key == key as *mut zend_string {
            return p;
        }
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_str_find_bucket(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut h: zend_ulong,
) -> *mut Bucket {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    arData = (*ht).c2rust_unnamed.arData;
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = arData.offset(idx as isize);
        if (*p).h == h
            && crate::zend_type_core::ptr_is_present((*p).key.is_null())
            && crate::zend_type_core::value_is_nonzero(zend_string_equals_cstr((*p).key, str, len) as ::core::ffi::c_int)
        {
            return p;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<Bucket>();
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_index_find_bucket(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut Bucket {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    arData = (*ht).c2rust_unnamed.arData;
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = arData.offset(idx as isize);
        if (*p).h == h && crate::zend_type_core::ptr_is_absent((*p).key.is_null()) {
            return p;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<Bucket>();
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_add_or_update_i(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    let mut current_block: u64;
    let mut h: zend_ulong = 0;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    zend_string_hash_val(key as *mut zend_string);
    if ((*ht).u.flags
        & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut status: zend_result =
                zend_hash_real_finit_mixed(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 14153200107432721125;
        } else {
            let mut status_0: zend_result =
                zend_hash_fconvert_packed_to_hash(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status_0 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 1847472278776910194;
        }
    } else {
        if flag & HASH_ADD_NEW as uint32_t == 0 as uint32_t || crate::zend_type_core::value_is_nonzero(ZEND_DEBUG) {
            p = zend_hash_find_bucket(ht, key);
            if crate::zend_type_core::ptr_is_present(p.is_null()) {
                let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                    return &raw mut (*p).val;
                } else if crate::zend_type_core::flags_any_set(flag, HASH_ADD as uint32_t) {
                    if crate::zend_type_core::flags_are_clear(flag, HASH_UPDATE_INDIRECT as uint32_t) {
                        return ::core::ptr::null_mut::<zval>();
                    }
                    data = &raw mut (*p).val as *mut zval;
                    if zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT {
                        data = (*data).value.zv as *mut zval;
                        if zval_get_type(data) as ::core::ffi::c_int != IS_UNDEF {
                            return ::core::ptr::null_mut::<zval>();
                        }
                    } else {
                        return ::core::ptr::null_mut::<zval>();
                    }
                } else {
                    data = &raw mut (*p).val as *mut zval;
                    if crate::zend_type_core::flags_any_set(flag, HASH_UPDATE_INDIRECT as uint32_t)
                        && zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        data = (*data).value.zv as *mut zval;
                    }
                }
                if (*ht).pDestructor.is_some() {
                    (*ht).pDestructor.expect("non-null function pointer")(data as *mut zval);
                }
                let mut _z1: *mut zval = data;
                let mut _z2: *const zval = pData;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                return data;
            }
        }
        current_block = 1847472278776910194;
    }
    match current_block {
        1847472278776910194 => {
            if (*ht).nNumUsed >= (*ht).nTableSize {
                let mut _resize_status: zend_result =
                    zend_hash_do_fresize(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
                if (if 0 != 0 {
                    flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                } else {
                    1 as uint32_t
                }) != 0
                    && (_resize_status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    return -(1 as ::core::ffi::c_int) as *mut zval;
                }
            }
        }
        _ => {}
    }
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_string_addref(key as *mut zend_string);
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
    }
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    idx = fresh0;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    arData = (*ht).c2rust_unnamed.arData;
    p = arData.offset(idx as isize);
    (*p).key = key as *mut zend_string;
    h = (*key).h;
    (*p).h = h;
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    (*p).val.u2.next = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    *(arData as *mut uint32_t).offset(nIndex as int32_t as isize) = idx;
    if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
        (*p).val.u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = &raw mut (*p).val;
        let mut _z2_0: *const zval = pData;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    }
    return &raw mut (*p).val;
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_str_add_or_update_i(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut h: zend_ulong,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    let mut current_block: u64;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    if ((*ht).u.flags
        & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_hash_real_init_mixed(ht);
            current_block = 15385518885866819825;
        } else {
            zend_hash_packed_to_hash(ht);
            current_block = 13131896068329595644;
        }
    } else {
        if crate::zend_type_core::flags_are_clear(flag, HASH_ADD_NEW as uint32_t) {
            p = zend_hash_str_find_bucket(ht, str, len, h);
            if crate::zend_type_core::ptr_is_present(p.is_null()) {
                let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                    return &raw mut (*p).val;
                } else if crate::zend_type_core::flags_any_set(flag, HASH_ADD as uint32_t) {
                    if crate::zend_type_core::flags_are_clear(flag, HASH_UPDATE_INDIRECT as uint32_t) {
                        return ::core::ptr::null_mut::<zval>();
                    }
                    data = &raw mut (*p).val as *mut zval;
                    if zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT {
                        data = (*data).value.zv as *mut zval;
                        if zval_get_type(data) as ::core::ffi::c_int != IS_UNDEF {
                            return ::core::ptr::null_mut::<zval>();
                        }
                    } else {
                        return ::core::ptr::null_mut::<zval>();
                    }
                } else {
                    data = &raw mut (*p).val as *mut zval;
                    if crate::zend_type_core::flags_any_set(flag, HASH_UPDATE_INDIRECT as uint32_t)
                        && zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        data = (*data).value.zv as *mut zval;
                    }
                }
                if (*ht).pDestructor.is_some() {
                    (*ht).pDestructor.expect("non-null function pointer")(data as *mut zval);
                }
                let mut _z1: *mut zval = data;
                let mut _z2: *const zval = pData;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                return data;
            }
        }
        current_block = 13131896068329595644;
    }
    match current_block {
        13131896068329595644 => {
            if (*ht).nNumUsed >= (*ht).nTableSize {
                let mut _resize_status: zend_result =
                    zend_hash_do_fresize(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
                if (if 0 != 0 {
                    flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                } else {
                    1 as uint32_t
                }) != 0
                    && (_resize_status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    return -(1 as ::core::ffi::c_int) as *mut zval;
                }
            }
        }
        _ => {}
    }
    let fresh1 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    idx = fresh1;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    key = zend_string_init(
        str,
        len,
        crate::zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_PERSISTENT as uint32_t),
    ) as *mut zend_string;
    (*p).key = key as *mut zend_string;
    (*key).h = h;
    (*p).h = (*key).h;
    (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
    if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
        (*p).val.u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = &raw mut (*p).val;
        let mut _z2_0: *const zval = pData;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    }
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    return &raw mut (*p).val;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_add_or_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    if flag == HASH_ADD as uint32_t {
        return zend_hash_add(ht, key, pData);
    } else if flag == HASH_ADD_NEW as uint32_t {
        return zend_hash_add_new(ht, key, pData);
    } else if flag == HASH_UPDATE as uint32_t {
        return zend_hash_update(ht, key, pData);
    } else {
        return zend_hash_update_ind(ht, key, pData);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_add(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(ht, key, pData, HASH_ADD as uint32_t) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(ht, key, pData, HASH_UPDATE as uint32_t) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_fupdate(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(ht, key, pData, (HASH_UPDATE | HASH_FALLIBLE) as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_update_ind(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(
        ht,
        key,
        pData,
        (HASH_UPDATE | HASH_UPDATE_INDIRECT) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_add_new(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(ht, key, pData, HASH_ADD_NEW as uint32_t) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_fadd_new(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_add_or_update_i(ht, key, pData, (HASH_ADD_NEW | HASH_FALLIBLE) as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_lookup(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    return _zend_hash_add_or_update_i(
        ht,
        key,
        ::core::ptr::null_mut::<zval>(),
        HASH_LOOKUP as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_flookup(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    return _zend_hash_add_or_update_i(
        ht,
        key,
        ::core::ptr::null_mut::<zval>(),
        (HASH_LOOKUP | HASH_FALLIBLE) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_add_or_update(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    if flag == HASH_ADD as uint32_t {
        return zend_hash_str_add(ht, str, len, pData);
    } else if flag == HASH_ADD_NEW as uint32_t {
        return zend_hash_str_add_new(ht, str, len, pData);
    } else if flag == HASH_UPDATE as uint32_t {
        return zend_hash_str_update(ht, str, len, pData);
    } else {
        return zend_hash_str_update_ind(ht, str, len, pData);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_update(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut h: zend_ulong = zend_hash_func(str, len);
    return _zend_hash_str_add_or_update_i(ht, str, len, h, pData, HASH_UPDATE as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_update_ind(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut h: zend_ulong = zend_hash_func(str, len);
    return _zend_hash_str_add_or_update_i(
        ht,
        str,
        len,
        h,
        pData,
        (HASH_UPDATE | HASH_UPDATE_INDIRECT) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_add(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut h: zend_ulong = zend_hash_func(str, len);
    return _zend_hash_str_add_or_update_i(ht, str, len, h, pData, HASH_ADD as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_add_new(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut h: zend_ulong = zend_hash_func(str, len);
    return _zend_hash_str_add_or_update_i(ht, str, len, h, pData, HASH_ADD_NEW as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_add_empty_element(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    dummy.u1.type_info = IS_NULL as uint32_t;
    return zend_hash_index_add(ht, h, &raw mut dummy);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_add_empty_element(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    dummy.u1.type_info = IS_NULL as uint32_t;
    return zend_hash_add(ht, key, &raw mut dummy);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_add_empty_element(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    dummy.u1.type_info = IS_NULL as uint32_t;
    return zend_hash_str_add(ht, str, len, &raw mut dummy);
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_index_add_or_update_i(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    let mut current_block: u64;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::flags_any_set(flag, HASH_ADD_NEXT as uint32_t) && h == ZEND_LONG_MIN as zend_ulong {
        h = 0 as zend_ulong;
    }
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if flag & (HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t
            != (HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t
            && h < (*ht).nNumUsed as zend_ulong
        {
            zv = (*ht).c2rust_unnamed.arPacked.offset(h as isize) as *mut zval;
            if zval_get_type(zv) as ::core::ffi::c_int != IS_UNDEF {
                if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                    return zv;
                }
                current_block = 16380565223525296506;
            } else {
                let mut status: zend_result =
                    zend_hash_fconvert_packed_to_hash(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
                if (if 0 != 0 {
                    flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                } else {
                    1 as uint32_t
                }) != 0
                    && (status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    return -(1 as ::core::ffi::c_int) as *mut zval;
                }
                current_block = 14648606000749551097;
            }
        } else if (h < (*ht).nTableSize as zend_ulong) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            current_block = 12674137401567594770;
        } else if (h >> 1 as ::core::ffi::c_int) < (*ht).nTableSize as zend_ulong
            && ((*ht).nTableSize >> 1 as ::core::ffi::c_int) < (*ht).nNumOfElements
        {
            let mut status_0: zend_result =
                zend_hash_packed_fgrow(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status_0 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 12674137401567594770;
        } else {
            let mut origSize: uint32_t = (*ht).nTableSize;
            if (*ht).nNumUsed >= (*ht).nTableSize {
                (*ht).nTableSize = (*ht).nTableSize.wrapping_add((*ht).nTableSize);
            }
            let mut status_1: zend_result =
                zend_hash_fconvert_packed_to_hash(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status_1 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                (*ht).nTableSize = origSize;
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 14648606000749551097;
        }
    } else if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        if h < (*ht).nTableSize as zend_ulong {
            let mut status_2: zend_result =
                zend_hash_real_finit_packed_ex(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status_2 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 12674137401567594770;
        } else {
            let mut status_3: zend_result =
                zend_hash_real_finit_mixed(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
            if (if 0 != 0 {
                flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            } else {
                1 as uint32_t
            }) != 0
                && (status_3 as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                return -(1 as ::core::ffi::c_int) as *mut zval;
            }
            current_block = 14648606000749551097;
        }
    } else {
        if flag & HASH_ADD_NEW as uint32_t == 0 as uint32_t || crate::zend_type_core::value_is_nonzero(ZEND_DEBUG) {
            p = zend_hash_index_find_bucket(ht, h);
            if crate::zend_type_core::ptr_is_present(p.is_null()) {
                if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                    return &raw mut (*p).val;
                }
                zv = &raw mut (*p).val as *mut zval;
                current_block = 16380565223525296506;
            } else {
                current_block = 5658374378798827547;
            }
        } else {
            current_block = 5658374378798827547;
        }
        match current_block {
            16380565223525296506 => {}
            _ => {
                if (*ht).nNumUsed >= (*ht).nTableSize {
                    let mut _resize_status: zend_result =
                        zend_hash_do_fresize(ht, crate::zend_type_core::flags_any_set(flag, HASH_FALLIBLE as uint32_t));
                    if (if 0 != 0 {
                        flag & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                    } else {
                        1 as uint32_t
                    }) != 0
                        && (_resize_status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        return -(1 as ::core::ffi::c_int) as *mut zval;
                    }
                }
                current_block = 14648606000749551097;
            }
        }
    }
    match current_block {
        16380565223525296506 => {
            if crate::zend_type_core::flags_any_set(flag, HASH_ADD as uint32_t) {
                return ::core::ptr::null_mut::<zval>();
            }
            if (*ht).pDestructor.is_some() {
                (*ht).pDestructor.expect("non-null function pointer")(zv as *mut zval);
            }
            let mut _z1: *mut zval = zv;
            let mut _z2: *const zval = pData;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            return zv;
        }
        12674137401567594770 => {
            zv = (*ht).c2rust_unnamed.arPacked.offset(h as isize) as *mut zval;
            if flag & (HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t
                != (HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t
            {
                if h > (*ht).nNumUsed as zend_ulong {
                    let mut q: *mut zval = (*ht)
                        .c2rust_unnamed
                        .arPacked
                        .offset((*ht).nNumUsed as isize);
                    while q != zv {
                        (*q).u1.type_info = IS_UNDEF as uint32_t;
                        q = q.offset(1);
                    }
                }
            }
            (*ht).nNumUsed = h.wrapping_add(1 as zend_ulong) as uint32_t;
            (*ht).nNextFreeElement = (*ht).nNumUsed as zend_long;
            (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
            if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                (*zv).u1.type_info = IS_NULL as uint32_t;
            } else {
                let mut _z1_0: *mut zval = zv;
                let mut _z2_0: *const zval = pData;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
            }
            return zv;
        }
        _ => {
            let fresh2 = (*ht).nNumUsed;
            (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
            idx = fresh2;
            nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
            p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            (*p).val.u2.next = *(*ht)
                .c2rust_unnamed
                .arHash
                .offset(nIndex as int32_t as isize);
            *(*ht)
                .c2rust_unnamed
                .arHash
                .offset(nIndex as int32_t as isize) = idx;
            if h as zend_long >= (*ht).nNextFreeElement {
                (*ht).nNextFreeElement = (if (h as zend_long) < ZEND_LONG_MAX as zend_long {
                    h.wrapping_add(1 as zend_ulong)
                } else {
                    ZEND_LONG_MAX as zend_ulong
                }) as zend_long;
            }
            (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
            (*p).h = h;
            (*p).key = ::core::ptr::null_mut::<zend_string>();
            if crate::zend_type_core::flags_any_set(flag, HASH_LOOKUP as uint32_t) {
                (*p).val.u1.type_info = IS_NULL as uint32_t;
            } else {
                let mut _z1_1: *mut zval = &raw mut (*p).val;
                let mut _z2_1: *const zval = pData;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
            }
            return &raw mut (*p).val;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_add_or_update(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
    mut flag: uint32_t,
) -> *mut zval {
    if flag == HASH_ADD as uint32_t {
        return zend_hash_index_add(ht, h, pData);
    } else if flag == (HASH_ADD | HASH_ADD_NEW) as uint32_t {
        return zend_hash_index_add_new(ht, h, pData);
    } else if flag == (HASH_ADD | HASH_ADD_NEXT) as uint32_t {
        return zend_hash_next_index_insert(ht, pData);
    } else if flag == (HASH_ADD | HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t {
        return zend_hash_next_index_insert_new(ht, pData);
    } else {
        return zend_hash_index_update(ht, h, pData);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_add(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(ht, h, pData, HASH_ADD as uint32_t) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_add_new(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(ht, h, pData, (HASH_ADD | HASH_ADD_NEW) as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_update(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(ht, h, pData, HASH_UPDATE as uint32_t) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_fupdate(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(ht, h, pData, (HASH_UPDATE | HASH_FALLIBLE) as uint32_t)
        as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_next_index_insert(
    mut ht: *mut HashTable,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        (*ht).nNextFreeElement as zend_ulong,
        pData,
        (HASH_ADD | HASH_ADD_NEXT) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_next_index_finsert(
    mut ht: *mut HashTable,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        (*ht).nNextFreeElement as zend_ulong,
        pData,
        (HASH_ADD | HASH_ADD_NEXT | HASH_FALLIBLE) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_next_index_insert_new(
    mut ht: *mut HashTable,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        (*ht).nNextFreeElement as zend_ulong,
        pData,
        (HASH_ADD | HASH_ADD_NEW | HASH_ADD_NEXT) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_next_index_finsert_new(
    mut ht: *mut HashTable,
    mut pData: *mut zval,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        (*ht).nNextFreeElement as zend_ulong,
        pData,
        (HASH_ADD | HASH_ADD_NEW | HASH_ADD_NEXT | HASH_FALLIBLE) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_lookup(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        h,
        ::core::ptr::null_mut::<zval>(),
        HASH_LOOKUP as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_flookup(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    return _zend_hash_index_add_or_update_i(
        ht,
        h,
        ::core::ptr::null_mut::<zval>(),
        (HASH_LOOKUP | HASH_FALLIBLE) as uint32_t,
    ) as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_set_bucket_key(
    mut ht: *mut HashTable,
    mut b: *mut Bucket,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut arData: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    zend_string_hash_val(key as *mut zend_string);
    p = zend_hash_find_bucket(ht, key);
    if crate::zend_type_core::ptr_is_present(p.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return if p == b {
            &raw mut (*p).val
        } else {
            ::core::ptr::null_mut::<zval>()
        };
    }
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_string_addref(key as *mut zend_string);
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
    }
    arData = (*ht).c2rust_unnamed.arData;
    idx = b.offset_from(arData) as ::core::ffi::c_long as uint32_t;
    nIndex = ((*b).h | (*ht).nTableMask as zend_ulong) as uint32_t;
    i = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    if i == idx {
        *(arData as *mut uint32_t).offset(nIndex as int32_t as isize) = (*b).val.u2.next;
    } else {
        p = arData.offset(i as isize);
        while (*p).val.u2.next != idx {
            i = (*p).val.u2.next;
            p = arData.offset(i as isize);
        }
        (*p).val.u2.next = (*b).val.u2.next;
    }
    zend_string_release((*b).key as *mut zend_string);
    idx = b.offset_from(arData) as ::core::ffi::c_long as uint32_t;
    (*b).key = key as *mut zend_string;
    (*b).h = (*key).h;
    nIndex = ((*b).h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = idx;
    i = *(arData as *mut uint32_t).offset(nIndex as int32_t as isize);
    if i == HT_INVALID_IDX || i < idx {
        (*b).val.u2.next = i;
        *(arData as *mut uint32_t).offset(nIndex as int32_t as isize) = idx;
    } else {
        p = arData.offset(i as isize);
        while (*p).val.u2.next != HT_INVALID_IDX && (*p).val.u2.next > idx {
            i = (*p).val.u2.next;
            p = arData.offset(i as isize);
        }
        (*b).val.u2.next = (*p).val.u2.next;
        (*p).val.u2.next = idx;
    }
    return &raw mut (*b).val;
}
pub unsafe extern "C" fn zend_hash_do_fresize(
    mut ht: *mut HashTable,
    mut fallible: bool,
) -> zend_result {
    if (*ht).nNumUsed
        > (*ht)
            .nNumOfElements
            .wrapping_add((*ht).nNumOfElements >> 5 as ::core::ffi::c_int)
    {
        zend_hash_rehash(ht);
    } else if (*ht).nTableSize < HT_MAX_SIZE as uint32_t {
        let mut new_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut old_data: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        let mut nSize: uint32_t = (*ht).nTableSize.wrapping_add((*ht).nTableSize);
        let mut old_buckets: *mut Bucket = (*ht).c2rust_unnamed.arData;
        new_data = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
            _femalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (nSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    (nSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                (nSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        (nSize.wrapping_add(nSize).wrapping_neg().wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && crate::zend_type_core::ptr_is_absent(new_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        (*ht).nTableSize = nSize;
        (*ht).nTableMask = (*ht)
            .nTableSize
            .wrapping_add((*ht).nTableSize)
            .wrapping_neg();
        (*ht).c2rust_unnamed.arData = (new_data as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        memcpy(
            (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            old_buckets as *const ::core::ffi::c_void,
            (::core::mem::size_of::<Bucket>() as size_t).wrapping_mul((*ht).nNumUsed as size_t),
        );
        if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(old_data);
        } else {
            _efree(old_data);
        };
        zend_hash_rehash(ht);
    } else {
        // Round 19: explicit integer args (see zend_mm_delayed_error in zend_alloc.rs).
        let overflow_args: [u64; 3] = [
            (*ht).nTableSize.wrapping_mul(2 as uint32_t) as u64,
            (::core::mem::size_of::<Bucket>() as usize)
                .wrapping_add(::core::mem::size_of::<uint32_t>() as usize) as u64,
            ::core::mem::size_of::<Bucket>() as u64,
        ];
        zend_mm_delayed_error_or_panic(
            fallible,
            b"Possible integer overflow in memory allocation (%u * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            overflow_args[0] as ::core::ffi::c_uint,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_rehash(mut ht: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut nIndex: uint32_t = 0;
    let mut i: uint32_t = 0;
    if (crate::zend_type_core::value_is_zero((*ht).nNumOfElements)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
            (*ht).nNumUsed = 0 as uint32_t;
            let mut p_0: *mut ::core::ffi::c_char = (*ht)
                .c2rust_unnamed
                .arHash
                .offset((*ht).nTableMask as int32_t as isize)
                as *mut uint32_t
                as *mut ::core::ffi::c_char;
            let mut size: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
            if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                memset(
                    p_0 as *mut ::core::ffi::c_void,
                    HT_INVALID_IDX as ::core::ffi::c_int,
                    size,
                );
            } else {
                let mut xmm0: __m128i = _mm_setzero_si128();
                xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
                loop {
                    _mm_storeu_si128(p_0 as *mut __m128i_u, xmm0);
                    _mm_storeu_si128(
                        p_0.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    _mm_storeu_si128(
                        p_0.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    _mm_storeu_si128(
                        p_0.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    p_0 = p_0.offset(64 as ::core::ffi::c_int as isize);
                    size = size.wrapping_sub(64 as size_t);
                    if !(crate::zend_type_core::value_is_nonzero(size)) {
                        break;
                    }
                }
            }
            (*ht).nInternalPointer = 0 as uint32_t;
            if (crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
                let mut end: *mut HashTableIterator =
                    iter.offset(executor_globals.ht_iterators_used as isize);
                while iter != end {
                    if (*iter).ht == ht {
                        (*iter).pos = 0 as HashPosition;
                    }
                    iter = iter.offset(1);
                }
            }
        }
        return;
    }
    let mut p_1: *mut ::core::ffi::c_char = (*ht)
        .c2rust_unnamed
        .arHash
        .offset((*ht).nTableMask as int32_t as isize)
        as *mut uint32_t as *mut ::core::ffi::c_char;
    let mut size_0: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
    if (size_0 < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        memset(
            p_1 as *mut ::core::ffi::c_void,
            HT_INVALID_IDX as ::core::ffi::c_int,
            size_0,
        );
    } else {
        let mut xmm0_0: __m128i = _mm_setzero_si128();
        xmm0_0 = _mm_cmpeq_epi8(xmm0_0, xmm0_0);
        loop {
            _mm_storeu_si128(p_1 as *mut __m128i_u, xmm0_0);
            _mm_storeu_si128(
                p_1.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            _mm_storeu_si128(
                p_1.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            _mm_storeu_si128(
                p_1.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                xmm0_0,
            );
            p_1 = p_1.offset(64 as ::core::ffi::c_int as isize);
            size_0 = size_0.wrapping_sub(64 as size_t);
            if !(crate::zend_type_core::value_is_nonzero(size_0)) {
                break;
            }
        }
    }
    i = 0 as uint32_t;
    p = (*ht).c2rust_unnamed.arData;
    if (*ht).nNumUsed == (*ht).nNumOfElements {
        loop {
            nIndex = ((*p).h | (*ht).nTableMask as zend_ulong) as uint32_t;
            (*p).val.u2.next = *(*ht)
                .c2rust_unnamed
                .arHash
                .offset(nIndex as int32_t as isize);
            *(*ht)
                .c2rust_unnamed
                .arHash
                .offset(nIndex as int32_t as isize) = i;
            p = p.offset(1);
            i = i.wrapping_add(1);
            if !(i < (*ht).nNumUsed) {
                break;
            }
        }
    } else {
        let mut old_num_used: uint32_t = (*ht).nNumUsed;
        loop {
            if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut j: uint32_t = i;
                let mut q: *mut Bucket = p;
                if !(crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    loop {
                        i = i.wrapping_add(1);
                        if !(i < (*ht).nNumUsed) {
                            break;
                        }
                        p = p.offset(1);
                        if (crate::zend_type_core::value_is_nonzero((*p).val.u1.type_info)) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            let mut _z1: *mut zval = &raw mut (*q).val;
                            let mut _z2: *const zval = &raw mut (*p).val;
                            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                            let mut _t: uint32_t = (*_z2).u1.type_info;
                            (*_z1).value.counted = _gc;
                            (*_z1).u1.type_info = _t;
                            (*q).h = (*p).h;
                            nIndex = ((*q).h | (*ht).nTableMask as zend_ulong) as uint32_t;
                            (*q).key = (*p).key;
                            (*q).val.u2.next = *(*ht)
                                .c2rust_unnamed
                                .arHash
                                .offset(nIndex as int32_t as isize);
                            *(*ht)
                                .c2rust_unnamed
                                .arHash
                                .offset(nIndex as int32_t as isize) = j;
                            if ((*ht).nInternalPointer > j && (*ht).nInternalPointer <= i)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*ht).nInternalPointer = j;
                            }
                            q = q.offset(1);
                            j = j.wrapping_add(1);
                        }
                    }
                } else {
                    let mut iter_pos: uint32_t = zend_hash_iterators_lower_pos(
                        ht,
                        (i as HashPosition).wrapping_add(1 as HashPosition),
                    ) as uint32_t;
                    loop {
                        i = i.wrapping_add(1);
                        if !(i < (*ht).nNumUsed) {
                            break;
                        }
                        p = p.offset(1);
                        if (crate::zend_type_core::value_is_nonzero((*p).val.u1.type_info)) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            let mut _z1_0: *mut zval = &raw mut (*q).val;
                            let mut _z2_0: *const zval = &raw mut (*p).val;
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0;
                            (*q).h = (*p).h;
                            nIndex = ((*q).h | (*ht).nTableMask as zend_ulong) as uint32_t;
                            (*q).key = (*p).key;
                            (*q).val.u2.next = *(*ht)
                                .c2rust_unnamed
                                .arHash
                                .offset(nIndex as int32_t as isize);
                            *(*ht)
                                .c2rust_unnamed
                                .arHash
                                .offset(nIndex as int32_t as isize) = j;
                            if ((*ht).nInternalPointer > j && (*ht).nInternalPointer <= i)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*ht).nInternalPointer = j;
                            }
                            if (i >= iter_pos) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                                loop {
                                    zend_hash_iterators_update(
                                        ht,
                                        iter_pos as HashPosition,
                                        j as HashPosition,
                                    );
                                    iter_pos = zend_hash_iterators_lower_pos(
                                        ht,
                                        (iter_pos as HashPosition).wrapping_add(1 as HashPosition),
                                    ) as uint32_t;
                                    if !(iter_pos < i) {
                                        break;
                                    }
                                }
                            }
                            q = q.offset(1);
                            j = j.wrapping_add(1);
                        }
                    }
                }
                (*ht).nNumUsed = j;
                break;
            } else {
                nIndex = ((*p).h | (*ht).nTableMask as zend_ulong) as uint32_t;
                (*p).val.u2.next = *(*ht)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize);
                *(*ht)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize) = i;
                p = p.offset(1);
                i = i.wrapping_add(1);
                if !(i < (*ht).nNumUsed) {
                    break;
                }
            }
        }
        if (crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            _zend_hash_iterators_update(
                ht,
                old_num_used as HashPosition,
                (*ht).nNumUsed as HashPosition,
            );
        }
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_iterators_clamp_max(mut ht: *const HashTable, mut max: uint32_t) {
    if (crate::zend_type_core::value_is_nonzero((*ht).u.v.nIteratorsCount as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut iter: *mut HashTableIterator = executor_globals.ht_iterators;
        let mut end: *const HashTableIterator =
            iter.offset(executor_globals.ht_iterators_used as isize);
        while iter != end as *mut HashTableIterator {
            if (*iter).ht == ht as *mut HashTable {
                (*iter).pos = if (*iter).pos < max {
                    (*iter).pos
                } else {
                    max as HashPosition
                };
            }
            iter = iter.offset(1);
        }
    }
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_packed_del_val(
    mut ht: *mut HashTable,
    mut idx: uint32_t,
    mut zv: *mut zval,
) {
    idx = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_sub(1);
    if (*ht).nNumUsed.wrapping_sub(1 as uint32_t) == idx {
        loop {
            (*ht).nNumUsed = (*ht).nNumUsed.wrapping_sub(1);
            if !(crate::zend_type_core::value_is_positive((*ht).nNumUsed)
                && (zval_get_type(
                    (*ht)
                        .c2rust_unnamed
                        .arPacked
                        .offset((*ht).nNumUsed.wrapping_sub(1 as uint32_t) as isize)
                        as *mut zval,
                ) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
            {
                break;
            }
        }
        (*ht).nInternalPointer = if (*ht).nInternalPointer < (*ht).nNumUsed {
            (*ht).nInternalPointer
        } else {
            (*ht).nNumUsed
        };
        zend_hash_iterators_clamp_max(ht, (*ht).nNumUsed);
    }
    if (*ht).pDestructor.is_some() {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut tmp;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*zv).u1.type_info = IS_UNDEF as uint32_t;
        (*ht).pDestructor.expect("non-null function pointer")(&raw mut tmp);
    } else {
        (*zv).u1.type_info = IS_UNDEF as uint32_t;
    };
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_del_el_ex(
    mut ht: *mut HashTable,
    mut idx: uint32_t,
    mut p: *mut Bucket,
    mut prev: *mut Bucket,
) {
    if crate::zend_type_core::ptr_is_present(prev.is_null()) {
        (*prev).val.u2.next = (*p).val.u2.next;
    } else {
        *(*ht)
            .c2rust_unnamed
            .arHash
            .offset(((*p).h | (*ht).nTableMask as zend_ulong) as int32_t as isize) =
            (*p).val.u2.next;
    }
    idx = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_sub(1);
    if (*ht).nNumUsed.wrapping_sub(1 as uint32_t) == idx {
        loop {
            (*ht).nNumUsed = (*ht).nNumUsed.wrapping_sub(1);
            if !(crate::zend_type_core::value_is_positive((*ht).nNumUsed)
                && (zval_get_type(
                    &raw mut (*(*ht)
                        .c2rust_unnamed
                        .arData
                        .offset((*ht).nNumUsed.wrapping_sub(1 as uint32_t) as isize))
                    .val,
                ) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
            {
                break;
            }
        }
        (*ht).nInternalPointer = if (*ht).nInternalPointer < (*ht).nNumUsed {
            (*ht).nInternalPointer
        } else {
            (*ht).nNumUsed
        };
        zend_hash_iterators_clamp_max(ht, (*ht).nNumUsed);
    }
    if (*ht).pDestructor.is_some() {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut tmp;
        let mut _z2: *const zval = &raw mut (*p).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*p).val.u1.type_info = IS_UNDEF as uint32_t;
        (*ht).pDestructor.expect("non-null function pointer")(&raw mut tmp);
    } else {
        (*p).val.u1.type_info = IS_UNDEF as uint32_t;
    };
}
#[inline(always)]
pub unsafe extern "C" fn _zend_hash_del_el(
    mut ht: *mut HashTable,
    mut idx: uint32_t,
    mut p: *mut Bucket,
) {
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut nIndex: uint32_t = 0;
    let mut i: uint32_t = 0;
    nIndex = ((*p).h | (*ht).nTableMask as zend_ulong) as uint32_t;
    i = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    if i != idx {
        prev = (*ht).c2rust_unnamed.arData.offset(i as isize);
        while (*prev).val.u2.next != idx {
            i = (*prev).val.u2.next;
            prev = (*ht).c2rust_unnamed.arData.offset(i as isize);
        }
    }
    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
        zend_string_release((*p).key as *mut zend_string);
        (*p).key = ::core::ptr::null_mut::<zend_string>();
    }
    _zend_hash_del_el_ex(ht, idx, p, prev);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_packed_del_val(mut ht: *mut HashTable, mut zv: *mut zval) {
    _zend_hash_packed_del_val(
        ht,
        zv.offset_from((*ht).c2rust_unnamed.arPacked) as ::core::ffi::c_long as uint32_t,
        zv,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_del_bucket(mut ht: *mut HashTable, mut p: *mut Bucket) {
    _zend_hash_del_el(
        ht,
        p.offset_from((*ht).c2rust_unnamed.arData) as ::core::ffi::c_long as uint32_t,
        p,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_del(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> zend_result {
    let mut h: zend_ulong = 0;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    h = zend_string_hash_val(key as *mut zend_string);
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if (*p).key == key
            || (*p).h == h
                && crate::zend_type_core::ptr_is_present((*p).key.is_null())
                && crate::zend_type_core::value_is_nonzero(zend_string_equal_content((*p).key, key) as ::core::ffi::c_int)
        {
            zend_string_release((*p).key as *mut zend_string);
            (*p).key = ::core::ptr::null_mut::<zend_string>();
            _zend_hash_del_el_ex(ht, idx, p, prev);
            return SUCCESS;
        }
        prev = p;
        idx = (*p).val.u2.next;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_del_ind(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> zend_result {
    let mut h: zend_ulong = 0;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    h = zend_string_hash_val(key as *mut zend_string);
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if (*p).key == key
            || (*p).h == h
                && crate::zend_type_core::ptr_is_present((*p).key.is_null())
                && crate::zend_type_core::value_is_nonzero(zend_string_equal_content((*p).key, key) as ::core::ffi::c_int)
        {
            if zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_INDIRECT {
                let mut data: *mut zval = (*p).val.value.zv as *mut zval;
                if (crate::zend_type_core::value_is_zero(zval_get_type(data) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                } else {
                    if (*ht).pDestructor.is_some() {
                        let mut tmp: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut _z1: *mut zval = &raw mut tmp;
                        let mut _z2: *const zval = data;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        (*data).u1.type_info = IS_UNDEF as uint32_t;
                        (*ht).pDestructor.expect("non-null function pointer")(&raw mut tmp);
                    } else {
                        (*data).u1.type_info = IS_UNDEF as uint32_t;
                    }
                    (*ht).u.flags |= HASH_FLAG_HAS_EMPTY_IND as uint32_t;
                }
            } else {
                zend_string_release((*p).key as *mut zend_string);
                (*p).key = ::core::ptr::null_mut::<zend_string>();
                _zend_hash_del_el_ex(ht, idx, p, prev);
            }
            return SUCCESS;
        }
        prev = p;
        idx = (*p).val.u2.next;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_del_ind(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut h: zend_ulong = 0;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    h = zend_inline_hash_func(str, len);
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if (*p).h == h
            && crate::zend_type_core::ptr_is_present((*p).key.is_null())
            && crate::zend_type_core::value_is_nonzero(zend_string_equals_cstr((*p).key, str, len) as ::core::ffi::c_int)
        {
            if zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_INDIRECT {
                let mut data: *mut zval = (*p).val.value.zv as *mut zval;
                if (crate::zend_type_core::value_is_zero(zval_get_type(data) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                } else {
                    if (*ht).pDestructor.is_some() {
                        (*ht).pDestructor.expect("non-null function pointer")(data as *mut zval);
                    }
                    (*data).u1.type_info = IS_UNDEF as uint32_t;
                    (*ht).u.flags |= HASH_FLAG_HAS_EMPTY_IND as uint32_t;
                }
            } else {
                zend_string_release((*p).key as *mut zend_string);
                (*p).key = ::core::ptr::null_mut::<zend_string>();
                _zend_hash_del_el_ex(ht, idx, p, prev);
            }
            return SUCCESS;
        }
        prev = p;
        idx = (*p).val.u2.next;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_del(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut h: zend_ulong = 0;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    h = zend_inline_hash_func(str, len);
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if (*p).h == h
            && crate::zend_type_core::ptr_is_present((*p).key.is_null())
            && crate::zend_type_core::value_is_nonzero(zend_string_equals_cstr((*p).key, str, len) as ::core::ffi::c_int)
        {
            zend_string_release((*p).key as *mut zend_string);
            (*p).key = ::core::ptr::null_mut::<zend_string>();
            _zend_hash_del_el_ex(ht, idx, p, prev);
            return SUCCESS;
        }
        prev = p;
        idx = (*p).val.u2.next;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_del(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
) -> zend_result {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut prev: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if h < (*ht).nNumUsed as zend_ulong {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(h as isize);
            if zval_get_type(zv) as ::core::ffi::c_int != IS_UNDEF {
                _zend_hash_packed_del_val(ht, h as uint32_t, zv);
                return SUCCESS;
            }
        }
        return FAILURE;
    }
    nIndex = (h | (*ht).nTableMask as zend_ulong) as uint32_t;
    idx = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if (*p).h == h && crate::zend_type_core::ptr_is_absent((*p).key.is_null()) {
            _zend_hash_del_el_ex(ht, idx, p, prev);
            return SUCCESS;
        }
        prev = p;
        idx = (*p).val.u2.next;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_destroy(mut ht: *mut HashTable) {
    if crate::zend_type_core::value_is_nonzero((*ht).nNumUsed) {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            if (*ht).pDestructor.is_some() {
                let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
                let mut end: *mut zval = zv.offset((*ht).nNumUsed as isize);
                if (*ht).nNumUsed == (*ht).nNumOfElements {
                    loop {
                        (*ht).pDestructor.expect("non-null function pointer")(zv as *mut zval);
                        zv = zv.offset(1);
                        if !(zv != end) {
                            break;
                        }
                    }
                } else {
                    loop {
                        if (crate::zend_type_core::value_is_nonzero(zval_get_type(zv) as ::core::ffi::c_int))
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            (*ht).pDestructor.expect("non-null function pointer")(zv as *mut zval);
                        }
                        zv = zv.offset(1);
                        if !(zv != end) {
                            break;
                        }
                    }
                }
            }
            zend_hash_iterators_remove(ht);
        } else {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData;
            let mut end_0: *mut Bucket = p.offset((*ht).nNumUsed as isize);
            if (*ht).pDestructor.is_some() {
                if (*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                    != 0 as uint32_t
                {
                    if (*ht).nNumUsed == (*ht).nNumOfElements {
                        loop {
                            (*ht).pDestructor.expect("non-null function pointer")(
                                &raw mut (*p).val,
                            );
                            p = p.offset(1);
                            if !(p != end_0) {
                                break;
                            }
                        }
                    } else {
                        loop {
                            if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*ht).pDestructor.expect("non-null function pointer")(
                                    &raw mut (*p).val,
                                );
                            }
                            p = p.offset(1);
                            if !(p != end_0) {
                                break;
                            }
                        }
                    }
                } else if (*ht).nNumUsed == (*ht).nNumOfElements {
                    loop {
                        (*ht).pDestructor.expect("non-null function pointer")(&raw mut (*p).val);
                        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zend_string_release((*p).key as *mut zend_string);
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                } else {
                    loop {
                        if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            (*ht).pDestructor.expect("non-null function pointer")(
                                &raw mut (*p).val,
                            );
                            if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                zend_string_release((*p).key as *mut zend_string);
                            }
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                }
            } else if !((*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                != 0 as uint32_t)
            {
                loop {
                    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_string_release((*p).key as *mut zend_string);
                    }
                    p = p.offset(1);
                    if !(p != end_0) {
                        break;
                    }
                }
            }
            zend_hash_iterators_remove(ht);
        }
    } else if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        free(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
        );
    } else {
        _efree(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_array_destroy(mut ht: *mut HashTable) {
    let mut current_block: u64;
    let mut _p: *mut zend_refcounted = ht as *mut zend_refcounted;
    if crate::zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
        gc_remove_from_buffer(_p);
    }
    (*ht).gc.u.type_info = GC_NULL as uint32_t;
    if crate::zend_type_core::value_is_nonzero((*ht).nNumUsed) {
        if ((*ht).pDestructor != Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_hash_destroy(ht);
            current_block = 5873636479469602746;
        } else {
            if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
                let mut end: *mut zval = zv.offset((*ht).nNumUsed as isize);
                loop {
                    i_zval_ptr_dtor(zv as *mut zval);
                    zv = zv.offset(1);
                    if !(zv != end) {
                        break;
                    }
                }
            } else {
                let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData;
                let mut end_0: *mut Bucket = p.offset((*ht).nNumUsed as isize);
                if (*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                    != 0 as uint32_t
                {
                    loop {
                        i_zval_ptr_dtor(&raw mut (*p).val);
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                } else if (*ht).nNumUsed == (*ht).nNumOfElements {
                    loop {
                        i_zval_ptr_dtor(&raw mut (*p).val);
                        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zend_string_release_ex(
                                (*p).key as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                } else {
                    loop {
                        if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            i_zval_ptr_dtor(&raw mut (*p).val);
                            if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                zend_string_release_ex(
                                    (*p).key as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            }
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                }
            }
            current_block = 7746103178988627676;
        }
    } else if ((*ht).u.flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        current_block = 5873636479469602746;
    } else {
        current_block = 7746103178988627676;
    }
    match current_block {
        7746103178988627676 => {
            _efree(
                ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            );
        }
        _ => {}
    }
    zend_hash_iterators_remove(ht);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(ht as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _efree_large(
                ht as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                ht as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(ht as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_clean(mut ht: *mut HashTable) {
    if crate::zend_type_core::value_is_nonzero((*ht).nNumUsed) {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
            let mut end: *mut zval = zv.offset((*ht).nNumUsed as isize);
            if (*ht).pDestructor.is_some() {
                if (*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                    != 0 as uint32_t
                {
                    if (*ht).nNumUsed == (*ht).nNumOfElements {
                        loop {
                            (*ht).pDestructor.expect("non-null function pointer")(zv as *mut zval);
                            zv = zv.offset(1);
                            if !(zv != end) {
                                break;
                            }
                        }
                    } else {
                        loop {
                            if (crate::zend_type_core::value_is_nonzero(zval_get_type(zv) as ::core::ffi::c_int))
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*ht).pDestructor.expect("non-null function pointer")(
                                    zv as *mut zval,
                                );
                            }
                            zv = zv.offset(1);
                            if !(zv != end) {
                                break;
                            }
                        }
                    }
                }
            }
        } else {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData;
            let mut end_0: *mut Bucket = p.offset((*ht).nNumUsed as isize);
            if (*ht).pDestructor.is_some() {
                if (*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                    != 0 as uint32_t
                {
                    if (*ht).nNumUsed == (*ht).nNumOfElements {
                        loop {
                            (*ht).pDestructor.expect("non-null function pointer")(
                                &raw mut (*p).val,
                            );
                            p = p.offset(1);
                            if !(p != end_0) {
                                break;
                            }
                        }
                    } else {
                        loop {
                            if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*ht).pDestructor.expect("non-null function pointer")(
                                    &raw mut (*p).val,
                                );
                            }
                            p = p.offset(1);
                            if !(p != end_0) {
                                break;
                            }
                        }
                    }
                } else if (*ht).nNumUsed == (*ht).nNumOfElements {
                    loop {
                        (*ht).pDestructor.expect("non-null function pointer")(&raw mut (*p).val);
                        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            zend_string_release((*p).key as *mut zend_string);
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                } else {
                    loop {
                        if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            (*ht).pDestructor.expect("non-null function pointer")(
                                &raw mut (*p).val,
                            );
                            if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                zend_string_release((*p).key as *mut zend_string);
                            }
                        }
                        p = p.offset(1);
                        if !(p != end_0) {
                            break;
                        }
                    }
                }
            } else if !((*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
                != 0 as uint32_t)
            {
                loop {
                    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_string_release((*p).key as *mut zend_string);
                    }
                    p = p.offset(1);
                    if !(p != end_0) {
                        break;
                    }
                }
            }
            let mut p_0: *mut ::core::ffi::c_char = (*ht)
                .c2rust_unnamed
                .arHash
                .offset((*ht).nTableMask as int32_t as isize)
                as *mut uint32_t
                as *mut ::core::ffi::c_char;
            let mut size: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
            if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                memset(
                    p_0 as *mut ::core::ffi::c_void,
                    HT_INVALID_IDX as ::core::ffi::c_int,
                    size,
                );
            } else {
                let mut xmm0: __m128i = _mm_setzero_si128();
                xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
                loop {
                    _mm_storeu_si128(p_0 as *mut __m128i_u, xmm0);
                    _mm_storeu_si128(
                        p_0.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    _mm_storeu_si128(
                        p_0.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    _mm_storeu_si128(
                        p_0.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                        xmm0,
                    );
                    p_0 = p_0.offset(64 as ::core::ffi::c_int as isize);
                    size = size.wrapping_sub(64 as size_t);
                    if !(crate::zend_type_core::value_is_nonzero(size)) {
                        break;
                    }
                }
            }
        }
    }
    (*ht).nNumUsed = 0 as uint32_t;
    (*ht).nNumOfElements = 0 as uint32_t;
    (*ht).nNextFreeElement = ZEND_LONG_MIN as zend_long;
    (*ht).nInternalPointer = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_symtable_clean(mut ht: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    if crate::zend_type_core::value_is_nonzero((*ht).nNumUsed) {
        p = (*ht).c2rust_unnamed.arData;
        end = p.offset((*ht).nNumUsed as isize);
        if (*ht).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t != 0 as uint32_t {
            loop {
                i_zval_ptr_dtor(&raw mut (*p).val);
                p = p.offset(1);
                if !(p != end) {
                    break;
                }
            }
        } else if (*ht).nNumUsed == (*ht).nNumOfElements {
            loop {
                i_zval_ptr_dtor(&raw mut (*p).val);
                if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_string_release((*p).key as *mut zend_string);
                }
                p = p.offset(1);
                if !(p != end) {
                    break;
                }
            }
        } else {
            loop {
                if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    i_zval_ptr_dtor(&raw mut (*p).val);
                    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_string_release((*p).key as *mut zend_string);
                    }
                }
                p = p.offset(1);
                if !(p != end) {
                    break;
                }
            }
        }
        let mut p_0: *mut ::core::ffi::c_char = (*ht)
            .c2rust_unnamed
            .arHash
            .offset((*ht).nTableMask as int32_t as isize)
            as *mut uint32_t
            as *mut ::core::ffi::c_char;
        let mut size: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
        if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            memset(
                p_0 as *mut ::core::ffi::c_void,
                HT_INVALID_IDX as ::core::ffi::c_int,
                size,
            );
        } else {
            let mut xmm0: __m128i = _mm_setzero_si128();
            xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
            loop {
                _mm_storeu_si128(p_0 as *mut __m128i_u, xmm0);
                _mm_storeu_si128(
                    p_0.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p_0.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p_0.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                p_0 = p_0.offset(64 as ::core::ffi::c_int as isize);
                size = size.wrapping_sub(64 as size_t);
                if !(crate::zend_type_core::value_is_nonzero(size)) {
                    break;
                }
            }
        }
    }
    (*ht).nNumUsed = 0 as uint32_t;
    (*ht).nNumOfElements = 0 as uint32_t;
    (*ht).nNextFreeElement = ZEND_LONG_MIN as zend_long;
    (*ht).nInternalPointer = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_graceful_destroy(mut ht: *mut HashTable) {
    let mut idx: uint32_t = 0;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                _zend_hash_packed_del_val(ht, idx, zv);
            }
            idx = idx.wrapping_add(1);
            zv = zv.offset(1);
        }
    } else {
        let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                _zend_hash_del_el(ht, idx, p);
            }
            idx = idx.wrapping_add(1);
            p = p.offset(1);
        }
    }
    if crate::zend_type_core::flags_are_clear((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(
                ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            );
        } else {
            _efree(
                ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_graceful_reverse_destroy(mut ht: *mut HashTable) {
    let mut idx: uint32_t = 0;
    idx = (*ht).nNumUsed;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut zv: *mut zval = (*ht)
            .c2rust_unnamed
            .arPacked
            .offset((*ht).nNumUsed as isize);
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            zv = zv.offset(-1);
            if (crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                continue;
            }
            _zend_hash_packed_del_val(ht, idx, zv);
        }
    } else {
        let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset((*ht).nNumUsed as isize);
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            p = p.offset(-1);
            if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                continue;
            }
            _zend_hash_del_el(ht, idx, p);
        }
    }
    if crate::zend_type_core::flags_are_clear((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(
                ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            );
        } else {
            _efree(
                ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_apply(mut ht: *mut HashTable, mut apply_func: apply_func_t) {
    let mut idx: uint32_t = 0;
    let mut result: ::core::ffi::c_int = 0;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                result = apply_func.expect("non-null function pointer")(zv as *mut zval);
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_packed_del_val(ht, idx, zv);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                result = apply_func.expect("non-null function pointer")(&raw mut (*p).val);
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_del_el(ht, idx, p);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_apply_with_argument(
    mut ht: *mut HashTable,
    mut apply_func: apply_func_arg_t,
    mut argument: *mut ::core::ffi::c_void,
) {
    let mut idx: uint32_t = 0;
    let mut result: ::core::ffi::c_int = 0;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                result = apply_func.expect("non-null function pointer")(zv as *mut zval, argument);
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_packed_del_val(ht, idx, zv);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                result =
                    apply_func.expect("non-null function pointer")(&raw mut (*p).val, argument);
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_del_el(ht, idx, p);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_apply_with_arguments(
    mut ht: *mut HashTable,
    mut apply_func: apply_func_args_t,
    mut num_args: ::core::ffi::c_int,
    mut args: ...
) {
    let mut idx: uint32_t = 0;
    let mut args_0;
    let mut hash_key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    let mut result: ::core::ffi::c_int = 0;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                args_0 = args.clone();
                hash_key.h = idx as zend_ulong;
                hash_key.key = ::core::ptr::null_mut::<zend_string>();
                result = apply_func.expect("non-null function pointer")(
                    zv as *mut zval,
                    num_args,
                    args_0,
                    &raw mut hash_key,
                );
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_packed_del_val(ht, idx, zv);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                args_0 = args.clone();
                hash_key.h = (*p).h;
                hash_key.key = (*p).key as *mut zend_string;
                result = apply_func.expect("non-null function pointer")(
                    &raw mut (*p).val,
                    num_args,
                    args_0,
                    &raw mut hash_key,
                );
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                    _zend_hash_del_el(ht, idx, p);
                }
                if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                    break;
                }
            }
            idx = idx.wrapping_add(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_reverse_apply(
    mut ht: *mut HashTable,
    mut apply_func: apply_func_t,
) {
    let mut idx: uint32_t = 0;
    let mut result: ::core::ffi::c_int = 0;
    idx = (*ht).nNumUsed;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            zv = (*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
            if (crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                continue;
            }
            result = apply_func.expect("non-null function pointer")(zv as *mut zval);
            if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                _zend_hash_packed_del_val(ht, idx, zv);
            }
            if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                break;
            }
        }
    } else {
        let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                continue;
            }
            result = apply_func.expect("non-null function pointer")(&raw mut (*p).val);
            if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_REMOVE) {
                _zend_hash_del_el(ht, idx, p);
            }
            if crate::zend_type_core::flags_any_set(result, ZEND_HASH_APPLY_STOP) {
                break;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_copy(
    mut target: *mut HashTable,
    mut source: *const HashTable,
    mut pCopyConstructor: copy_ctor_func_t,
) {
    let mut idx: uint32_t = 0;
    let mut new_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::flags_any_set((*source).u.flags, HASH_FLAG_PACKED as uint32_t) {
        idx = 0 as uint32_t;
        while idx < (*source).nNumUsed {
            let mut zv: *mut zval = (*source).c2rust_unnamed.arPacked.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                new_entry = zend_hash_index_update(target, idx as zend_ulong, zv) as *mut zval;
                if pCopyConstructor.is_some() {
                    pCopyConstructor.expect("non-null function pointer")(new_entry as *mut zval);
                }
            }
            idx = idx.wrapping_add(1);
        }
        return;
    }
    let mut current_block_22: u64;
    idx = 0 as uint32_t;
    while idx < (*source).nNumUsed {
        let mut p: *mut Bucket = (*source).c2rust_unnamed.arData.offset(idx as isize);
        if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            data = &raw mut (*p).val as *mut zval;
            if zval_get_type(data) as ::core::ffi::c_int == IS_INDIRECT {
                data = (*data).value.zv as *mut zval;
                if (crate::zend_type_core::value_is_zero(zval_get_type(data) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block_22 = 1841672684692190573;
                } else {
                    current_block_22 = 6057473163062296781;
                }
            } else {
                current_block_22 = 6057473163062296781;
            }
            match current_block_22 {
                1841672684692190573 => {}
                _ => {
                    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
                        new_entry = zend_hash_update(target, (*p).key as *mut zend_string, data)
                            as *mut zval;
                    } else {
                        new_entry = zend_hash_index_update(target, (*p).h, data) as *mut zval;
                    }
                    if pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(
                            new_entry as *mut zval,
                        );
                    }
                }
            }
        }
        idx = idx.wrapping_add(1);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_array_dup_value(
    mut source: *const HashTable,
    mut data: *mut zval,
    mut dest: *mut zval,
    mut packed: bool,
    mut with_holes: bool,
) -> bool {
    if with_holes {
        if !packed && (*data).u1.type_info == IS_INDIRECT as uint32_t {
            data = (*data).value.zv as *mut zval;
        }
        if (crate::zend_type_core::value_is_zero((*data).u1.type_info)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    } else if !packed {
        if (*data).u1.type_info == IS_INDIRECT as uint32_t {
            data = (*data).value.zv as *mut zval;
            if (crate::zend_type_core::value_is_zero((*data).u1.type_info)) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 0 as ::core::ffi::c_int != 0;
            }
        }
    }
    let mut current_block_17: u64;
    if crate::zend_type_core::flags_any_set((*data).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
        if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE
            && zval_refcount_p(data) == 1 as uint32_t
            && (zval_get_type(&raw mut (*(*data).value.ref_0).val) as ::core::ffi::c_int
                != IS_ARRAY
                || (*(*data).value.ref_0).val.value.arr != source as *mut zend_array)
        {
            data = &raw mut (*(*data).value.ref_0).val as *mut zval;
            if !(crate::zend_type_core::flags_any_set((*data).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t)) {
                current_block_17 = 13242334135786603907;
            } else {
                current_block_17 = 4956146061682418353;
            }
        } else {
            current_block_17 = 4956146061682418353;
        }
        match current_block_17 {
            13242334135786603907 => {}
            _ => {
                zval_addref_p(data as *mut zval);
            }
        }
    }
    let mut _z1: *mut zval = dest;
    let mut _z2: *const zval = data;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
pub unsafe extern "C" fn zend_array_dup_element(
    mut source: *const HashTable,
    mut target: *mut HashTable,
    mut idx: uint32_t,
    mut p: *mut Bucket,
    mut q: *mut Bucket,
    mut packed: bool,
    mut static_keys: bool,
    mut with_holes: bool,
) -> bool {
    if !zend_array_dup_value(
        source,
        &raw mut (*p).val,
        &raw mut (*q).val,
        packed,
        with_holes,
    ) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if !packed {
        let mut nIndex: uint32_t = 0;
        (*q).h = (*p).h;
        (*q).key = (*p).key;
        if !static_keys && crate::zend_type_core::ptr_is_present((*q).key.is_null()) {
            zend_string_addref((*q).key as *mut zend_string);
        }
        nIndex = ((*q).h | (*target).nTableMask as zend_ulong) as uint32_t;
        (*q).val.u2.next = *(*target)
            .c2rust_unnamed
            .arHash
            .offset(nIndex as int32_t as isize);
        *(*target)
            .c2rust_unnamed
            .arHash
            .offset(nIndex as int32_t as isize) = idx;
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub unsafe extern "C" fn zend_array_dup_ht_iterators(
    mut source: *const HashTable,
    mut target: *mut HashTable,
) {
    let mut iter_index: uint32_t = 0 as uint32_t;
    let mut end_index: uint32_t = executor_globals.ht_iterators_used;
    while iter_index != end_index {
        let mut iter: *mut HashTableIterator =
            executor_globals.ht_iterators.offset(iter_index as isize) as *mut HashTableIterator;
        if (*iter).ht == source as *mut HashTable {
            let mut copy_idx: uint32_t = zend_hash_iterator_add(target, (*iter).pos);
            iter =
                executor_globals.ht_iterators.offset(iter_index as isize) as *mut HashTableIterator;
            let mut copy_iter: *mut HashTableIterator =
                executor_globals.ht_iterators.offset(copy_idx as isize);
            (*copy_iter).next_copy = (*iter).next_copy;
            (*iter).next_copy = copy_idx;
        }
        iter_index = iter_index.wrapping_add(1);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_array_dup_packed_elements(
    mut source: *const HashTable,
    mut target: *mut HashTable,
    mut with_holes: bool,
) {
    let mut p: *mut zval = (*source).c2rust_unnamed.arPacked as *mut zval;
    let mut q: *mut zval = (*target).c2rust_unnamed.arPacked as *mut zval;
    let mut end: *const zval = p.offset((*source).nNumUsed as isize);
    loop {
        if !zend_array_dup_value(source, p, q, 1 as ::core::ffi::c_int != 0, with_holes) {
            if with_holes {
                (*q).u1.type_info = IS_UNDEF as uint32_t;
            }
        }
        p = p.offset(1);
        q = q.offset(1);
        if !(p != end as *mut zval) {
            break;
        }
    }
    if (crate::zend_type_core::value_is_nonzero((*source).u.v.nIteratorsCount as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_array_dup_ht_iterators(source, target);
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_array_dup_elements(
    mut source: *const HashTable,
    mut target: *mut HashTable,
    mut static_keys: bool,
    mut with_holes: bool,
) -> uint32_t {
    let mut idx: uint32_t = 0 as uint32_t;
    let mut p: *mut Bucket = (*source).c2rust_unnamed.arData;
    let mut q: *mut Bucket = (*target).c2rust_unnamed.arData;
    let mut end: *const Bucket = p.offset((*source).nNumUsed as isize);
    if (crate::zend_type_core::value_is_nonzero((*source).u.v.nIteratorsCount as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_array_dup_ht_iterators(source, target);
    }
    loop {
        if !zend_array_dup_element(
            source,
            target,
            idx,
            p,
            q,
            0 as ::core::ffi::c_int != 0,
            static_keys,
            with_holes,
        ) {
            let mut target_idx: uint32_t = idx;
            idx = idx.wrapping_add(1);
            p = p.offset(1);
            if !(crate::zend_type_core::value_is_nonzero((*target).u.v.nIteratorsCount as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                while p != end as *mut Bucket {
                    if zend_array_dup_element(
                        source,
                        target,
                        target_idx,
                        p,
                        q,
                        0 as ::core::ffi::c_int != 0,
                        static_keys,
                        with_holes,
                    ) {
                        if (*source).nInternalPointer == idx {
                            (*target).nInternalPointer = target_idx;
                        }
                        target_idx = target_idx.wrapping_add(1);
                        q = q.offset(1);
                    }
                    idx = idx.wrapping_add(1);
                    p = p.offset(1);
                }
            } else {
                (*target).nNumUsed = (*source).nNumUsed;
                let mut iter_pos: uint32_t =
                    zend_hash_iterators_lower_pos(target, idx as HashPosition) as uint32_t;
                while p != end as *mut Bucket {
                    if zend_array_dup_element(
                        source,
                        target,
                        target_idx,
                        p,
                        q,
                        0 as ::core::ffi::c_int != 0,
                        static_keys,
                        with_holes,
                    ) {
                        if (*source).nInternalPointer == idx {
                            (*target).nInternalPointer = target_idx;
                        }
                        if (idx >= iter_pos) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            loop {
                                zend_hash_iterators_update(
                                    target,
                                    iter_pos as HashPosition,
                                    target_idx as HashPosition,
                                );
                                iter_pos = zend_hash_iterators_lower_pos(
                                    target,
                                    (iter_pos as HashPosition).wrapping_add(1 as HashPosition),
                                ) as uint32_t;
                                if !(iter_pos < idx) {
                                    break;
                                }
                            }
                        }
                        target_idx = target_idx.wrapping_add(1);
                        q = q.offset(1);
                    }
                    idx = idx.wrapping_add(1);
                    p = p.offset(1);
                }
            }
            return target_idx;
        }
        idx = idx.wrapping_add(1);
        p = p.offset(1);
        q = q.offset(1);
        if !(p != end as *mut Bucket) {
            break;
        }
    }
    return idx;
}
#[no_mangle]
pub unsafe extern "C" fn zend_array_dup(mut source: *const HashTable) -> *mut HashTable {
    let mut idx: uint32_t = 0;
    let mut target: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    target = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    zend_gc_set_refcount(&raw mut (*target).gc, 1 as uint32_t);
    (*target).gc.u.type_info = GC_ARRAY as uint32_t;
    (*target).pDestructor =
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()) as dtor_func_t;
    if crate::zend_type_core::value_is_zero((*source).nNumOfElements) {
        (*target).u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
        (*target).nTableMask = HT_MIN_MASK;
        (*target).nNumUsed = 0 as uint32_t;
        (*target).nNumOfElements = 0 as uint32_t;
        (*target).nNextFreeElement = (*source).nNextFreeElement;
        (*target).nInternalPointer = 0 as uint32_t;
        (*target).nTableSize = HT_MIN_SIZE as uint32_t;
        (*target).c2rust_unnamed.arData =
            (&raw const uninitialized_bucket as *mut ::core::ffi::c_char).offset(
                ((*target).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize,
            ) as *mut Bucket;
    } else if crate::zend_type_core::flags_any_set(zval_gc_flags((*source).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        (*target).u.flags = (*source).u.flags & HASH_FLAG_MASK as uint32_t;
        (*target).nTableMask = (*source).nTableMask;
        (*target).nNumUsed = (*source).nNumUsed;
        (*target).nNumOfElements = (*source).nNumOfElements;
        (*target).nNextFreeElement = (*source).nNextFreeElement;
        (*target).nTableSize = (*source).nTableSize;
        if crate::zend_type_core::flags_any_set((*source).u.flags, HASH_FLAG_PACKED as uint32_t) {
            (*target).c2rust_unnamed.arData = ((if 0 != 0 {
                (if ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((*target).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ) <= 8 as size_t
                {
                    _emalloc_8()
                } else {
                    (if ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((*target).nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ) <= 16 as size_t
                    {
                        _emalloc_16()
                    } else {
                        (if ((*target).nTableSize as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_add(
                                ((*target).nTableMask.wrapping_neg() as size_t)
                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                            ) <= 24 as size_t
                        {
                            _emalloc_24()
                        } else {
                            (if ((*target).nTableSize as size_t)
                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_add(
                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                ) <= 32 as size_t
                            {
                                _emalloc_32()
                            } else {
                                (if ((*target).nTableSize as size_t)
                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_add(
                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                    ) <= 40 as size_t
                                {
                                    _emalloc_40()
                                } else {
                                    (if ((*target).nTableSize as size_t)
                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_add(
                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                        ) <= 48 as size_t
                                    {
                                        _emalloc_48()
                                    } else {
                                        (if ((*target).nTableSize as size_t)
                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_add(
                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                            ) <= 56 as size_t
                                        {
                                            _emalloc_56()
                                        } else {
                                            (if ((*target).nTableSize as size_t)
                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                .wrapping_add(
                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                ) <= 64 as size_t
                                            {
                                                _emalloc_64()
                                            } else {
                                                (if ((*target).nTableSize as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                    .wrapping_add(
                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                    ) <= 80 as size_t
                                                {
                                                    _emalloc_80()
                                                } else {
                                                    (if ((*target).nTableSize as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                        .wrapping_add(
                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                        ) <= 96 as size_t
                                                    {
                                                        _emalloc_96()
                                                    } else {
                                                        (if ((*target).nTableSize as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                            .wrapping_add(
                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                            ) <= 112 as size_t
                                                        {
                                                            _emalloc_112()
                                                        } else {
                                                            (if ((*target).nTableSize as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                .wrapping_add(
                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                ) <= 128 as size_t
                                                            {
                                                                _emalloc_128()
                                                            } else {
                                                                (if ((*target).nTableSize as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                    .wrapping_add(
                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                    ) <= 160 as size_t
                                                                {
                                                                    _emalloc_160()
                                                                } else {
                                                                    (if ((*target).nTableSize as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                        .wrapping_add(
                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                        ) <= 192 as size_t
                                                                    {
                                                                        _emalloc_192()
                                                                    } else {
                                                                        (if ((*target).nTableSize as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                            .wrapping_add(
                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                            ) <= 224 as size_t
                                                                        {
                                                                            _emalloc_224()
                                                                        } else {
                                                                            (if ((*target).nTableSize as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                .wrapping_add(
                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                ) <= 256 as size_t
                                                                            {
                                                                                _emalloc_256()
                                                                            } else {
                                                                                (if ((*target).nTableSize as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                    .wrapping_add(
                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                    ) <= 320 as size_t
                                                                                {
                                                                                    _emalloc_320()
                                                                                } else {
                                                                                    (if ((*target).nTableSize as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                        .wrapping_add(
                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                        ) <= 384 as size_t
                                                                                    {
                                                                                        _emalloc_384()
                                                                                    } else {
                                                                                        (if ((*target).nTableSize as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                            .wrapping_add(
                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                            ) <= 448 as size_t
                                                                                        {
                                                                                            _emalloc_448()
                                                                                        } else {
                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                .wrapping_add(
                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                ) <= 512 as size_t
                                                                                            {
                                                                                                _emalloc_512()
                                                                                            } else {
                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                    .wrapping_add(
                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                    ) <= 640 as size_t
                                                                                                {
                                                                                                    _emalloc_640()
                                                                                                } else {
                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                        .wrapping_add(
                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                        ) <= 768 as size_t
                                                                                                    {
                                                                                                        _emalloc_768()
                                                                                                    } else {
                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                            .wrapping_add(
                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                            ) <= 896 as size_t
                                                                                                        {
                                                                                                            _emalloc_896()
                                                                                                        } else {
                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                .wrapping_add(
                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                ) <= 1024 as size_t
                                                                                                            {
                                                                                                                _emalloc_1024()
                                                                                                            } else {
                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                    .wrapping_add(
                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                    ) <= 1280 as size_t
                                                                                                                {
                                                                                                                    _emalloc_1280()
                                                                                                                } else {
                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                        .wrapping_add(
                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                        ) <= 1536 as size_t
                                                                                                                    {
                                                                                                                        _emalloc_1536()
                                                                                                                    } else {
                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                            .wrapping_add(
                                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                            ) <= 1792 as size_t
                                                                                                                        {
                                                                                                                            _emalloc_1792()
                                                                                                                        } else {
                                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                .wrapping_add(
                                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                ) <= 2048 as size_t
                                                                                                                            {
                                                                                                                                _emalloc_2048()
                                                                                                                            } else {
                                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                    .wrapping_add(
                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                    ) <= 2560 as size_t
                                                                                                                                {
                                                                                                                                    _emalloc_2560()
                                                                                                                                } else {
                                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                        .wrapping_add(
                                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                        ) <= 3072 as size_t
                                                                                                                                    {
                                                                                                                                        _emalloc_3072()
                                                                                                                                    } else {
                                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                            .wrapping_add(
                                                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                            )
                                                                                                                                            <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                * 1024 as ::core::ffi::c_int) as size_t)
                                                                                                                                                .wrapping_sub(
                                                                                                                                                    (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                        * 1 as ::core::ffi::c_int) as size_t,
                                                                                                                                                )
                                                                                                                                        {
                                                                                                                                            _emalloc_large(
                                                                                                                                                ((*target).nTableSize as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                                    .wrapping_add(
                                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                    ),
                                                                                                                                            )
                                                                                                                                        } else {
                                                                                                                                            _emalloc_huge(
                                                                                                                                                ((*target).nTableSize as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                                    .wrapping_add(
                                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                    ),
                                                                                                                                            )
                                                                                                                                        })
                                                                                                                                    })
                                                                                                                                })
                                                                                                                            })
                                                                                                                        })
                                                                                                                    })
                                                                                                                })
                                                                                                            })
                                                                                                        })
                                                                                                    })
                                                                                                })
                                                                                            })
                                                                                        })
                                                                                    })
                                                                                })
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        })
                    })
                })
            } else {
                _emalloc(
                    ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((*target).nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }) as *mut ::core::ffi::c_char)
                .offset(
                    ((*target).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
            (*target).nInternalPointer = (*source).nInternalPointer;
            memcpy(
                ((*target).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*target).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
                ((*source).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*source).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *const ::core::ffi::c_void,
                ((*source).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*source).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                    ),
            );
        } else {
            (*target).c2rust_unnamed.arData = ((if 0 != 0 {
                (if ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*target).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ) <= 8 as size_t
                {
                    _emalloc_8()
                } else {
                    (if ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*target).nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ) <= 16 as size_t
                    {
                        _emalloc_16()
                    } else {
                        (if ((*target).nTableSize as size_t)
                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_add(
                                ((*target).nTableMask.wrapping_neg() as size_t)
                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                            ) <= 24 as size_t
                        {
                            _emalloc_24()
                        } else {
                            (if ((*target).nTableSize as size_t)
                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_add(
                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                ) <= 32 as size_t
                            {
                                _emalloc_32()
                            } else {
                                (if ((*target).nTableSize as size_t)
                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                    .wrapping_add(
                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                    ) <= 40 as size_t
                                {
                                    _emalloc_40()
                                } else {
                                    (if ((*target).nTableSize as size_t)
                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_add(
                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                        ) <= 48 as size_t
                                    {
                                        _emalloc_48()
                                    } else {
                                        (if ((*target).nTableSize as size_t)
                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_add(
                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                            ) <= 56 as size_t
                                        {
                                            _emalloc_56()
                                        } else {
                                            (if ((*target).nTableSize as size_t)
                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                .wrapping_add(
                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                ) <= 64 as size_t
                                            {
                                                _emalloc_64()
                                            } else {
                                                (if ((*target).nTableSize as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                    .wrapping_add(
                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                    ) <= 80 as size_t
                                                {
                                                    _emalloc_80()
                                                } else {
                                                    (if ((*target).nTableSize as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                        .wrapping_add(
                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                        ) <= 96 as size_t
                                                    {
                                                        _emalloc_96()
                                                    } else {
                                                        (if ((*target).nTableSize as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                            .wrapping_add(
                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                            ) <= 112 as size_t
                                                        {
                                                            _emalloc_112()
                                                        } else {
                                                            (if ((*target).nTableSize as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                .wrapping_add(
                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                ) <= 128 as size_t
                                                            {
                                                                _emalloc_128()
                                                            } else {
                                                                (if ((*target).nTableSize as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                    .wrapping_add(
                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                    ) <= 160 as size_t
                                                                {
                                                                    _emalloc_160()
                                                                } else {
                                                                    (if ((*target).nTableSize as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                        .wrapping_add(
                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                        ) <= 192 as size_t
                                                                    {
                                                                        _emalloc_192()
                                                                    } else {
                                                                        (if ((*target).nTableSize as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                            .wrapping_add(
                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                            ) <= 224 as size_t
                                                                        {
                                                                            _emalloc_224()
                                                                        } else {
                                                                            (if ((*target).nTableSize as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                .wrapping_add(
                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                ) <= 256 as size_t
                                                                            {
                                                                                _emalloc_256()
                                                                            } else {
                                                                                (if ((*target).nTableSize as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                    .wrapping_add(
                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                    ) <= 320 as size_t
                                                                                {
                                                                                    _emalloc_320()
                                                                                } else {
                                                                                    (if ((*target).nTableSize as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                        .wrapping_add(
                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                        ) <= 384 as size_t
                                                                                    {
                                                                                        _emalloc_384()
                                                                                    } else {
                                                                                        (if ((*target).nTableSize as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                            .wrapping_add(
                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                            ) <= 448 as size_t
                                                                                        {
                                                                                            _emalloc_448()
                                                                                        } else {
                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                .wrapping_add(
                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                ) <= 512 as size_t
                                                                                            {
                                                                                                _emalloc_512()
                                                                                            } else {
                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                    .wrapping_add(
                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                    ) <= 640 as size_t
                                                                                                {
                                                                                                    _emalloc_640()
                                                                                                } else {
                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                        .wrapping_add(
                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                        ) <= 768 as size_t
                                                                                                    {
                                                                                                        _emalloc_768()
                                                                                                    } else {
                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                            .wrapping_add(
                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                            ) <= 896 as size_t
                                                                                                        {
                                                                                                            _emalloc_896()
                                                                                                        } else {
                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                .wrapping_add(
                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                ) <= 1024 as size_t
                                                                                                            {
                                                                                                                _emalloc_1024()
                                                                                                            } else {
                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                    .wrapping_add(
                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                    ) <= 1280 as size_t
                                                                                                                {
                                                                                                                    _emalloc_1280()
                                                                                                                } else {
                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                        .wrapping_add(
                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                        ) <= 1536 as size_t
                                                                                                                    {
                                                                                                                        _emalloc_1536()
                                                                                                                    } else {
                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                            .wrapping_add(
                                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                            ) <= 1792 as size_t
                                                                                                                        {
                                                                                                                            _emalloc_1792()
                                                                                                                        } else {
                                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                .wrapping_add(
                                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                ) <= 2048 as size_t
                                                                                                                            {
                                                                                                                                _emalloc_2048()
                                                                                                                            } else {
                                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                    .wrapping_add(
                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                    ) <= 2560 as size_t
                                                                                                                                {
                                                                                                                                    _emalloc_2560()
                                                                                                                                } else {
                                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                        .wrapping_add(
                                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                        ) <= 3072 as size_t
                                                                                                                                    {
                                                                                                                                        _emalloc_3072()
                                                                                                                                    } else {
                                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                            .wrapping_add(
                                                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                            )
                                                                                                                                            <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                * 1024 as ::core::ffi::c_int) as size_t)
                                                                                                                                                .wrapping_sub(
                                                                                                                                                    (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                        * 1 as ::core::ffi::c_int) as size_t,
                                                                                                                                                )
                                                                                                                                        {
                                                                                                                                            _emalloc_large(
                                                                                                                                                ((*target).nTableSize as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                                    .wrapping_add(
                                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                    ),
                                                                                                                                            )
                                                                                                                                        } else {
                                                                                                                                            _emalloc_huge(
                                                                                                                                                ((*target).nTableSize as size_t)
                                                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                                    .wrapping_add(
                                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                    ),
                                                                                                                                            )
                                                                                                                                        })
                                                                                                                                    })
                                                                                                                                })
                                                                                                                            })
                                                                                                                        })
                                                                                                                    })
                                                                                                                })
                                                                                                            })
                                                                                                        })
                                                                                                    })
                                                                                                })
                                                                                            })
                                                                                        })
                                                                                    })
                                                                                })
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        })
                    })
                })
            } else {
                _emalloc(
                    ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*target).nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }) as *mut ::core::ffi::c_char)
                .offset(
                    ((*target).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
            (*target).nInternalPointer = (*source).nInternalPointer;
            memcpy(
                ((*target).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*target).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
                ((*source).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                    -(((*source).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *const ::core::ffi::c_void,
                ((*source).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*source).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                    ),
            );
        }
    } else if crate::zend_type_core::flags_any_set((*source).u.flags, HASH_FLAG_PACKED as uint32_t) {
        (*target).u.flags = (*source).u.flags & HASH_FLAG_MASK as uint32_t;
        (*target).nTableMask = HT_MIN_MASK;
        (*target).nNumUsed = (*source).nNumUsed;
        (*target).nNumOfElements = (*source).nNumOfElements;
        (*target).nNextFreeElement = (*source).nNextFreeElement;
        (*target).nTableSize = (*source).nTableSize;
        (*target).c2rust_unnamed.arData = ((if 0 != 0 {
            (if ((*target).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ) <= 8 as size_t
            {
                _emalloc_8()
            } else {
                (if ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                            as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ) <= 16 as size_t
                {
                    _emalloc_16()
                } else {
                    (if ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ) <= 24 as size_t
                    {
                        _emalloc_24()
                    } else {
                        (if ((*target).nTableSize as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_add(
                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                    as size_t)
                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                            ) <= 32 as size_t
                        {
                            _emalloc_32()
                        } else {
                            (if ((*target).nTableSize as size_t)
                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_add(
                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                        as size_t)
                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                ) <= 40 as size_t
                            {
                                _emalloc_40()
                            } else {
                                (if ((*target).nTableSize as size_t)
                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_add(
                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                            as size_t)
                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                    ) <= 48 as size_t
                                {
                                    _emalloc_48()
                                } else {
                                    (if ((*target).nTableSize as size_t)
                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_add(
                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                as size_t)
                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                        ) <= 56 as size_t
                                    {
                                        _emalloc_56()
                                    } else {
                                        (if ((*target).nTableSize as size_t)
                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_add(
                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                    as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                            ) <= 64 as size_t
                                        {
                                            _emalloc_64()
                                        } else {
                                            (if ((*target).nTableSize as size_t)
                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                .wrapping_add(
                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                        as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                ) <= 80 as size_t
                                            {
                                                _emalloc_80()
                                            } else {
                                                (if ((*target).nTableSize as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                    .wrapping_add(
                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                            as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                    ) <= 96 as size_t
                                                {
                                                    _emalloc_96()
                                                } else {
                                                    (if ((*target).nTableSize as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                        .wrapping_add(
                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                        ) <= 112 as size_t
                                                    {
                                                        _emalloc_112()
                                                    } else {
                                                        (if ((*target).nTableSize as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                            .wrapping_add(
                                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                    as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                            ) <= 128 as size_t
                                                        {
                                                            _emalloc_128()
                                                        } else {
                                                            (if ((*target).nTableSize as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                .wrapping_add(
                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                        as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                ) <= 160 as size_t
                                                            {
                                                                _emalloc_160()
                                                            } else {
                                                                (if ((*target).nTableSize as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                    .wrapping_add(
                                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                            as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                    ) <= 192 as size_t
                                                                {
                                                                    _emalloc_192()
                                                                } else {
                                                                    (if ((*target).nTableSize as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                        .wrapping_add(
                                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                        ) <= 224 as size_t
                                                                    {
                                                                        _emalloc_224()
                                                                    } else {
                                                                        (if ((*target).nTableSize as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                            .wrapping_add(
                                                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                    as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                            ) <= 256 as size_t
                                                                        {
                                                                            _emalloc_256()
                                                                        } else {
                                                                            (if ((*target).nTableSize as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                .wrapping_add(
                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                        as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                ) <= 320 as size_t
                                                                            {
                                                                                _emalloc_320()
                                                                            } else {
                                                                                (if ((*target).nTableSize as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                    .wrapping_add(
                                                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                            as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                    ) <= 384 as size_t
                                                                                {
                                                                                    _emalloc_384()
                                                                                } else {
                                                                                    (if ((*target).nTableSize as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                        .wrapping_add(
                                                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                        ) <= 448 as size_t
                                                                                    {
                                                                                        _emalloc_448()
                                                                                    } else {
                                                                                        (if ((*target).nTableSize as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                            .wrapping_add(
                                                                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                    as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                            ) <= 512 as size_t
                                                                                        {
                                                                                            _emalloc_512()
                                                                                        } else {
                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                .wrapping_add(
                                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                        as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                ) <= 640 as size_t
                                                                                            {
                                                                                                _emalloc_640()
                                                                                            } else {
                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                    .wrapping_add(
                                                                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                            as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                    ) <= 768 as size_t
                                                                                                {
                                                                                                    _emalloc_768()
                                                                                                } else {
                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                        .wrapping_add(
                                                                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                        ) <= 896 as size_t
                                                                                                    {
                                                                                                        _emalloc_896()
                                                                                                    } else {
                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                            .wrapping_add(
                                                                                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                    as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                            ) <= 1024 as size_t
                                                                                                        {
                                                                                                            _emalloc_1024()
                                                                                                        } else {
                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                .wrapping_add(
                                                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                        as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                ) <= 1280 as size_t
                                                                                                            {
                                                                                                                _emalloc_1280()
                                                                                                            } else {
                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                    .wrapping_add(
                                                                                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                            as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                    ) <= 1536 as size_t
                                                                                                                {
                                                                                                                    _emalloc_1536()
                                                                                                                } else {
                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                        .wrapping_add(
                                                                                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                        ) <= 1792 as size_t
                                                                                                                    {
                                                                                                                        _emalloc_1792()
                                                                                                                    } else {
                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                            .wrapping_add(
                                                                                                                                ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                    as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                            ) <= 2048 as size_t
                                                                                                                        {
                                                                                                                            _emalloc_2048()
                                                                                                                        } else {
                                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                .wrapping_add(
                                                                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                        as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                ) <= 2560 as size_t
                                                                                                                            {
                                                                                                                                _emalloc_2560()
                                                                                                                            } else {
                                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                    .wrapping_add(
                                                                                                                                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                            as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                    ) <= 3072 as size_t
                                                                                                                                {
                                                                                                                                    _emalloc_3072()
                                                                                                                                } else {
                                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                        .wrapping_add(
                                                                                                                                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                                as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                        )
                                                                                                                                        <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                            * 1024 as ::core::ffi::c_int) as size_t)
                                                                                                                                            .wrapping_sub(
                                                                                                                                                (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                    * 1 as ::core::ffi::c_int) as size_t,
                                                                                                                                            )
                                                                                                                                    {
                                                                                                                                        _emalloc_large(
                                                                                                                                            ((*target).nTableSize as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                                .wrapping_add(
                                                                                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                                        as size_t)
                                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                ),
                                                                                                                                        )
                                                                                                                                    } else {
                                                                                                                                        _emalloc_huge(
                                                                                                                                            ((*target).nTableSize as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                                                                                                                                                .wrapping_add(
                                                                                                                                                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                                                                                                                                                        as size_t)
                                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                ),
                                                                                                                                        )
                                                                                                                                    })
                                                                                                                                })
                                                                                                                            })
                                                                                                                        })
                                                                                                                    })
                                                                                                                })
                                                                                                            })
                                                                                                        })
                                                                                                    })
                                                                                                })
                                                                                            })
                                                                                        })
                                                                                    })
                                                                                })
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        })
                    })
                })
            })
        } else {
            _emalloc(
                ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg()
                            as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }) as *mut ::core::ffi::c_char)
            .offset(
                ((*target).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *mut Bucket;
        (*target).nInternalPointer = if (*source).nInternalPointer < (*source).nNumUsed {
            (*source).nInternalPointer
        } else {
            0 as uint32_t
        };
        *(*target)
            .c2rust_unnamed
            .arHash
            .offset(-(2 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
        *(*target)
            .c2rust_unnamed
            .arHash
            .offset(-(1 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
        if (*target).nNumUsed == (*target).nNumOfElements {
            zend_array_dup_packed_elements(source, target, 0 as ::core::ffi::c_int != 0);
        } else {
            zend_array_dup_packed_elements(source, target, 1 as ::core::ffi::c_int != 0);
        }
    } else {
        (*target).u.flags =
            (*source).u.flags & (HASH_FLAG_MASK & !HASH_FLAG_HAS_EMPTY_IND) as uint32_t;
        (*target).nTableMask = (*source).nTableMask;
        (*target).nNextFreeElement = (*source).nNextFreeElement;
        (*target).nInternalPointer = if (*source).nInternalPointer < (*source).nNumUsed {
            (*source).nInternalPointer
        } else {
            0 as uint32_t
        };
        (*target).nTableSize = (*source).nTableSize;
        (*target).c2rust_unnamed.arData = ((if 0 != 0 {
            (if ((*target).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*target).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ) <= 8 as size_t
            {
                _emalloc_8()
            } else {
                (if ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*target).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ) <= 16 as size_t
                {
                    _emalloc_16()
                } else {
                    (if ((*target).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*target).nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ) <= 24 as size_t
                    {
                        _emalloc_24()
                    } else {
                        (if ((*target).nTableSize as size_t)
                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_add(
                                ((*target).nTableMask.wrapping_neg() as size_t)
                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                            ) <= 32 as size_t
                        {
                            _emalloc_32()
                        } else {
                            (if ((*target).nTableSize as size_t)
                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_add(
                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                ) <= 40 as size_t
                            {
                                _emalloc_40()
                            } else {
                                (if ((*target).nTableSize as size_t)
                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                    .wrapping_add(
                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                    ) <= 48 as size_t
                                {
                                    _emalloc_48()
                                } else {
                                    (if ((*target).nTableSize as size_t)
                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_add(
                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                        ) <= 56 as size_t
                                    {
                                        _emalloc_56()
                                    } else {
                                        (if ((*target).nTableSize as size_t)
                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_add(
                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                            ) <= 64 as size_t
                                        {
                                            _emalloc_64()
                                        } else {
                                            (if ((*target).nTableSize as size_t)
                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                .wrapping_add(
                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                ) <= 80 as size_t
                                            {
                                                _emalloc_80()
                                            } else {
                                                (if ((*target).nTableSize as size_t)
                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                    .wrapping_add(
                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                    ) <= 96 as size_t
                                                {
                                                    _emalloc_96()
                                                } else {
                                                    (if ((*target).nTableSize as size_t)
                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                        .wrapping_add(
                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                        ) <= 112 as size_t
                                                    {
                                                        _emalloc_112()
                                                    } else {
                                                        (if ((*target).nTableSize as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                            .wrapping_add(
                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                            ) <= 128 as size_t
                                                        {
                                                            _emalloc_128()
                                                        } else {
                                                            (if ((*target).nTableSize as size_t)
                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                .wrapping_add(
                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                ) <= 160 as size_t
                                                            {
                                                                _emalloc_160()
                                                            } else {
                                                                (if ((*target).nTableSize as size_t)
                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                    .wrapping_add(
                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                    ) <= 192 as size_t
                                                                {
                                                                    _emalloc_192()
                                                                } else {
                                                                    (if ((*target).nTableSize as size_t)
                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                        .wrapping_add(
                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                        ) <= 224 as size_t
                                                                    {
                                                                        _emalloc_224()
                                                                    } else {
                                                                        (if ((*target).nTableSize as size_t)
                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                            .wrapping_add(
                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                            ) <= 256 as size_t
                                                                        {
                                                                            _emalloc_256()
                                                                        } else {
                                                                            (if ((*target).nTableSize as size_t)
                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                .wrapping_add(
                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                ) <= 320 as size_t
                                                                            {
                                                                                _emalloc_320()
                                                                            } else {
                                                                                (if ((*target).nTableSize as size_t)
                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                    .wrapping_add(
                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                    ) <= 384 as size_t
                                                                                {
                                                                                    _emalloc_384()
                                                                                } else {
                                                                                    (if ((*target).nTableSize as size_t)
                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                        .wrapping_add(
                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                        ) <= 448 as size_t
                                                                                    {
                                                                                        _emalloc_448()
                                                                                    } else {
                                                                                        (if ((*target).nTableSize as size_t)
                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                            .wrapping_add(
                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                            ) <= 512 as size_t
                                                                                        {
                                                                                            _emalloc_512()
                                                                                        } else {
                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                .wrapping_add(
                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                ) <= 640 as size_t
                                                                                            {
                                                                                                _emalloc_640()
                                                                                            } else {
                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                    .wrapping_add(
                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                    ) <= 768 as size_t
                                                                                                {
                                                                                                    _emalloc_768()
                                                                                                } else {
                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                        .wrapping_add(
                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                        ) <= 896 as size_t
                                                                                                    {
                                                                                                        _emalloc_896()
                                                                                                    } else {
                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                            .wrapping_add(
                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                            ) <= 1024 as size_t
                                                                                                        {
                                                                                                            _emalloc_1024()
                                                                                                        } else {
                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                .wrapping_add(
                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                ) <= 1280 as size_t
                                                                                                            {
                                                                                                                _emalloc_1280()
                                                                                                            } else {
                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                    .wrapping_add(
                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                    ) <= 1536 as size_t
                                                                                                                {
                                                                                                                    _emalloc_1536()
                                                                                                                } else {
                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                        .wrapping_add(
                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                        ) <= 1792 as size_t
                                                                                                                    {
                                                                                                                        _emalloc_1792()
                                                                                                                    } else {
                                                                                                                        (if ((*target).nTableSize as size_t)
                                                                                                                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                            .wrapping_add(
                                                                                                                                ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                            ) <= 2048 as size_t
                                                                                                                        {
                                                                                                                            _emalloc_2048()
                                                                                                                        } else {
                                                                                                                            (if ((*target).nTableSize as size_t)
                                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                .wrapping_add(
                                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                ) <= 2560 as size_t
                                                                                                                            {
                                                                                                                                _emalloc_2560()
                                                                                                                            } else {
                                                                                                                                (if ((*target).nTableSize as size_t)
                                                                                                                                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                    .wrapping_add(
                                                                                                                                        ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                    ) <= 3072 as size_t
                                                                                                                                {
                                                                                                                                    _emalloc_3072()
                                                                                                                                } else {
                                                                                                                                    (if ((*target).nTableSize as size_t)
                                                                                                                                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                        .wrapping_add(
                                                                                                                                            ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                        )
                                                                                                                                        <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                            * 1024 as ::core::ffi::c_int) as size_t)
                                                                                                                                            .wrapping_sub(
                                                                                                                                                (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                    * 1 as ::core::ffi::c_int) as size_t,
                                                                                                                                            )
                                                                                                                                    {
                                                                                                                                        _emalloc_large(
                                                                                                                                            ((*target).nTableSize as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                                .wrapping_add(
                                                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                ),
                                                                                                                                        )
                                                                                                                                    } else {
                                                                                                                                        _emalloc_huge(
                                                                                                                                            ((*target).nTableSize as size_t)
                                                                                                                                                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                                                                                                                                                .wrapping_add(
                                                                                                                                                    ((*target).nTableMask.wrapping_neg() as size_t)
                                                                                                                                                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                                                                                                                                                ),
                                                                                                                                        )
                                                                                                                                    })
                                                                                                                                })
                                                                                                                            })
                                                                                                                        })
                                                                                                                    })
                                                                                                                })
                                                                                                            })
                                                                                                        })
                                                                                                    })
                                                                                                })
                                                                                            })
                                                                                        })
                                                                                    })
                                                                                })
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        })
                    })
                })
            })
        } else {
            _emalloc(
                ((*target).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*target).nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }) as *mut ::core::ffi::c_char)
            .offset(
                ((*target).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *mut Bucket;
        let mut p: *mut ::core::ffi::c_char = (*target)
            .c2rust_unnamed
            .arHash
            .offset((*target).nTableMask as int32_t as isize)
            as *mut uint32_t
            as *mut ::core::ffi::c_char;
        let mut size: size_t = ((*target).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
        if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            memset(
                p as *mut ::core::ffi::c_void,
                HT_INVALID_IDX as ::core::ffi::c_int,
                size,
            );
        } else {
            let mut xmm0: __m128i = _mm_setzero_si128();
            xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
            loop {
                _mm_storeu_si128(p as *mut __m128i_u, xmm0);
                _mm_storeu_si128(
                    p.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                p = p.offset(64 as ::core::ffi::c_int as isize);
                size = size.wrapping_sub(64 as size_t);
                if !(crate::zend_type_core::value_is_nonzero(size)) {
                    break;
                }
            }
        }
        if (*target).u.flags & (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t
            != 0 as uint32_t
        {
            if (*source).nNumUsed == (*source).nNumOfElements {
                idx = zend_array_dup_elements(
                    source,
                    target,
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                );
            } else {
                idx = zend_array_dup_elements(
                    source,
                    target,
                    1 as ::core::ffi::c_int != 0,
                    1 as ::core::ffi::c_int != 0,
                );
            }
        } else if (*source).nNumUsed == (*source).nNumOfElements {
            idx = zend_array_dup_elements(
                source,
                target,
                0 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
            );
        } else {
            idx = zend_array_dup_elements(
                source,
                target,
                0 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
        }
        (*target).nNumUsed = idx;
        (*target).nNumOfElements = idx;
    }
    return target;
}
#[no_mangle]
pub unsafe extern "C" fn zend_array_to_list(mut source: *const HashTable) -> *mut HashTable {
    let mut result: *mut HashTable = _zend_new_array(zend_hash_num_elements(source));
    zend_hash_real_init_packed(result);
    let mut __fill_ht: *mut HashTable = result;
    let mut __fill_val: *mut zval = (*__fill_ht)
        .c2rust_unnamed
        .arPacked
        .offset((*__fill_ht).nNumUsed as isize);
    let mut __fill_idx: uint32_t = (*__fill_ht).nNumUsed;
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = source;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while crate::zend_type_core::value_is_positive(_count) {
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            entry = _z;
            if (zval_get_type(entry) as ::core::ffi::c_int == 10 as ::core::ffi::c_int
                && zval_refcount_p(entry) == 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                entry = &raw mut (*(*entry).value.ref_0).val as *mut zval;
            }
            let mut _pz: *mut zval = entry;
            if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            let mut _z1: *mut zval = __fill_val;
            let mut _z2: *const zval = entry;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            __fill_val = __fill_val.offset(1);
            __fill_idx = __fill_idx.wrapping_add(1);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    (*__fill_ht).nNumOfElements = (*__fill_ht)
        .nNumOfElements
        .wrapping_add(__fill_idx.wrapping_sub((*__fill_ht).nNumUsed));
    (*__fill_ht).nNumUsed = __fill_idx;
    (*__fill_ht).nNextFreeElement = __fill_idx as zend_long;
    (*__fill_ht).nInternalPointer = 0 as uint32_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_merge(
    mut target: *mut HashTable,
    mut source: *const HashTable,
    mut pCopyConstructor: copy_ctor_func_t,
    mut overwrite: bool,
) {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut t: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut s: *mut zval = ::core::ptr::null_mut::<zval>();
    if overwrite {
        if crate::zend_type_core::flags_any_set((*source).u.flags, HASH_FLAG_PACKED as uint32_t) {
            idx = 0 as uint32_t;
            while idx < (*source).nNumUsed {
                s = (*source).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
                if !((crate::zend_type_core::value_is_zero(zval_get_type(s) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    t = zend_hash_index_update(target, idx as zend_ulong, s) as *mut zval;
                    if pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                }
                idx = idx.wrapping_add(1);
            }
            return;
        }
        idx = 0 as uint32_t;
        while idx < (*source).nNumUsed {
            p = (*source).c2rust_unnamed.arData.offset(idx as isize);
            s = &raw mut (*p).val as *mut zval;
            if (zval_get_type(s) as ::core::ffi::c_int == 12 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                s = (*s).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(s) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
                    t = _zend_hash_add_or_update_i(
                        target,
                        (*p).key as *mut zend_string,
                        s,
                        (HASH_UPDATE | HASH_UPDATE_INDIRECT) as uint32_t,
                    );
                    if pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                } else {
                    t = zend_hash_index_update(target, (*p).h, s) as *mut zval;
                    if pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                }
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        if crate::zend_type_core::flags_any_set((*source).u.flags, HASH_FLAG_PACKED as uint32_t) {
            idx = 0 as uint32_t;
            while idx < (*source).nNumUsed {
                s = (*source).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
                if !((crate::zend_type_core::value_is_zero(zval_get_type(s) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    t = zend_hash_index_add(target, idx as zend_ulong, s) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(t.is_null()) && pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                }
                idx = idx.wrapping_add(1);
            }
            return;
        }
        idx = 0 as uint32_t;
        while idx < (*source).nNumUsed {
            p = (*source).c2rust_unnamed.arData.offset(idx as isize);
            s = &raw mut (*p).val as *mut zval;
            if (zval_get_type(s) as ::core::ffi::c_int == 12 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                s = (*s).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(s) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
                    t = _zend_hash_add_or_update_i(
                        target,
                        (*p).key as *mut zend_string,
                        s,
                        (HASH_ADD | HASH_UPDATE_INDIRECT) as uint32_t,
                    );
                    if crate::zend_type_core::ptr_is_present(t.is_null()) && pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                } else {
                    t = zend_hash_index_add(target, (*p).h, s) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(t.is_null()) && pCopyConstructor.is_some() {
                        pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                    }
                }
            }
            idx = idx.wrapping_add(1);
        }
    };
}
pub unsafe extern "C" fn zend_hash_replace_checker_wrapper(
    mut target: *mut HashTable,
    mut source_data: *mut zval,
    mut h: zend_ulong,
    mut key: *mut zend_string,
    mut pParam: *mut ::core::ffi::c_void,
    mut merge_checker_func: merge_checker_func_t,
) -> bool {
    let mut hash_key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    hash_key.h = h;
    hash_key.key = key as *mut zend_string;
    return merge_checker_func.expect("non-null function pointer")(
        target,
        source_data as *mut zval,
        &raw mut hash_key,
        pParam,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_merge_ex(
    mut target: *mut HashTable,
    mut source: *const HashTable,
    mut pCopyConstructor: copy_ctor_func_t,
    mut pMergeSource: merge_checker_func_t,
    mut pParam: *mut ::core::ffi::c_void,
) {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut t: *mut zval = ::core::ptr::null_mut::<zval>();
    idx = 0 as uint32_t;
    while idx < (*source).nNumUsed {
        p = (*source).c2rust_unnamed.arData.offset(idx as isize);
        if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            if zend_hash_replace_checker_wrapper(
                target,
                &raw mut (*p).val,
                (*p).h,
                (*p).key as *mut zend_string,
                pParam,
                pMergeSource,
            ) {
                t = zend_hash_update(target, (*p).key as *mut zend_string, &raw mut (*p).val)
                    as *mut zval;
                if pCopyConstructor.is_some() {
                    pCopyConstructor.expect("non-null function pointer")(t as *mut zval);
                }
            }
        }
        idx = idx.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_find(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    zend_string_hash_val(key as *mut zend_string);
    p = zend_hash_find_bucket(ht, key);
    return if crate::zend_type_core::ptr_is_present(p.is_null()) {
        &raw mut (*p).val
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_find_known_hash(
    mut ht: *const HashTable,
    mut key: *const zend_string,
) -> *mut zval {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    p = zend_hash_find_bucket(ht, key);
    return if crate::zend_type_core::ptr_is_present(p.is_null()) {
        &raw mut (*p).val
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_str_find(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut h: zend_ulong = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    h = zend_inline_hash_func(str, len);
    p = zend_hash_str_find_bucket(ht, str, len, h);
    return if crate::zend_type_core::ptr_is_present(p.is_null()) {
        &raw mut (*p).val
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_index_find(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if h < (*ht).nNumUsed as zend_ulong {
            let mut zv: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(h as isize);
            if zval_get_type(zv) as ::core::ffi::c_int != IS_UNDEF {
                return zv as *mut zval;
            }
        }
        return ::core::ptr::null_mut::<zval>();
    }
    p = zend_hash_index_find_bucket(ht, h);
    return if crate::zend_type_core::ptr_is_present(p.is_null()) {
        &raw mut (*p).val
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn _zend_hash_index_find(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    p = zend_hash_index_find_bucket(ht, h);
    return if crate::zend_type_core::ptr_is_present(p.is_null()) {
        &raw mut (*p).val
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_internal_pointer_reset_ex(
    mut ht: *const HashTable,
    mut pos: *mut HashPosition,
) {
    *pos = _zend_hash_get_valid_pos(ht, 0 as HashPosition);
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_internal_pointer_end_ex(
    mut ht: *const HashTable,
    mut pos: *mut HashPosition,
) {
    let mut idx: uint32_t = 0;
    idx = (*ht).nNumUsed;
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            if zval_get_type((*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval)
                as ::core::ffi::c_int
                != IS_UNDEF
            {
                *pos = idx as HashPosition;
                return;
            }
        }
    } else {
        while crate::zend_type_core::value_is_positive(idx) {
            idx = idx.wrapping_sub(1);
            if zval_get_type(&raw mut (*(*ht).c2rust_unnamed.arData.offset(idx as isize)).val)
                as ::core::ffi::c_int
                != IS_UNDEF
            {
                *pos = idx as HashPosition;
                return;
            }
        }
    }
    *pos = (*ht).nNumUsed as HashPosition;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_move_forward_ex(
    mut ht: *const HashTable,
    mut pos: *mut HashPosition,
) -> zend_result {
    let mut idx: uint32_t = 0;
    idx = _zend_hash_get_valid_pos(ht, *pos) as uint32_t;
    if idx < (*ht).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            loop {
                idx = idx.wrapping_add(1);
                if idx >= (*ht).nNumUsed {
                    *pos = (*ht).nNumUsed as HashPosition;
                    return SUCCESS;
                }
                if zval_get_type((*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval)
                    as ::core::ffi::c_int
                    != IS_UNDEF
                {
                    *pos = idx as HashPosition;
                    return SUCCESS;
                }
            }
        } else {
            loop {
                idx = idx.wrapping_add(1);
                if idx >= (*ht).nNumUsed {
                    *pos = (*ht).nNumUsed as HashPosition;
                    return SUCCESS;
                }
                if zval_get_type(&raw mut (*(*ht).c2rust_unnamed.arData.offset(idx as isize)).val)
                    as ::core::ffi::c_int
                    != IS_UNDEF
                {
                    *pos = idx as HashPosition;
                    return SUCCESS;
                }
            }
        }
    } else {
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_move_backwards_ex(
    mut ht: *const HashTable,
    mut pos: *mut HashPosition,
) -> zend_result {
    let mut idx: uint32_t = *pos;
    if idx < (*ht).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            while crate::zend_type_core::value_is_positive(idx) {
                idx = idx.wrapping_sub(1);
                if zval_get_type((*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval)
                    as ::core::ffi::c_int
                    != IS_UNDEF
                {
                    *pos = idx as HashPosition;
                    return SUCCESS;
                }
            }
        } else {
            while crate::zend_type_core::value_is_positive(idx) {
                idx = idx.wrapping_sub(1);
                if zval_get_type(&raw mut (*(*ht).c2rust_unnamed.arData.offset(idx as isize)).val)
                    as ::core::ffi::c_int
                    != IS_UNDEF
                {
                    *pos = idx as HashPosition;
                    return SUCCESS;
                }
            }
        }
        *pos = (*ht).nNumUsed as HashPosition;
        return SUCCESS;
    } else {
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_key_ex(
    mut ht: *const HashTable,
    mut str_index: *mut *mut zend_string,
    mut num_index: *mut zend_ulong,
    mut pos: *const HashPosition,
) -> zend_hash_key_type {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    idx = _zend_hash_get_valid_pos(ht, *pos) as uint32_t;
    if idx < (*ht).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            *num_index = idx as zend_ulong;
            return HASH_KEY_IS_LONG;
        }
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
            *str_index = (*p).key as *mut zend_string;
            return HASH_KEY_IS_STRING;
        } else {
            *num_index = (*p).h;
            return HASH_KEY_IS_LONG;
        }
    }
    return HASH_KEY_NON_EXISTENT;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_key_zval_ex(
    mut ht: *const HashTable,
    mut key: *mut zval,
    mut pos: *const HashPosition,
) {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    idx = _zend_hash_get_valid_pos(ht, *pos) as uint32_t;
    if idx >= (*ht).nNumUsed {
        (*key).u1.type_info = IS_NULL as uint32_t;
    } else {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            let mut __z: *mut zval = key;
            (*__z).value.lval = idx as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
            let mut __z_0: *mut zval = key;
            let mut __s: *mut zend_string = (*p).key as *mut zend_string;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s).gc);
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else {
            let mut __z_1: *mut zval = key;
            (*__z_1).value.lval = (*p).h as zend_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_key_type_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> zend_hash_key_type {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    idx = _zend_hash_get_valid_pos(ht, *pos) as uint32_t;
    if idx < (*ht).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            return HASH_KEY_IS_LONG;
        }
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
            return HASH_KEY_IS_STRING;
        } else {
            return HASH_KEY_IS_LONG;
        }
    }
    return HASH_KEY_NON_EXISTENT;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_get_current_data_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut zval {
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    idx = _zend_hash_get_valid_pos(ht, *pos) as uint32_t;
    if idx < (*ht).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            return (*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
        }
        p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        return &raw mut (*p).val;
    } else {
        return ::core::ptr::null_mut::<zval>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_bucket_swap(mut p: *mut Bucket, mut q: *mut Bucket) {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut h: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    val = (*p).val as zval;
    h = (*p).h;
    key = (*p).key as *mut zend_string;
    (*p).val = (*q).val;
    (*p).h = (*q).h;
    (*p).key = (*q).key;
    (*q).val = val as zval;
    (*q).h = h;
    (*q).key = key as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_bucket_renum_swap(mut p: *mut Bucket, mut q: *mut Bucket) {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    val = (*p).val as zval;
    (*p).val = (*q).val;
    (*q).val = val as zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_bucket_packed_swap(mut p: *mut Bucket, mut q: *mut Bucket) {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut h: zend_ulong = 0;
    val = (*p).val as zval;
    h = (*p).h;
    (*p).val = (*q).val;
    (*p).h = (*q).h;
    (*q).val = val as zval;
    (*q).h = h;
}
pub unsafe extern "C" fn zend_hash_sort_internal(
    mut ht: *mut HashTable,
    mut sort: sort_func_t,
    mut compar: bucket_compare_func_t,
    mut renumber: bool,
) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    if !((*ht).nNumOfElements > 1 as uint32_t)
        && !(crate::zend_type_core::value_is_nonzero(renumber as ::core::ffi::c_int) && crate::zend_type_core::value_is_positive((*ht).nNumOfElements))
    {
        return;
    }
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        zend_hash_packed_to_hash(ht);
    }
    if (*ht).nNumUsed == (*ht).nNumOfElements {
        i = 0 as uint32_t;
        while i < (*ht).nNumUsed {
            (*(*ht).c2rust_unnamed.arData.offset(i as isize))
                .val
                .u2
                .extra = i;
            i = i.wrapping_add(1);
        }
    } else {
        j = 0 as uint32_t;
        i = 0 as uint32_t;
        while j < (*ht).nNumUsed {
            p = (*ht).c2rust_unnamed.arData.offset(j as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if i != j {
                    *(*ht).c2rust_unnamed.arData.offset(i as isize) = *p;
                }
                (*(*ht).c2rust_unnamed.arData.offset(i as isize))
                    .val
                    .u2
                    .extra = i;
                i = i.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        (*ht).nNumUsed = i;
    }
    if !(crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t)) {
        let mut p_0: *mut ::core::ffi::c_char = (*ht)
            .c2rust_unnamed
            .arHash
            .offset((*ht).nTableMask as int32_t as isize)
            as *mut uint32_t
            as *mut ::core::ffi::c_char;
        let mut size: size_t = ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
        if (size < 64 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            memset(
                p_0 as *mut ::core::ffi::c_void,
                HT_INVALID_IDX as ::core::ffi::c_int,
                size,
            );
        } else {
            let mut xmm0: __m128i = _mm_setzero_si128();
            xmm0 = _mm_cmpeq_epi8(xmm0, xmm0);
            loop {
                _mm_storeu_si128(p_0 as *mut __m128i_u, xmm0);
                _mm_storeu_si128(
                    p_0.offset(16 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p_0.offset(32 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                _mm_storeu_si128(
                    p_0.offset(48 as ::core::ffi::c_int as isize) as *mut __m128i_u,
                    xmm0,
                );
                p_0 = p_0.offset(64 as ::core::ffi::c_int as isize);
                size = size.wrapping_sub(64 as size_t);
                if !(crate::zend_type_core::value_is_nonzero(size)) {
                    break;
                }
            }
        }
    }
    sort.expect("non-null function pointer")(
        (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
        (*ht).nNumUsed as size_t,
        ::core::mem::size_of::<Bucket>() as size_t,
        ::core::mem::transmute::<bucket_compare_func_t, compare_func_t>(compar),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ()>,
            swap_func_t,
        >(if crate::zend_type_core::value_is_nonzero(renumber as ::core::ffi::c_int) {
            Some(
                zend_hash_bucket_renum_swap as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> (),
            )
        } else if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            Some(
                zend_hash_bucket_packed_swap
                    as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> (),
            )
        } else {
            Some(zend_hash_bucket_swap as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ())
        }),
    );
    (*ht).nInternalPointer = 0 as uint32_t;
    if renumber {
        j = 0 as uint32_t;
        while j < i {
            p = (*ht).c2rust_unnamed.arData.offset(j as isize);
            (*p).h = j as zend_ulong;
            if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
                zend_string_release((*p).key as *mut zend_string);
                (*p).key = ::core::ptr::null_mut::<zend_string>();
            }
            j = j.wrapping_add(1);
        }
        (*ht).nNextFreeElement = i as zend_long;
    }
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if !renumber {
            zend_hash_packed_to_hash(ht);
        }
    } else if renumber {
        let mut new_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut old_data: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        let mut old_buckets: *mut Bucket = (*ht).c2rust_unnamed.arData;
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        new_data = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        } else if 0 != 0 {
            if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ht).nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ht).nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ht).nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((-(2 as ::core::ffi::c_int) as uint32_t).wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        };
        (*ht).u.flags |= (HASH_FLAG_PACKED | HASH_FLAG_STATIC_KEYS) as uint32_t;
        (*ht).nTableMask = HT_MIN_MASK;
        (*ht).c2rust_unnamed.arData = (new_data as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        p = old_buckets;
        zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
        i = 0 as uint32_t;
        while i < (*ht).nTableSize {
            let mut _z1: *mut zval = zv;
            let mut _z2: *const zval = &raw mut (*p).val;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            zv = zv.offset(1);
            p = p.offset(1);
            i = i.wrapping_add(1);
        }
        if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(old_data);
        } else {
            _efree(old_data);
        };
        *(*ht)
            .c2rust_unnamed
            .arHash
            .offset(-(2 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
        *(*ht)
            .c2rust_unnamed
            .arHash
            .offset(-(1 as ::core::ffi::c_int) as int32_t as isize) = HT_INVALID_IDX;
    } else {
        zend_hash_rehash(ht);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_sort_ex(
    mut ht: *mut HashTable,
    mut sort: sort_func_t,
    mut compar: bucket_compare_func_t,
    mut renumber: bool,
) {
    zend_hash_sort_internal(ht, sort, compar, renumber);
}
#[no_mangle]
pub unsafe extern "C" fn zend_array_sort_ex(
    mut ht: *mut HashTable,
    mut sort: sort_func_t,
    mut compar: bucket_compare_func_t,
    mut renumber: bool,
) {
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        zend_hash_packed_to_hash(ht);
    }
    zend_gc_addref(&raw mut (*ht).gc);
    zend_hash_sort_internal(ht, sort, compar, renumber);
    if (zend_gc_delref(&raw mut (*ht).gc) == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_array_destroy(ht);
    } else {
        gc_check_possible_root(ht as *mut zend_refcounted);
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_hash_compare_impl(
    mut ht1: *const HashTable,
    mut ht2: *const HashTable,
    mut compar: compare_func_t,
    mut ordered: bool,
) -> ::core::ffi::c_int {
    let mut idx1: uint32_t = 0;
    let mut idx2: uint32_t = 0;
    let mut key1: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut key2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h1: zend_ulong = 0;
    let mut h2: zend_ulong = 0;
    let mut pData1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pData2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: ::core::ffi::c_int = 0;
    if (*ht1).nNumOfElements != (*ht2).nNumOfElements {
        return if (*ht1).nNumOfElements > (*ht2).nNumOfElements {
            1 as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        };
    }
    idx1 = 0 as uint32_t;
    idx2 = 0 as uint32_t;
    while idx1 < (*ht1).nNumUsed {
        if crate::zend_type_core::flags_any_set((*ht1).u.flags, HASH_FLAG_PACKED as uint32_t) {
            pData1 = (*ht1).c2rust_unnamed.arPacked.offset(idx1 as isize) as *mut zval;
            h1 = idx1 as zend_ulong;
            key1 = ::core::ptr::null_mut::<zend_string>();
        } else {
            let mut p: *mut Bucket = (*ht1).c2rust_unnamed.arData.offset(idx1 as isize);
            pData1 = &raw mut (*p).val as *mut zval;
            h1 = (*p).h;
            key1 = (*p).key as *mut zend_string;
        }
        if !(zval_get_type(pData1) as ::core::ffi::c_int == IS_UNDEF) {
            if ordered {
                if crate::zend_type_core::flags_any_set((*ht2).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    loop {
                        pData2 = (*ht2).c2rust_unnamed.arPacked.offset(idx2 as isize) as *mut zval;
                        h2 = idx2 as zend_ulong;
                        key2 = ::core::ptr::null_mut::<zend_string>();
                        if zval_get_type(pData2) as ::core::ffi::c_int != IS_UNDEF {
                            break;
                        }
                        idx2 = idx2.wrapping_add(1);
                    }
                } else {
                    loop {
                        let mut p_0: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
                        p_0 = (*ht2).c2rust_unnamed.arData.offset(idx2 as isize);
                        pData2 = &raw mut (*p_0).val as *mut zval;
                        h2 = (*p_0).h;
                        key2 = (*p_0).key as *mut zend_string;
                        if zval_get_type(pData2) as ::core::ffi::c_int != IS_UNDEF {
                            break;
                        }
                        idx2 = idx2.wrapping_add(1);
                    }
                }
                if crate::zend_type_core::ptr_is_absent(key1.is_null()) && crate::zend_type_core::ptr_is_absent(key2.is_null()) {
                    if h1 != h2 {
                        return if h1 > h2 {
                            1 as ::core::ffi::c_int
                        } else {
                            -(1 as ::core::ffi::c_int)
                        };
                    }
                } else if crate::zend_type_core::ptr_is_present(key1.is_null()) && crate::zend_type_core::ptr_is_present(key2.is_null()) {
                    if (*key1).len != (*key2).len {
                        return if (*key1).len > (*key2).len {
                            1 as ::core::ffi::c_int
                        } else {
                            -(1 as ::core::ffi::c_int)
                        };
                    }
                    result = memcmp(
                        &raw mut (*key1).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        &raw mut (*key2).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*key1).len,
                    );
                    if result != 0 as ::core::ffi::c_int {
                        return result;
                    }
                } else {
                    return if crate::zend_type_core::ptr_is_present(key1.is_null()) {
                        1 as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                }
                idx2 = idx2.wrapping_add(1);
            } else if crate::zend_type_core::ptr_is_absent(key1.is_null()) {
                pData2 = zend_hash_index_find(ht2, h1) as *mut zval;
                if crate::zend_type_core::ptr_is_absent(pData2.is_null()) {
                    return 1 as ::core::ffi::c_int;
                }
            } else {
                pData2 = zend_hash_find(ht2, key1) as *mut zval;
                if crate::zend_type_core::ptr_is_absent(pData2.is_null()) {
                    return 1 as ::core::ffi::c_int;
                }
            }
            if zval_get_type(pData1) as ::core::ffi::c_int == IS_INDIRECT {
                pData1 = (*pData1).value.zv as *mut zval;
            }
            if zval_get_type(pData2) as ::core::ffi::c_int == IS_INDIRECT {
                pData2 = (*pData2).value.zv as *mut zval;
            }
            if zval_get_type(pData1) as ::core::ffi::c_int == IS_UNDEF {
                if zval_get_type(pData2) as ::core::ffi::c_int != IS_UNDEF {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if zval_get_type(pData2) as ::core::ffi::c_int == IS_UNDEF {
                return 1 as ::core::ffi::c_int;
            } else {
                result = compar.expect("non-null function pointer")(
                    pData1 as *const ::core::ffi::c_void,
                    pData2 as *const ::core::ffi::c_void,
                );
                if result != 0 as ::core::ffi::c_int {
                    return result;
                }
            }
        }
        idx1 = idx1.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_compare(
    mut ht1: *mut HashTable,
    mut ht2: *mut HashTable,
    mut compar: compare_func_t,
    mut ordered: bool,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    if ht1 == ht2 {
        return 0 as ::core::ffi::c_int;
    }
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Maximum call stack size reached during comparison\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ZEND_UNCOMPARABLE;
    }
    if (zval_gc_flags((*ht1).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Nesting level too deep - recursive dependency?\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ZEND_UNCOMPARABLE;
    }
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*ht1).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
        (*ht1).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    }
    result = zend_hash_compare_impl(ht1, ht2, compar, ordered);
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*ht1).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
        (*ht1).gc.u.type_info &=
            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_minmax(
    mut ht: *const HashTable,
    mut compar: compare_func_t,
    mut flag: uint32_t,
) -> *mut zval {
    let mut idx: uint32_t = 0;
    let mut res: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::value_is_zero((*ht).nNumOfElements) {
        return ::core::ptr::null_mut::<zval>();
    }
    if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        idx = 0 as uint32_t;
        loop {
            if idx == (*ht).nNumUsed {
                return ::core::ptr::null_mut::<zval>();
            }
            if zval_get_type((*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval)
                as ::core::ffi::c_int
                != IS_UNDEF
            {
                break;
            }
            idx = idx.wrapping_add(1);
        }
        res = (*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
        while idx < (*ht).nNumUsed {
            zv = (*ht).c2rust_unnamed.arPacked.offset(idx as isize) as *mut zval;
            if !((crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if crate::zend_type_core::value_is_nonzero(flag) {
                    if compar.expect("non-null function pointer")(
                        res as *const ::core::ffi::c_void,
                        zv as *const ::core::ffi::c_void,
                    ) < 0 as ::core::ffi::c_int
                    {
                        res = zv;
                    }
                } else if compar.expect("non-null function pointer")(
                    res as *const ::core::ffi::c_void,
                    zv as *const ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    res = zv;
                }
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        idx = 0 as uint32_t;
        loop {
            if idx == (*ht).nNumUsed {
                return ::core::ptr::null_mut::<zval>();
            }
            if zval_get_type(&raw mut (*(*ht).c2rust_unnamed.arData.offset(idx as isize)).val)
                as ::core::ffi::c_int
                != IS_UNDEF
            {
                break;
            }
            idx = idx.wrapping_add(1);
        }
        res = &raw mut (*(*ht).c2rust_unnamed.arData.offset(idx as isize)).val as *mut zval;
        while idx < (*ht).nNumUsed {
            p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !((crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if crate::zend_type_core::value_is_nonzero(flag) {
                    if compar.expect("non-null function pointer")(
                        res as *const ::core::ffi::c_void,
                        &raw mut (*p).val as *const ::core::ffi::c_void,
                    ) < 0 as ::core::ffi::c_int
                    {
                        res = &raw mut (*p).val as *mut zval;
                    }
                } else if compar.expect("non-null function pointer")(
                    res as *const ::core::ffi::c_void,
                    &raw mut (*p).val as *const ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    res = &raw mut (*p).val as *mut zval;
                }
            }
            idx = idx.wrapping_add(1);
        }
    }
    return res as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn _zend_handle_numeric_str_ex(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    let mut end: *const ::core::ffi::c_char = key.offset(length as isize);
    if *tmp as ::core::ffi::c_int == '-' as i32 {
        tmp = tmp.offset(1);
    }
    if *tmp as ::core::ffi::c_int == '0' as i32 && length > 1 as size_t
        || end.offset_from(tmp) as ::core::ffi::c_long
            > (MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int) as ::core::ffi::c_long
        || SIZEOF_ZEND_LONG == 4 as ::core::ffi::c_int
            && end.offset_from(tmp) as ::core::ffi::c_long
                == (MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int) as ::core::ffi::c_long
            && *tmp as ::core::ffi::c_int > '2' as i32
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    *idx = (*tmp as ::core::ffi::c_int - '0' as i32) as zend_ulong;
    loop {
        tmp = tmp.offset(1);
        if tmp == end {
            if *key as ::core::ffi::c_int == '-' as i32 {
                if (*idx).wrapping_sub(1 as zend_ulong) > ZEND_LONG_MAX as zend_ulong {
                    return 0 as ::core::ffi::c_int != 0;
                }
                *idx = (0 as zend_ulong).wrapping_sub(*idx);
            } else if *idx > ZEND_LONG_MAX as zend_ulong {
                return 0 as ::core::ffi::c_int != 0;
            }
            return 1 as ::core::ffi::c_int != 0;
        }
        if *tmp as ::core::ffi::c_int <= '9' as i32 && *tmp as ::core::ffi::c_int >= '0' as i32 {
            *idx = (*idx)
                .wrapping_mul(10 as zend_ulong)
                .wrapping_add((*tmp as ::core::ffi::c_int - '0' as i32) as zend_ulong);
        } else {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_symtable_to_proptable(mut ht: *mut HashTable) -> *mut HashTable {
    let mut current_block: u64;
    let mut num_key: zend_ulong = 0;
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if !(((*ht).u.flags & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
        != 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0)
    {
        let mut __ht: *const HashTable = ht;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        loop {
            if !(_p != _end as *mut Bucket) {
                current_block = 8236137900636309791;
                break;
            }
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                str_key = (*_p).key as *mut zend_string;
                if crate::zend_type_core::ptr_is_absent(str_key.is_null()) {
                    current_block = 3113573731587908126;
                    break;
                }
            }
            _p = _p.offset(1);
        }
        match current_block {
            3113573731587908126 => {}
            _ => {
                if crate::zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
                    zend_gc_addref(&raw mut (*ht).gc);
                }
                return ht;
            }
        }
    }
    let mut new_ht: *mut HashTable = if 0 != 0 {
        if zend_hash_num_elements(ht) <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(zend_hash_num_elements(ht))
        }
    } else {
        _zend_new_array(zend_hash_num_elements(ht))
    };
    let mut __ht_0: *const HashTable = ht;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z_0: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p_0: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p_0).h;
            __key = (*_p_0).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            num_key = __h;
            str_key = __key;
            zv = _z_0;
            if crate::zend_type_core::ptr_is_absent(str_key.is_null()) {
                str_key = zend_long_to_str(num_key as zend_long);
                zend_string_delref(str_key as *mut zend_string);
            }
            let mut current_block_34: u64;
            if crate::zend_type_core::flags_any_set((*zv).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                if zval_get_type(zv) as ::core::ffi::c_int == IS_REFERENCE
                    && zval_refcount_p(zv) == 1 as uint32_t
                {
                    zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
                    if !(crate::zend_type_core::flags_any_set((*zv).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t)) {
                        current_block_34 = 12497913735442871383;
                    } else {
                        current_block_34 = 12381812505308290051;
                    }
                } else {
                    current_block_34 = 12381812505308290051;
                }
                match current_block_34 {
                    12497913735442871383 => {}
                    _ => {
                        zval_addref_p(zv as *mut zval);
                    }
                }
            }
            zend_hash_update(new_ht, str_key, zv);
        }
        _count = _count.wrapping_sub(1);
    }
    return new_ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_proptable_to_symtable(
    mut ht: *mut HashTable,
    mut always_duplicate: bool,
) -> *mut HashTable {
    let mut current_block: u64;
    let mut num_key: zend_ulong = 0;
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if !(crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t)) {
        let mut __ht: *const HashTable = ht;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        loop {
            if !(_p != _end as *mut Bucket) {
                current_block = 8236137900636309791;
                break;
            }
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                str_key = (*_p).key as *mut zend_string;
                if crate::zend_type_core::ptr_is_present(str_key.is_null())
                    && _zend_handle_numeric_str(
                        &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                        (*str_key).len,
                        &raw mut num_key,
                    ) as ::core::ffi::c_int
                        != 0
                {
                    current_block = 1005049543804133463;
                    break;
                }
            }
            _p = _p.offset(1);
        }
        match current_block {
            8236137900636309791 => {}
            _ => {
                let mut new_ht: *mut HashTable = if 0 != 0 {
                    if zend_hash_num_elements(ht) <= HT_MIN_SIZE as uint32_t {
                        _zend_new_array_0()
                    } else {
                        _zend_new_array(zend_hash_num_elements(ht))
                    }
                } else {
                    _zend_new_array(zend_hash_num_elements(ht))
                };
                let mut __ht_0: *const HashTable = ht;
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
                    if 1 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_0 = (*_z_0).value.zv as *mut zval;
                    }
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        num_key = (*_p_0).h;
                        str_key = (*_p_0).key as *mut zend_string;
                        zv = _z_0;
                        let mut current_block_22: u64;
                        if crate::zend_type_core::flags_any_set((*zv).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                            if zval_get_type(zv) as ::core::ffi::c_int == IS_REFERENCE
                                && zval_refcount_p(zv) == 1 as uint32_t
                            {
                                zv = &raw mut (*(*zv).value.ref_0).val as *mut zval;
                                if !(crate::zend_type_core::flags_any_set((*zv).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t))
                                {
                                    current_block_22 = 8845338526596852646;
                                } else {
                                    current_block_22 = 7245201122033322888;
                                }
                            } else {
                                current_block_22 = 7245201122033322888;
                            }
                            match current_block_22 {
                                8845338526596852646 => {}
                                _ => {
                                    zval_addref_p(zv as *mut zval);
                                }
                            }
                        }
                        if crate::zend_type_core::ptr_is_absent(str_key.is_null())
                            || _zend_handle_numeric_str(
                                &raw mut (*str_key).val as *mut ::core::ffi::c_char,
                                (*str_key).len,
                                &raw mut num_key,
                            ) as ::core::ffi::c_int
                                != 0
                        {
                            zend_hash_index_update(new_ht, num_key, zv);
                        } else {
                            zend_hash_update(new_ht, str_key, zv);
                        }
                    }
                    _p_0 = _p_0.offset(1);
                }
                return new_ht;
            }
        }
    }
    if always_duplicate {
        return zend_array_dup(ht);
    }
    if (zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_gc_addref(&raw mut (*ht).gc);
    }
    return ht;
}
#[inline(always)]
pub unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !(crate::zend_type_core::flags_any_set((*zv).u1.v.type_flags as ::core::ffi::c_int, IS_TYPE_COLLECTABLE))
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
pub const ZEND_UNCOMPARABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_call_stack_overflowed(mut stack_limit: *mut ::core::ffi::c_void) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub unsafe extern "C" fn run_static_initializers() {
    zend_empty_array = _zend_array {
        gc: _zend_refcounted_h {
            refcount: 2 as uint32_t,
            u: C2RustUnnamed_5 {
                type_info: (IS_ARRAY | GC_IMMUTABLE << GC_FLAGS_SHIFT) as uint32_t,
            },
        },
        u: C2RustUnnamed_6 {
            flags: HASH_FLAG_UNINITIALIZED as uint32_t,
        },
        nTableMask: HT_MIN_MASK,
        c2rust_unnamed: C2RustUnnamed_4 {
            arData: (&raw const uninitialized_bucket as *const uint32_t)
                .offset(2 as ::core::ffi::c_int as isize) as *const uint32_t
                as *mut Bucket,
        },
        nNumUsed: 0 as uint32_t,
        nNumOfElements: 0 as uint32_t,
        nTableSize: HT_MIN_SIZE as uint32_t,
        nInternalPointer: 0 as uint32_t,
        nNextFreeElement: ZEND_LONG_MIN as zend_long,
        pDestructor: Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// ---------------------------------------------------------------------------
// Fixup (hand-written stub): zend_call_stack_position() lives in
// Zend/zend_call_stack.c and uses __builtin_frame_address, which c2rust
// cannot translate. It is only used for stack-overflow checks in the
// executor; returning the address of a stack slot is a faithful stand-in.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
