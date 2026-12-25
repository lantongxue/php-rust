#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi32, _mm_cvtsi128_si32, _mm_loadu_si128, _mm_madd_epi16, _mm_sad_epu8,
    _mm_set_epi16, _mm_setzero_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi32, _mm_cvtsi128_si32, _mm_loadu_si128, _mm_madd_epi16, _mm_sad_epu8,
    _mm_set_epi16, _mm_setzero_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
};
#[cfg(target_arch = "x86_64")]
pub type __m128i_u = __m128i;
extern "C" {







    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_set_compiled_filename(new_compiled_filename: *mut zend_string) -> *mut zend_string;
    fn zend_bind_class_in_slot(
        class_table_slot: *mut zval,
        lcname: *mut zval,
        lc_parent_name: *mut zend_string,
    ) -> *mut zend_class_entry;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_function_dtor(zv: *mut zval);
    fn destroy_zend_class(zv: *mut zval);
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn zend_class_redeclaration_error(type_0: ::core::ffi::c_int, old_ce: *mut zend_class_entry);
    fn zend_map_ptr_extend(last: size_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_try_early_bind(
        ce: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        lcname: *mut zend_string,
        delayed_early_binding: *mut zval,
    ) -> *mut zend_class_entry;
    static mut zend_observer_function_declared_observed: bool;
    static mut zend_observer_class_linked_observed: bool;
    fn _zend_observer_function_declared_notify(
        op_array: *mut zend_op_array,
        name: *mut zend_string,
    );
    fn _zend_observer_class_linked_notify(ce: *mut zend_class_entry, name: *mut zend_string);
    static mut accel_shared_globals: *mut zend_accel_shared_globals;
    static mut accel_globals: zend_accel_globals;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash_entry {
    pub hash_value: zend_ulong,
    pub key: *mut zend_string,
    pub next: *mut zend_accel_hash_entry,
    /* Tagged pointer: bit 0 (ZEND_ACCEL_HASH_INDIRECT) selects an
     * indirect entry; otherwise a script. Published/consumed with
     * atomic release/acquire (zend_accelerator_hash.h, gh24319). */
    pub data: uintptr_t,
}
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash {
    /* Bucket heads are untagged entry addresses. */
    pub hash_table: *mut uintptr_t,
    pub hash_entries: *mut zend_accel_hash_entry,
    pub num_entries: uint32_t,
    pub max_num_entries: uint32_t,
    pub num_direct_entries: uint32_t,
}
pub type zend_accel_hash = _zend_accel_hash;
pub type accel_time_t = time_t;
pub type _zend_accel_restart_reason = ::core::ffi::c_uint;
pub const ACCEL_RESTART_USER: _zend_accel_restart_reason = 2;
pub const ACCEL_RESTART_HASH: _zend_accel_restart_reason = 1;
pub const ACCEL_RESTART_OOM: _zend_accel_restart_reason = 0;
pub type zend_accel_restart_reason = _zend_accel_restart_reason;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_early_binding {
    pub lcname: *mut zend_string,
    pub rtd_key: *mut zend_string,
    pub lc_parent_name: *mut zend_string,
    pub cache_slot: uint32_t,
}
pub type zend_early_binding = _zend_early_binding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_persistent_script {
    pub script: zend_script,
    pub compiler_halt_offset: zend_long,
    pub ping_auto_globals_mask: ::core::ffi::c_int,
    pub timestamp: accel_time_t,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: uint32_t,
    pub num_early_bindings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub early_bindings: *mut zend_early_binding,
    pub mem: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub dynamic_members: zend_persistent_script_dynamic_members,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_persistent_script_dynamic_members {
    pub last_used: time_t,
    pub hits: zend_ulong,
    pub memory_consumption: ::core::ffi::c_uint,
    pub revalidate: time_t,
}
pub type zend_persistent_script = _zend_persistent_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_directives {
    pub memory_consumption: zend_long,
    pub max_accelerated_files: zend_long,
    pub max_wasted_percentage: ::core::ffi::c_double,
    pub user_blacklist_filename: *mut ::core::ffi::c_char,
    pub force_restart_timeout: zend_long,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: zend_ulong,
    pub file_update_protection: zend_ulong,
    pub error_log: *mut ::core::ffi::c_char,
    pub memory_model: *mut ::core::ffi::c_char,
    pub log_verbosity_level: zend_long,
    pub optimization_level: zend_long,
    pub opt_debug_level: zend_long,
    pub max_file_size: zend_long,
    pub interned_strings_buffer: zend_long,
    pub restrict_api: *mut ::core::ffi::c_char,
    pub lockfile_path: *mut ::core::ffi::c_char,
    pub file_cache: *mut ::core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut ::core::ffi::c_char,
    pub preload_user: *mut ::core::ffi::c_char,
}
pub type zend_accel_directives = _zend_accel_directives;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_globals {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: zend_accel_directives,
    pub cwd: *mut zend_string,
    pub include_path: *mut zend_string,
    pub include_path_key: [::core::ffi::c_char; 32],
    pub cwd_key: [::core::ffi::c_char; 32],
    pub include_path_key_len: ::core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: ::core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: ::core::ffi::c_int,
    pub request_time: time_t,
    pub last_restart_time: time_t,
    pub xlat_table: HashTable,
    pub root_hash: zend_ulong,
    pub preloaded_internal_run_time_cache: *mut ::core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: size_t,
    pub preloading: bool,
    pub mem: *mut ::core::ffi::c_void,
    pub current_persistent_script: *mut zend_persistent_script,
    pub cache_opline: *const zend_op,
    pub cache_persistent_script: *mut zend_persistent_script,
    pub key: *mut zend_string,
    pub pending_ce_cache: *mut HashTable,
}
pub type zend_accel_globals = _zend_accel_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string_table {
    pub nTableMask: uint32_t,
    pub nNumOfElements: uint32_t,
    pub start: *mut zend_string,
    pub top: *mut zend_string,
    pub end: *mut zend_string,
    pub saved_top: *mut zend_string,
}
pub type zend_string_table = _zend_string_table;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_shared_globals {
    pub hits: zend_ulong,
    pub misses: zend_ulong,
    pub blacklist_misses: zend_ulong,
    pub oom_restarts: zend_ulong,
    pub hash_restarts: zend_ulong,
    pub manual_restarts: zend_ulong,
    pub hash: zend_accel_hash,
    pub map_ptr_last: size_t,
    pub map_ptr_static_last: size_t,
    pub start_time: time_t,
    pub last_restart_time: time_t,
    pub force_restart_time: time_t,
    pub accelerator_enabled: bool,
    pub restart_pending: bool,
    pub restart_reason: zend_accel_restart_reason,
    pub cache_status_before_restart: bool,
    pub restart_in_progress: bool,
    pub jit_counters_stopped: bool,
    pub preload_script: *mut zend_persistent_script,
    pub saved_scripts: *mut *mut zend_persistent_script,
    pub uninitialized_bucket: [uint32_t; 2],
    pub jit_dirty_func_infos: *mut ::core::ffi::c_void,
    pub jit_traces: *mut ::core::ffi::c_void,
    pub jit_exit_groups: *mut *const ::core::ffi::c_void,
    pub interned_strings: zend_string_table,
}
pub type zend_accel_shared_globals = _zend_accel_shared_globals;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_EARLY_BINDING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CLASS_DELAYED: ::core::ffi::c_int = 145 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ex(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
    mut known_hash: bool,
) -> *mut zval {
    if known_hash {
        return zend_hash_find_known_hash(ht, key);
    } else {
        return zend_hash_find(ht, key);
    };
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
unsafe extern "C" fn zend_hash_find_ex_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
    mut known_hash: bool,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find_ex(ht, key, known_hash);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.ptr = ptr;
    (*p).val.u1.type_info = IS_PTR as uint32_t;
    if !key_guaranteed_interned
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut zval {
    return _zend_hash_append_ptr_ex(ht, key, ptr, 0 as ::core::ffi::c_int != 0);
}
pub const ADLER32_INIT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn create_persistent_script() -> *mut zend_persistent_script {
    let mut persistent_script: *mut zend_persistent_script = (if 0 != 0 {
        if ::core::mem::size_of::<zend_persistent_script>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_persistent_script>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_persistent_script>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_persistent_script>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_persistent_script>() as size_t)
    }) as *mut zend_persistent_script;
    memset(
        persistent_script as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_persistent_script>() as size_t,
    );
    _zend_hash_init(
        &raw mut (*persistent_script).script.function_table,
        0 as uint32_t,
        Some(zend_function_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut (*persistent_script).script.class_table,
        0 as uint32_t,
        Some(destroy_zend_class as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return persistent_script;
}
#[no_mangle]
pub unsafe extern "C" fn free_persistent_script(
    mut persistent_script: *mut zend_persistent_script,
    mut destroy_elements: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_zero(destroy_elements) {
        (*persistent_script).script.function_table.nNumUsed = 0 as uint32_t;
        (*persistent_script).script.class_table.nNumUsed = 0 as uint32_t;
    } else {
        destroy_op_array(&raw mut (*persistent_script).script.main_op_array);
    }
    zend_hash_destroy(&raw mut (*persistent_script).script.function_table);
    zend_hash_destroy(&raw mut (*persistent_script).script.class_table);
    if php_zend_type_core::ptr_is_present((*persistent_script).script.filename.is_null()) {
        zend_string_release_ex(
            (*persistent_script).script.filename as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    zend_accel_free_delayed_early_binding_list(persistent_script);
    _efree(persistent_script as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_move_user_functions(
    mut src: *mut HashTable,
    mut count: uint32_t,
    mut script: *mut zend_script,
) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut dst: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut orig_dtor: dtor_func_t = None;
    let mut function: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::value_is_zero(count) {
        return;
    }
    dst = &raw mut (*script).function_table;
    filename = (*script).main_op_array.filename;
    orig_dtor = (*src).pDestructor;
    (*src).pDestructor = None;
    zend_hash_extend(dst, count, 0 as ::core::ffi::c_int != 0);
    end = (*src)
        .c2rust_unnamed
        .arData
        .offset((*src).nNumUsed as isize);
    p = end.offset(-(count as isize));
    while p != end {
        if !((php_zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            function = (*p).val.value.ptr as *mut zend_function;
            if ((*function).type_0 as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
                && ((*function).op_array.filename == filename) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                _zend_hash_append_ptr(
                    dst,
                    (*p).key as *mut zend_string,
                    function as *mut ::core::ffi::c_void,
                );
                zend_hash_del_bucket(src, p);
            }
        }
        p = p.offset(1);
    }
    (*src).pDestructor = orig_dtor;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_move_user_classes(
    mut src: *mut HashTable,
    mut count: uint32_t,
    mut script: *mut zend_script,
) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut dst: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut orig_dtor: dtor_func_t = None;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if php_zend_type_core::value_is_zero(count) {
        return;
    }
    dst = &raw mut (*script).class_table;
    filename = (*script).main_op_array.filename;
    orig_dtor = (*src).pDestructor;
    (*src).pDestructor = None;
    zend_hash_extend(dst, count, 0 as ::core::ffi::c_int != 0);
    end = (*src)
        .c2rust_unnamed
        .arData
        .offset((*src).nNumUsed as isize);
    p = end.offset(-(count as isize));
    while p != end {
        if !((php_zend_type_core::value_is_zero(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*p).val.value.ptr as *mut zend_class_entry;
            if ((*ce).type_0 as ::core::ffi::c_int == 2 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
                && ((*ce).info.user.filename == filename) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                _zend_hash_append_ptr(
                    dst,
                    (*p).key as *mut zend_string,
                    ce as *mut ::core::ffi::c_void,
                );
                zend_hash_del_bucket(src, p);
            }
        }
        p = p.offset(1);
    }
    (*src).pDestructor = orig_dtor;
}
#[inline(always)]
unsafe extern "C" fn _zend_accel_function_hash_copy(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
    mut call_observers: bool,
) {
    let mut current_block: u64;
    let mut function1: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut function2: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut t: *mut zval = ::core::ptr::null_mut::<zval>();
    zend_hash_extend(
        target,
        (*target).nNumUsed.wrapping_add((*source).nNumUsed),
        0 as ::core::ffi::c_int != 0,
    );
    p = (*source).c2rust_unnamed.arData;
    end = p.offset((*source).nNumUsed as isize);
    loop {
        if !(p != end) {
            current_block = 13536709405535804910;
            break;
        }
        t = zend_hash_find_known_hash(target, (*p).key) as *mut zval;
        if php_zend_type_core::ptr_is_present(t.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block = 15536258503615437297;
            break;
        }
        _zend_hash_append_ptr_ex(
            target,
            (*p).key as *mut zend_string,
            (*p).val.value.ptr,
            1 as ::core::ffi::c_int != 0,
        );
        if call_observers as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && *(&raw mut (*(*p).key).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
        {
            _zend_observer_function_declared_notify(
                (*p).val.value.ptr as *mut zend_op_array,
                (*p).key as *mut zend_string,
            );
        }
        p = p.offset(1);
    }
    match current_block {
        15536258503615437297 => {
            function1 = (*p).val.value.ptr as *mut zend_function;
            function2 = (*t).value.ptr as *mut zend_function;
            compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
            zend_set_compiled_filename((*function1).op_array.filename);
            compiler_globals.zend_lineno = (*function1).op_array.line_start as ::core::ffi::c_int;
            if (*function2).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
                && php_zend_type_core::value_is_positive((*function2).op_array.last)
            {
                zend_error_noreturn(
                    E_ERROR,
                    b"Cannot redeclare function %s() (previously declared in %s:%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*function1).common.function_name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*function2).op_array.filename).val as *mut ::core::ffi::c_char,
                    (*function2).op_array.line_start as ::core::ffi::c_int,
                );
            } else {
                zend_error_noreturn(
                    E_ERROR,
                    b"Cannot redeclare function %s()\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*function1).common.function_name).val as *mut ::core::ffi::c_char,
                );
            }
        }
        _ => {
            (*target).nInternalPointer = 0 as uint32_t;
            return;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_accel_function_hash_copy(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
) {
    _zend_accel_function_hash_copy(target, source, 0 as ::core::ffi::c_int != 0);
}
#[inline(never)]
unsafe extern "C" fn zend_accel_function_hash_copy_notify(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
) {
    _zend_accel_function_hash_copy(target, source, 1 as ::core::ffi::c_int != 0);
}
#[inline(always)]
unsafe extern "C" fn _zend_accel_class_hash_copy(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
    mut call_observers: bool,
) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut t: *mut zval = ::core::ptr::null_mut::<zval>();
    zend_hash_extend(
        target,
        (*target).nNumUsed.wrapping_add((*source).nNumUsed),
        0 as ::core::ffi::c_int != 0,
    );
    p = (*source).c2rust_unnamed.arData;
    end = p.offset((*source).nNumUsed as isize);
    while p != end {
        t = zend_hash_find_known_hash(target, (*p).key) as *mut zval;
        if php_zend_type_core::ptr_is_present(t.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if !(((*(*p).key).len > 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && (*(&raw mut (*(*p).key).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
            {
                if !accel_globals.accel_directives.ignore_dups as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    let mut ce1: *mut zend_class_entry =
                        (*p).val.value.ptr as *mut zend_class_entry;
                    if php_zend_type_core::flags_are_clear((*ce1).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t) {
                        compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
                        zend_set_compiled_filename((*ce1).info.user.filename);
                        compiler_globals.zend_lineno =
                            (*ce1).info.user.line_start as ::core::ffi::c_int;
                        zend_class_redeclaration_error(
                            E_ERROR,
                            (*t).value.ptr as *mut zend_class_entry,
                        );
                        return;
                    }
                }
            }
        } else {
            let mut ce: *mut zend_class_entry = (*p).val.value.ptr as *mut zend_class_entry;
            _zend_hash_append_ptr_ex(
                target,
                (*p).key as *mut zend_string,
                (*p).val.value.ptr,
                1 as ::core::ffi::c_int != 0,
            );
            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
                && *(&raw mut (*(*p).key).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    != 0
            {
                if zstr_has_ce_cache((*ce).name) {
                    if 0 as ::core::ffi::c_int == 0
                        || ((zend_gc_refcount(&raw mut (*(*ce).name).gc).wrapping_sub(1 as uint32_t)
                            as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize
                            ) < compiler_globals.map_ptr_last)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        let ref mut fresh2 = *((compiler_globals.map_ptr_base
                            as *mut ::core::ffi::c_char)
                            .offset(zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize)
                            as *mut *mut ::core::ffi::c_void
                            as *mut *mut zend_class_entry);
                        *fresh2 = ce;
                    }
                }
                if call_observers as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _zend_observer_class_linked_notify(ce, (*p).key as *mut zend_string);
                }
            }
        }
        p = p.offset(1);
    }
    (*target).nInternalPointer = 0 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_accel_class_hash_copy(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
) {
    _zend_accel_class_hash_copy(target, source, 0 as ::core::ffi::c_int != 0);
}
#[inline(never)]
unsafe extern "C" fn zend_accel_class_hash_copy_notify(
    mut target: *mut HashTable,
    mut source: *mut HashTable,
) {
    _zend_accel_class_hash_copy(target, source, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_build_delayed_early_binding_list(
    mut persistent_script: *mut zend_persistent_script,
) {
    let mut op_array: *mut zend_op_array = &raw mut (*persistent_script).script.main_op_array;
    if php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_EARLY_BINDING as uint32_t) {
        return;
    }
    let mut end: *mut zend_op = (*op_array).opcodes.offset((*op_array).last as isize);
    let mut opline: *mut zend_op = (*op_array).opcodes;
    while opline < end {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_DECLARE_CLASS_DELAYED {
            (*persistent_script).num_early_bindings =
                (*persistent_script).num_early_bindings.wrapping_add(1);
        }
        opline = opline.offset(1);
    }
    (*persistent_script).early_bindings = (if 0 != 0 {
        if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<zend_early_binding>() as usize)
            .wrapping_mul((*persistent_script).num_early_bindings as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<zend_early_binding>() as size_t)
                    .wrapping_mul((*persistent_script).num_early_bindings as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<zend_early_binding>() as size_t)
                    .wrapping_mul((*persistent_script).num_early_bindings as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<zend_early_binding>() as size_t)
                .wrapping_mul((*persistent_script).num_early_bindings as size_t),
        )
    }) as *mut zend_early_binding;
    let mut early_binding: *mut zend_early_binding = (*persistent_script).early_bindings;
    let mut opline_0: *mut zend_op = (*op_array).opcodes;
    while opline_0 < end {
        if (*opline_0).opcode as ::core::ffi::c_int == ZEND_DECLARE_CLASS_DELAYED {
            let mut lcname: *mut zval = (opline_0 as *mut ::core::ffi::c_char)
                .offset((*opline_0).op1.constant as int32_t as isize)
                as *mut zval;
            (*early_binding).lcname =
                zend_string_copy((*lcname).value.str_0 as *mut zend_string) as *mut zend_string;
            (*early_binding).rtd_key = zend_string_copy(
                (*lcname.offset(1 as ::core::ffi::c_int as isize))
                    .value
                    .str_0 as *mut zend_string,
            ) as *mut zend_string;
            (*early_binding).lc_parent_name = zend_string_copy(
                (*((opline_0 as *mut ::core::ffi::c_char)
                    .offset((*opline_0).op2.constant as int32_t as isize)
                    as *mut zval))
                    .value
                    .str_0 as *mut zend_string,
            ) as *mut zend_string;
            (*early_binding).cache_slot = -(1 as ::core::ffi::c_int) as uint32_t;
            early_binding = early_binding.offset(1);
        }
        opline_0 = opline_0.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_finalize_delayed_early_binding_list(
    mut persistent_script: *mut zend_persistent_script,
) {
    if php_zend_type_core::value_is_zero((*persistent_script).num_early_bindings) {
        return;
    }
    let mut early_binding: *mut zend_early_binding = (*persistent_script).early_bindings;
    let mut early_binding_end: *mut zend_early_binding =
        early_binding.offset((*persistent_script).num_early_bindings as isize);
    let mut op_array: *mut zend_op_array = &raw mut (*persistent_script).script.main_op_array;
    let mut opline_end: *mut zend_op = (*op_array).opcodes.offset((*op_array).last as isize);
    let mut opline: *mut zend_op = (*op_array).opcodes;
    while opline < opline_end {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_DECLARE_CLASS_DELAYED {
            let mut rtd_key: *mut zend_string = (*((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval)
                .offset(1 as ::core::ffi::c_int as isize))
            .value
            .str_0 as *mut zend_string;
            while !zend_string_equals((*early_binding).rtd_key, rtd_key) {
                early_binding = early_binding.offset(1);
                if early_binding >= early_binding_end {
                    return;
                }
            }
            (*early_binding).cache_slot = (*opline).extended_value;
            early_binding = early_binding.offset(1);
            if early_binding >= early_binding_end {
                return;
            }
        }
        opline = opline.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_free_delayed_early_binding_list(
    mut persistent_script: *mut zend_persistent_script,
) {
    if php_zend_type_core::value_is_nonzero((*persistent_script).num_early_bindings) {
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*persistent_script).num_early_bindings {
            let mut early_binding: *mut zend_early_binding =
                (*persistent_script).early_bindings.offset(i as isize) as *mut zend_early_binding;
            zend_string_release((*early_binding).lcname as *mut zend_string);
            zend_string_release((*early_binding).rtd_key as *mut zend_string);
            zend_string_release((*early_binding).lc_parent_name as *mut zend_string);
            i = i.wrapping_add(1);
        }
        _efree((*persistent_script).early_bindings as *mut ::core::ffi::c_void);
        (*persistent_script).early_bindings = ::core::ptr::null_mut::<zend_early_binding>();
        (*persistent_script).num_early_bindings = 0 as uint32_t;
    }
}
unsafe extern "C" fn zend_accel_do_delayed_early_binding(
    mut persistent_script: *mut zend_persistent_script,
    mut op_array: *mut zend_op_array,
) {
    let mut run_time_cache: *mut ::core::ffi::c_void = if 0 != 0 {
        if (*op_array).cache_size <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if (*op_array).cache_size <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if (*op_array).cache_size <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if (*op_array).cache_size <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if (*op_array).cache_size <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if (*op_array).cache_size <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if (*op_array).cache_size <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if (*op_array).cache_size <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if (*op_array).cache_size <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if (*op_array).cache_size <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if (*op_array).cache_size <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if (*op_array).cache_size <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if (*op_array).cache_size <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if (*op_array).cache_size <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if (*op_array).cache_size <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if (*op_array).cache_size <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if (*op_array).cache_size <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if (*op_array).cache_size <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if (*op_array).cache_size <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if (*op_array).cache_size <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if (*op_array).cache_size <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if (*op_array).cache_size <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if (*op_array).cache_size <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if (*op_array).cache_size <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if (*op_array).cache_size <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if (*op_array).cache_size <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if (*op_array).cache_size <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if (*op_array).cache_size <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if (*op_array).cache_size <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if (*op_array).cache_size <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if (*op_array).cache_size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*op_array).cache_size as size_t)
        } else {
            _emalloc_huge((*op_array).cache_size as size_t)
        }
    } else {
        _emalloc((*op_array).cache_size as size_t)
    };
    (*op_array).run_time_cache__ptr = run_time_cache as *mut *mut ::core::ffi::c_void;
    memset(
        run_time_cache,
        0 as ::core::ffi::c_int,
        (*op_array).cache_size as size_t,
    );
    let mut orig_compiled_filename: *mut zend_string = compiler_globals.compiled_filename;
    let mut orig_in_compilation: bool = compiler_globals.in_compilation;
    compiler_globals.compiled_filename = (*persistent_script).script.filename;
    compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*persistent_script).num_early_bindings {
        let mut early_binding: *mut zend_early_binding =
            (*persistent_script).early_bindings.offset(i as isize) as *mut zend_early_binding;
        let mut ce: *mut zend_class_entry = zend_hash_find_ex_ptr(
            executor_globals.class_table,
            (*early_binding).lcname as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            let mut zv: *mut zval =
                zend_hash_find_known_hash(executor_globals.class_table, (*early_binding).rtd_key)
                    as *mut zval;
            if php_zend_type_core::ptr_is_present(zv.is_null()) {
                let mut orig_ce: *mut zend_class_entry = (*zv).value.ce as *mut zend_class_entry;
                let mut parent_ce: *mut zend_class_entry =
                    (if php_zend_type_core::flags_are_clear((*orig_ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                        zend_hash_find_ex_ptr(
                            executor_globals.class_table,
                            (*early_binding).lc_parent_name as *mut zend_string,
                            1 as ::core::ffi::c_int != 0,
                        )
                    } else {
                        NULL_0
                    }) as *mut zend_class_entry;
                if php_zend_type_core::ptr_is_present(parent_ce.is_null()) || php_zend_type_core::flags_any_set((*orig_ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                    ce = zend_try_early_bind(orig_ce, parent_ce, (*early_binding).lcname, zv);
                } else if (*(*early_binding).lc_parent_name).len == 0 as size_t {
                    let mut lcname_zv: [zval; 2] = [_zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    }; 2];
                    let mut __z: *mut zval = (&raw mut lcname_zv as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut zval;
                    let mut __s: *mut zend_string = (*early_binding).lcname;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info =
                        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    let mut __z_0: *mut zval = (&raw mut lcname_zv as *mut zval)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut zval;
                    let mut __s_0: *mut zend_string = (*early_binding).rtd_key;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                    ce = zend_bind_class_in_slot(
                        zv,
                        &raw mut lcname_zv as *mut zval,
                        (*early_binding).lc_parent_name,
                    );
                }
            }
            if php_zend_type_core::ptr_is_present(ce.is_null())
                && (*early_binding).cache_slot != -(1 as ::core::ffi::c_int) as uint32_t
            {
                let ref mut fresh1 = *((run_time_cache as *mut ::core::ffi::c_char)
                    .offset((*early_binding).cache_slot as isize)
                    as *mut *mut ::core::ffi::c_void);
                *fresh1 = ce as *mut ::core::ffi::c_void;
            }
        }
        i = i.wrapping_add(1);
    }
    compiler_globals.compiled_filename = orig_compiled_filename;
    compiler_globals.in_compilation = orig_in_compilation;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_load_script(
    mut persistent_script: *mut zend_persistent_script,
    mut from_shared_memory: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    op_array = (if 0 != 0 {
        if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_op_array>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_op_array>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_op_array>() as size_t)
    }) as *mut zend_op_array;
    *op_array = (*persistent_script).script.main_op_array;
    if (php_zend_type_core::value_is_nonzero(from_shared_memory)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*accel_shared_globals).map_ptr_last > compiler_globals.map_ptr_last {
            zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
        }
        if php_zend_type_core::value_is_nonzero((*persistent_script).compiler_halt_offset)
            && php_zend_type_core::ptr_is_present((*persistent_script).script.filename.is_null())
        {
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            static mut haltoff: [::core::ffi::c_char; 25] = unsafe {
                ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                    *b"__COMPILER_HALT_OFFSET__\0",
                )
            };
            name = zend_mangle_property_name(
                &raw const haltoff as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut (*(*persistent_script).script.filename).val as *mut ::core::ffi::c_char,
                (*(*persistent_script).script.filename).len,
                0 as ::core::ffi::c_int != 0,
            );
            if !zend_hash_exists(executor_globals.zend_constants, name as *mut zend_string) {
                zend_register_long_constant(
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                    (*name).len,
                    (*persistent_script).compiler_halt_offset,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            zend_string_release_ex(name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
    }
    if zend_hash_num_elements(&raw mut (*persistent_script).script.function_table) > 0 as uint32_t {
        if !zend_observer_function_declared_observed as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_accel_function_hash_copy(
                compiler_globals.function_table,
                &raw mut (*persistent_script).script.function_table,
            );
        } else {
            zend_accel_function_hash_copy_notify(
                compiler_globals.function_table,
                &raw mut (*persistent_script).script.function_table,
            );
        }
    }
    if zend_hash_num_elements(&raw mut (*persistent_script).script.class_table) > 0 as uint32_t {
        if !zend_observer_class_linked_observed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_accel_class_hash_copy(
                compiler_globals.class_table,
                &raw mut (*persistent_script).script.class_table,
            );
        } else {
            zend_accel_class_hash_copy_notify(
                compiler_globals.class_table,
                &raw mut (*persistent_script).script.class_table,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero((*persistent_script).num_early_bindings) {
        zend_accel_do_delayed_early_binding(persistent_script, op_array);
    }
    if (php_zend_type_core::value_is_zero(from_shared_memory)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        free_persistent_script(persistent_script, 0 as ::core::ffi::c_int);
    }
    return op_array;
}
pub const ADLER32_BASE: ::core::ffi::c_int = 65521 as ::core::ffi::c_int;
pub const ADLER32_NMAX: ::core::ffi::c_int = 5552 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_adler32(
    mut checksum: ::core::ffi::c_uint,
    mut buf: *mut ::core::ffi::c_uchar,
    mut len: uint32_t,
) -> ::core::ffi::c_uint {
    let mut s1: ::core::ffi::c_uint = checksum & 0xffff as ::core::ffi::c_uint;
    let mut s2: ::core::ffi::c_uint =
        checksum >> 16 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_uint;
    let mut end: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    while len >= ADLER32_NMAX as uint32_t {
        len = len.wrapping_sub(ADLER32_NMAX as uint32_t);
        end = buf.offset(ADLER32_NMAX as isize);
        adler32_do16_loop(buf, end, &raw mut s1, &raw mut s2);
        buf = end;
        s1 = s1.wrapping_rem(ADLER32_BASE as ::core::ffi::c_uint);
        s2 = s2.wrapping_rem(ADLER32_BASE as ::core::ffi::c_uint);
    }
    if php_zend_type_core::value_is_nonzero(len) {
        if len >= 16 as uint32_t {
            end = buf.offset((len & 0xfff0 as uint32_t) as isize);
            len &= 0xf as uint32_t;
            adler32_do16_loop(buf, end, &raw mut s1, &raw mut s2);
            buf = end;
        }
        if php_zend_type_core::value_is_nonzero(len) {
            end = buf.offset(len as isize);
            loop {
                s1 = s1.wrapping_add(*buf as ::core::ffi::c_uint);
                s2 = s2.wrapping_add(s1);
                buf = buf.offset(1);
                if !(buf != end) {
                    break;
                }
            }
        }
        s1 = s1.wrapping_rem(ADLER32_BASE as ::core::ffi::c_uint);
        s2 = s2.wrapping_rem(ADLER32_BASE as ::core::ffi::c_uint);
    }
    return s2 << 16 as ::core::ffi::c_int | s1;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_script_checksum(
    mut persistent_script: *mut zend_persistent_script,
) -> ::core::ffi::c_uint {
    let mut mem: *mut ::core::ffi::c_uchar = (*persistent_script).mem as *mut ::core::ffi::c_uchar;
    let mut size: size_t = (*persistent_script).size;
    let mut persistent_script_check_block_size: size_t =
        (&raw mut (*persistent_script).dynamic_members as *mut ::core::ffi::c_char)
            .offset_from(persistent_script as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t;
    let mut checksum: ::core::ffi::c_uint = ADLER32_INIT as ::core::ffi::c_uint;
    if mem < persistent_script as *mut ::core::ffi::c_uchar {
        checksum = zend_adler32(
            checksum,
            mem,
            (persistent_script as *mut ::core::ffi::c_uchar).offset_from(mem) as ::core::ffi::c_long
                as uint32_t,
        );
        size = size.wrapping_sub(
            (persistent_script as *mut ::core::ffi::c_uchar).offset_from(mem) as ::core::ffi::c_long
                as size_t,
        );
        mem = mem.offset(
            (persistent_script as *mut ::core::ffi::c_uchar).offset_from(mem) as ::core::ffi::c_long
                as isize,
        );
    }
    zend_adler32(
        checksum,
        mem,
        persistent_script_check_block_size as uint32_t,
    );
    mem = mem.offset(::core::mem::size_of::<zend_persistent_script>() as usize as isize);
    size = (size as ::core::ffi::c_ulong).wrapping_sub(
        ::core::mem::size_of::<zend_persistent_script>() as usize as ::core::ffi::c_ulong,
    ) as size_t as size_t;
    if php_zend_type_core::value_is_positive(size) {
        checksum = zend_adler32(checksum, mem, size as uint32_t);
    }
    return checksum;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}


// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate this function
// ("Unimplemented builtin __builtin_ia32_vec_ext_v8hi" — the SSE2
// path). Faithful translation of the C file's own #else scalar branch
// (ext/opcache/zend_accelerator_util_funcs.c), so the results are
// identical — the same deliberate-scalar-fallback precedent as the
// crc32_x86 PCLMUL batch functions (round 11).
// ---------------------------------------------------------------------------
#[inline(always)]
unsafe extern "C" fn adler32_do16_loop(
    mut buf: *mut ::core::ffi::c_uchar,
    mut end: *mut ::core::ffi::c_uchar,
    mut s1_out: *mut ::core::ffi::c_uint,
    mut s2_out: *mut ::core::ffi::c_uint,
) {
    let mut s1: ::core::ffi::c_uint = *s1_out;
    let mut s2: ::core::ffi::c_uint = *s2_out;
    loop {
        // ADLER32_SCALAR_DO16(buf): 16x { s1 += *buf; s2 += s1; buf++ }
        let mut i: ::core::ffi::c_int = 0;
        while i < 16 as ::core::ffi::c_int {
            s1 = s1.wrapping_add(*buf.offset(i as isize) as ::core::ffi::c_uint);
            s2 = s2.wrapping_add(s1);
            i = i.wrapping_add(1);
        }
        buf = buf.offset(16 as isize);
        if !(buf != end) {
            break;
        }
    }
    *s1_out = s1;
    *s2_out = s2;
}
