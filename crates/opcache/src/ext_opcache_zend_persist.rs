#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{__m128i, _mm_cmpeq_epi8, _mm_setzero_si128, _mm_storeu_si128};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{__m128i, _mm_cmpeq_epi8, _mm_setzero_si128, _mm_storeu_si128};
#[cfg(target_arch = "x86_64")]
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
    fn zend_map_ptr_new() -> *mut ::core::ffi::c_void;
    fn zend_map_ptr_new_static() -> *mut ::core::ffi::c_void;
    fn zend_map_ptr_extend(last: size_t);
    static mut zend_map_ptr_static_last: size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn gc_remove_from_buffer(ref_0: *mut zend_refcounted);
    fn zend_class_implements_interface(
        class_ce: *const zend_class_entry,
        interface_ce: *const zend_class_entry,
    ) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_extensions_op_array_persist(
        op_array: *mut zend_op_array,
        mem: *mut ::core::ffi::c_void,
    ) -> size_t;
    fn zend_get_constant_str(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut zval;
    static mut file_cache_only: bool;
    static mut accel_shared_globals: *mut zend_accel_shared_globals;
    static mut accel_globals: zend_accel_globals;
    static mut zend_ce_aggregate: *mut zend_class_entry;
    static mut zend_ce_iterator: *mut zend_class_entry;
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn zend_shared_memdup_put_free(
        source: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_shared_memdup_free(
        source: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_shared_memdup_put(
        source: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_shared_memdup(
        source: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_accel_in_shm(ptr: *mut ::core::ffi::c_void) -> bool;
    fn zend_shared_alloc_register_xlat_entry(
        key: *const ::core::ffi::c_void,
        value: *const ::core::ffi::c_void,
    );
    fn zend_shared_alloc_get_xlat_entry(
        key: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut jit_globals: zend_jit_globals;
    fn zend_jit_op_array(
        op_array: *mut zend_op_array,
        script: *mut zend_script,
    ) -> ::core::ffi::c_int;
    fn zend_jit_script(script: *mut zend_script) -> ::core::ffi::c_int;
    fn zend_jit_unprotect();
    fn zend_jit_protect();
    fn zend_vm_set_opcode_handler_ex(
        opcode: *mut zend_op,
        op1_info: uint32_t,
        op2_info: uint32_t,
        res_info: uint32_t,
    );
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type_list {
    pub num_types: uint32_t,
    pub types: [zend_type; 1],
}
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
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_list {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub children: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast_list = _zend_ast_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_zval {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub val: zval,
}
pub type zend_ast_zval = _zend_ast_zval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_op_array {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub op_array: *mut zend_op_array,
}
pub type zend_ast_op_array = _zend_ast_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_fcc {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub fptr__ptr: *mut zend_function,
}
pub type zend_ast_fcc = _zend_ast_fcc;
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
pub type zend_jit_globals = _zend_jit_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_jit_globals {
    pub enabled: bool,
    pub on: bool,
    pub trigger: uint8_t,
    pub opt_level: uint8_t,
    pub opt_flags: uint32_t,
    pub options: *const ::core::ffi::c_char,
    pub buffer_size: zend_long,
    pub debug: zend_long,
    pub bisect_limit: zend_long,
    pub prof_threshold: ::core::ffi::c_double,
    pub max_root_traces: zend_long,
    pub max_side_traces: zend_long,
    pub max_exit_counters: zend_long,
    pub hot_loop: zend_long,
    pub hot_func: zend_long,
    pub hot_return: zend_long,
    pub hot_side_exit: zend_long,
    pub blacklist_root_trace: zend_long,
    pub blacklist_side_trace: zend_long,
    pub max_loop_unrolls: zend_long,
    pub max_recursive_calls: zend_long,
    pub max_recursive_returns: zend_long,
    pub max_polymorphic_calls: zend_long,
    pub max_trace_length: zend_long,
    pub symbols: *mut zend_sym_node,
    pub tracing: bool,
    pub current_trace: *mut zend_jit_trace_rec,
    pub current_frame: *mut zend_jit_trace_stack_frame,
    pub bad_root_cache_opline: [*const zend_op; 64],
    pub bad_root_cache_count: [uint8_t; 64],
    pub bad_root_cache_stop: [uint8_t; 64],
    pub bad_root_slot: uint32_t,
    pub exit_counters: *mut uint8_t,
}
pub type zend_jit_trace_stack_frame = _zend_jit_trace_stack_frame;
pub type zend_jit_trace_rec = _zend_jit_trace_rec;
pub type zend_sym_node = _sym_node;
pub type align_test = _align_test;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _align_test {
    pub ptr: *mut ::core::ffi::c_void,
    pub dbl: ::core::ffi::c_double,
    pub lng: zend_long,
}
pub type zend_attribute = _zend_attribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type zend_func_info = _zend_func_info;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_ARENA_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 20 as ::core::ffi::c_int;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_MASK: uint32_t = -(2 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_INFO_MASK: ::core::ffi::c_uint = 0xfffffc00 as ::core::ffi::c_uint;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_ARRAY: ::core::ffi::c_int = IS_ARRAY;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_PRELOADED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_CONSTANTS_UPDATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_FILE_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_ARENA_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_STRUCT_SIZE: usize = (::core::mem::size_of::<*mut zend_function>()
    as usize)
    .wrapping_mul(ZEND_PROPERTY_HOOK_COUNT as usize);
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_AST_SPECIAL_SHIFT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_AST_IS_LIST_SHIFT: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_AST_NUM_CHILDREN_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_size(mut children: uint32_t) -> size_t {
    return (8 as size_t).wrapping_add(
        (::core::mem::size_of::<*mut zend_ast>() as size_t).wrapping_mul(children as size_t),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_special(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_SPECIAL_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_decl(mut ast: *const zend_ast) -> bool {
    return php_zend_type_core::value_is_nonzero(zend_ast_is_special(ast) as ::core::ffi::c_int)
        && (*ast).kind as ::core::ffi::c_int >= ZEND_AST_FUNC_DECL as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_list(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_IS_LIST_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_list(mut ast: *mut zend_ast) -> *mut zend_ast_list {
    return ast as *mut zend_ast_list;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_num_children(mut ast: *const zend_ast) -> uint32_t {
    return ((*ast).kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
}
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL_EX: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_DECLARE_ATTRIBUTED_CONST: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
pub const _ZSTR_HEADER_SIZE: ::core::ffi::c_ulong = 24 as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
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
pub const CONST_OWNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
static mut uninitialized_bucket: [uint32_t; 2] = [HT_INVALID_IDX, HT_INVALID_IDX];
unsafe extern "C" fn zend_hash_persist(mut ht: *mut HashTable) {
    let mut idx: uint32_t = 0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    (*ht).u.flags |= HASH_FLAG_STATIC_KEYS as uint32_t;
    (*ht).pDestructor = None;
    (*ht).nInternalPointer = 0 as uint32_t;
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        if !(*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            (*ht).c2rust_unnamed.arData = (&raw mut (*accel_shared_globals).uninitialized_bucket
                as *mut ::core::ffi::c_char)
                .offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        } else {
            (*ht).c2rust_unnamed.arData =
                (&raw const uninitialized_bucket as *mut ::core::ffi::c_char).offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        }
        return;
    }
    if php_zend_type_core::value_is_zero((*ht).nNumUsed) {
        _efree(
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void,
        );
        (*ht).nTableMask = HT_MIN_MASK;
        if !(*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            (*ht).c2rust_unnamed.arData = (&raw mut (*accel_shared_globals).uninitialized_bucket
                as *mut ::core::ffi::c_char)
                .offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        } else {
            (*ht).c2rust_unnamed.arData =
                (&raw const uninitialized_bucket as *mut ::core::ffi::c_char).offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        }
        (*ht).u.flags |= HASH_FLAG_UNINITIALIZED as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut data: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
            data = zend_shared_memdup(
                data,
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*ht).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                    ),
            );
        } else {
            data = zend_shared_memdup_free(
                data,
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*ht).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                    ),
            );
        }
        (*ht).c2rust_unnamed.arData = (data as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
    } else if (*ht).nNumUsed > HT_MIN_SIZE as uint32_t
        && (*ht).nNumUsed < (-((*ht).nTableMask as int32_t) as uint32_t).wrapping_div(4 as uint32_t)
    {
        let mut old_data: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        let mut old_buckets: *mut Bucket = (*ht).c2rust_unnamed.arData;
        let mut hash_size: uint32_t = 0;
        hash_size = -((*ht).nTableMask as int32_t) as uint32_t;
        while hash_size >> 2 as ::core::ffi::c_int > (*ht).nNumUsed {
            hash_size >>= 1 as ::core::ffi::c_int;
        }
        (*ht).nTableMask = -(hash_size as int32_t) as uint32_t;
        (*ht).c2rust_unnamed.arData = (accel_globals.mem as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char).offset(
            ((hash_size as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_add(
                    ((*ht).nNumUsed as usize)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as usize),
                )
                .wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                )
                & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as isize,
        ) as *mut ::core::ffi::c_void;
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
                if !(php_zend_type_core::value_is_nonzero(size)) {
                    break;
                }
            }
        }
        memcpy(
            (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            old_buckets as *const ::core::ffi::c_void,
            ((*ht).nNumUsed as size_t).wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
        );
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
            _efree(old_data);
        }
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            p = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_UNDEF) {
                nIndex = ((*p).h | (*ht).nTableMask as zend_ulong) as uint32_t;
                (*p).val.u2.next = *(*ht)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize);
                *(*ht)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize) = idx;
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        let mut data_0: *mut ::core::ffi::c_void = accel_globals.mem;
        let mut old_data_0: *mut ::core::ffi::c_void =
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *mut ::core::ffi::c_void;
        accel_globals.mem = (data_0 as *mut ::core::ffi::c_char).offset(
            (((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                )
                .wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as size_t
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as size_t),
                )
                & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as size_t
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as size_t)) as isize,
        ) as *mut ::core::ffi::c_void;
        memcpy(
            data_0,
            old_data_0,
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                ),
        );
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
            _efree(old_data_0);
        }
        (*ht).c2rust_unnamed.arData = (data_0 as *mut ::core::ffi::c_char).offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
    };
}
unsafe extern "C" fn zend_persist_ast(mut ast: *mut zend_ast) -> *mut zend_ast {
    let mut i: uint32_t = 0;
    let mut node: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int
    {
        let mut copy: *mut zend_ast_zval = zend_shared_memdup(
            ast as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<zend_ast_zval>() as size_t,
        ) as *mut zend_ast_zval;
        zend_persist_zval(&raw mut (*copy).val);
        node = copy as *mut zend_ast;
    } else if zend_ast_is_list(ast) {
        let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
        let mut copy_0: *mut zend_ast_list = zend_shared_memdup(
            ast as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zend_ast_list>() as size_t)
                .wrapping_sub(::core::mem::size_of::<*mut zend_ast>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<*mut zend_ast>() as size_t)
                        .wrapping_mul((*list).children as size_t),
                ),
        ) as *mut zend_ast_list;
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw mut (*copy_0).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                let ref mut fresh18 =
                    *(&raw mut (*copy_0).child as *mut *mut zend_ast).offset(i as isize);
                *fresh18 = zend_persist_ast(
                    *(&raw mut (*copy_0).child as *mut *mut zend_ast).offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
        node = copy_0 as *mut zend_ast;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        let mut copy_1: *mut zend_ast_op_array = zend_shared_memdup(
            ast as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<zend_ast_op_array>() as size_t,
        ) as *mut zend_ast_op_array;
        let mut z: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        z.value.ptr = (*copy_1).op_array as *mut ::core::ffi::c_void;
        z.u1.type_info = IS_PTR as uint32_t;
        zend_persist_op_array(&raw mut z);
        (*copy_1).op_array = z.value.ptr as *mut zend_op_array;
        node = copy_1 as *mut zend_ast;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        let mut copy_2: *mut zend_ast_fcc = zend_shared_memdup(
            ast as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<zend_ast_fcc>() as size_t,
        ) as *mut zend_ast_fcc;
        if !(*accel_globals.current_persistent_script).corrupted {
            (*copy_2).fptr__ptr = zend_map_ptr_new() as *mut zend_function;
        }
        node = copy_2 as *mut zend_ast;
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        node = zend_shared_memdup(ast as *mut ::core::ffi::c_void, zend_ast_size(children))
            as *mut zend_ast;
        i = 0 as uint32_t;
        while i < children {
            if !(*(&raw mut (*node).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                let ref mut fresh19 =
                    *(&raw mut (*node).child as *mut *mut zend_ast).offset(i as isize);
                *fresh19 = zend_persist_ast(
                    *(&raw mut (*node).child as *mut *mut zend_ast).offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
    }
    return node;
}
unsafe extern "C" fn zend_persist_zval(mut z: *mut zval) {
    let mut new_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    match zval_get_type(z) as ::core::ffi::c_int {
        IS_STRING => {
            if !((*z).value.str_0 as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*z).value.str_0 as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*z).value.str_0 as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*z).value.str_0 as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*z).value.str_0 = new_str as *mut zend_string;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*z).value.str_0 as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*z).value.str_0).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*z).value.str_0 as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*z).value.str_0 = new_str as *mut zend_string;
                    zend_string_hash_val((*z).value.str_0 as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*z).value.str_0).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*z).value.str_0).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*z).value.str_0).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*z).value.str_0).gc.u.type_info = flags;
                }
            }
            (*z).u1.v.type_flags = 0 as uint8_t;
        }
        IS_ARRAY => {
            new_ptr =
                zend_shared_alloc_get_xlat_entry((*z).value.arr as *const ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(new_ptr.is_null()) {
                (*z).value.arr = new_ptr as *mut zend_array;
                (*z).u1.v.type_flags = 0 as uint8_t;
            } else if !(!(*accel_globals.current_persistent_script).corrupted
                && zend_accel_in_shm((*z).value.arr as *mut ::core::ffi::c_void)
                    as ::core::ffi::c_int
                    != 0)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if !(php_zend_type_core::value_is_nonzero((*z).u1.v.type_flags as ::core::ffi::c_int)) {
                    ht = zend_shared_memdup_put(
                        (*z).value.arr as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_array>() as size_t,
                    ) as *mut HashTable;
                } else {
                    let mut _p: *mut zend_refcounted = (*z).value.arr as *mut zend_refcounted;
                    if php_zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                        gc_remove_from_buffer(_p);
                    }
                    ht = zend_shared_memdup_put_free(
                        (*z).value.arr as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_array>() as size_t,
                    ) as *mut HashTable;
                }
                (*z).value.arr = ht as *mut zend_array;
                zend_hash_persist(ht);
                if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht: *const HashTable = ht;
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
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            zv = _z;
                            zend_persist_zval(zv);
                        }
                        _z = _z.offset(1);
                        _idx = _idx.wrapping_add(1);
                    }
                } else {
                    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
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
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_0 = (*_z_0).value.zv as *mut zval;
                        }
                        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            p = _p_0;
                            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                                if !((*p).key as *mut ::core::ffi::c_char
                                    >= (*accel_shared_globals).interned_strings.start
                                        as *mut ::core::ffi::c_char
                                    && ((*p).key as *mut ::core::ffi::c_char)
                                        < (*accel_shared_globals).interned_strings.top
                                            as *mut ::core::ffi::c_char)
                                {
                                    let mut new_str_0: *mut zend_string =
                                        zend_shared_alloc_get_xlat_entry(
                                            (*p).key as *const ::core::ffi::c_void,
                                        )
                                            as *mut zend_string;
                                    if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                                        zend_string_release_ex(
                                            (*p).key as *mut zend_string,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        (*p).key = new_str_0 as *mut zend_string;
                                    } else {
                                        new_str_0 = zend_shared_memdup_put(
                                            (*p).key as *mut ::core::ffi::c_void,
                                            (_ZSTR_HEADER_SIZE as size_t)
                                                .wrapping_add((*(*p).key).len)
                                                .wrapping_add(1 as size_t),
                                        )
                                            as *mut zend_string;
                                        zend_string_release_ex(
                                            (*p).key as *mut zend_string,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        (*p).key = new_str_0 as *mut zend_string;
                                        zend_string_hash_val((*p).key as *mut zend_string);
                                        zend_gc_set_refcount(
                                            &raw mut (*(*p).key).gc,
                                            2 as uint32_t,
                                        );
                                        let mut flags_0: uint32_t = (GC_STRING
                                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                                            {
                                                IS_STR_VALID_UTF8
                                            } else {
                                                0 as ::core::ffi::c_int
                                            }))
                                            as uint32_t;
                                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                                && (*accel_globals.current_persistent_script)
                                                    .corrupted
                                                    as ::core::ffi::c_int
                                                    != 0
                                        {
                                            (*(*p).key).gc.u.type_info = (GC_STRING
                                                | IS_STR_INTERNED << GC_FLAGS_SHIFT)
                                                as uint32_t;
                                            flags_0 |=
                                                (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                        } else {
                                            flags_0 |= ((IS_STR_INTERNED | IS_STR_PERMANENT)
                                                << GC_FLAGS_SHIFT)
                                                as uint32_t;
                                        }
                                        (*(*p).key).gc.u.type_info = flags_0;
                                    }
                                }
                            }
                            zend_persist_zval(&raw mut (*p).val);
                        }
                        _p_0 = _p_0.offset(1);
                    }
                }
                (*z).u1.v.type_flags = 0 as uint8_t;
                zend_gc_set_refcount(&raw mut (*(*z).value.counted).gc, 2 as uint32_t);
                (*(*z).value.counted).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        IS_CONSTANT_AST => {
            new_ptr =
                zend_shared_alloc_get_xlat_entry((*z).value.ast as *const ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(new_ptr.is_null()) {
                (*z).value.ast = new_ptr as *mut zend_ast_ref;
                (*z).u1.v.type_flags = 0 as uint8_t;
            } else if (*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
                != 0
                || !zend_accel_in_shm((*z).value.ast as *mut ::core::ffi::c_void)
            {
                let mut old_ref: *mut zend_ast_ref = (*z).value.ast;
                (*z).value.ast = zend_shared_memdup_put(
                    (*z).value.ast as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_ast_ref>() as size_t,
                ) as *mut zend_ast_ref;
                zend_persist_ast(
                    (old_ref as *mut ::core::ffi::c_char)
                        .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                        as *mut zend_ast,
                );
                (*z).u1.v.type_flags = 0 as uint8_t;
                zend_gc_set_refcount(&raw mut (*(*z).value.counted).gc, 1 as uint32_t);
                (*(*z).value.counted).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                _efree(old_ref as *mut ::core::ffi::c_void);
            }
        }
        IS_PTR | _ => {}
    };
}
unsafe extern "C" fn zend_persist_attributes(mut attributes: *mut HashTable) -> *mut HashTable {
    let mut i: uint32_t = 0;
    let mut v: *mut zval = ::core::ptr::null_mut::<zval>();
    if !(*accel_globals.current_persistent_script).corrupted
        && php_zend_type_core::value_is_nonzero(zend_accel_in_shm(attributes as *mut ::core::ffi::c_void) as ::core::ffi::c_int)
    {
        return attributes;
    }
    let mut xlat: *mut HashTable =
        zend_shared_alloc_get_xlat_entry(attributes as *const ::core::ffi::c_void)
            as *mut HashTable;
    if php_zend_type_core::ptr_is_present(xlat.is_null()) {
        return xlat;
    }
    zend_hash_persist(attributes);
    let mut __ht: *const HashTable = attributes;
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
            v = _z;
            let mut attr: *mut zend_attribute = (*v).value.ptr as *mut zend_attribute;
            let mut copy: *mut zend_attribute = zend_shared_memdup_put_free(
                attr as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zend_attribute>() as size_t)
                    .wrapping_add(
                        (::core::mem::size_of::<zend_attribute_arg>() as size_t)
                            .wrapping_mul((*attr).argc as size_t),
                    )
                    .wrapping_sub(::core::mem::size_of::<zend_attribute_arg>() as size_t),
            ) as *mut zend_attribute;
            if !((*copy).name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*copy).name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry((*copy).name as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*copy).name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*copy).name = new_str;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*copy).name as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*copy).name).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*copy).name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*copy).name = new_str;
                    zend_string_hash_val((*copy).name as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*copy).name).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*copy).name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*copy).name).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*copy).name).gc.u.type_info = flags;
                }
            }
            if !((*copy).lcname as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*copy).lcname as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_0: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry((*copy).lcname as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                    zend_string_release_ex(
                        (*copy).lcname as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*copy).lcname = new_str_0;
                } else {
                    new_str_0 = zend_shared_memdup_put(
                        (*copy).lcname as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*copy).lcname).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*copy).lcname as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*copy).lcname = new_str_0;
                    zend_string_hash_val((*copy).lcname as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*copy).lcname).gc, 2 as uint32_t);
                    let mut flags_0: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*copy).lcname).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*copy).lcname).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_0 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*copy).lcname).gc.u.type_info = flags_0;
                }
            }
            if php_zend_type_core::ptr_is_present((*copy).validation_error.is_null()) {
                if !((*copy).validation_error as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*copy).validation_error as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_1: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*copy).validation_error as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_1.is_null()) {
                        zend_string_release_ex(
                            (*copy).validation_error as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*copy).validation_error = new_str_1;
                    } else {
                        new_str_1 = zend_shared_memdup_put(
                            (*copy).validation_error as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*copy).validation_error).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*copy).validation_error as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*copy).validation_error = new_str_1;
                        zend_string_hash_val((*copy).validation_error as *mut zend_string);
                        zend_gc_set_refcount(
                            &raw mut (*(*copy).validation_error).gc,
                            2 as uint32_t,
                        );
                        let mut flags_1: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*copy).validation_error).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*copy).validation_error).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_1 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_1 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*copy).validation_error).gc.u.type_info = flags_1;
                    }
                }
            }
            i = 0 as uint32_t;
            while i < (*copy).argc {
                if !(*(&raw mut (*copy).args as *mut zend_attribute_arg).offset(i as isize))
                    .name
                    .is_null()
                {
                    if !((*(&raw mut (*copy).args as *mut zend_attribute_arg).offset(i as isize))
                        .name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*(&raw mut (*copy).args as *mut zend_attribute_arg).offset(i as isize))
                            .name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut new_str_2: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                            (*(&raw mut (*copy).args as *mut zend_attribute_arg).offset(i as isize))
                                .name as *const ::core::ffi::c_void,
                        )
                            as *mut zend_string;
                        if php_zend_type_core::ptr_is_present(new_str_2.is_null()) {
                            zend_string_release_ex(
                                (*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh16 = (*(&raw mut (*copy).args
                                as *mut zend_attribute_arg)
                                .offset(i as isize))
                            .name;
                            *fresh16 = new_str_2;
                        } else {
                            new_str_2 = zend_shared_memdup_put(
                                (*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name as *mut ::core::ffi::c_void,
                                (_ZSTR_HEADER_SIZE as size_t)
                                    .wrapping_add(
                                        (*(*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                            .offset(i as isize))
                                        .name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as *mut zend_string;
                            zend_string_release_ex(
                                (*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh17 = (*(&raw mut (*copy).args
                                as *mut zend_attribute_arg)
                                .offset(i as isize))
                            .name;
                            *fresh17 = new_str_2;
                            zend_string_hash_val(
                                (*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name as *mut zend_string,
                            );
                            zend_gc_set_refcount(
                                &raw mut (*(*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name)
                                    .gc,
                                2 as uint32_t,
                            );
                            let mut flags_2: uint32_t = (GC_STRING
                                | (if zval_gc_flags(
                                    (*(*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                        .offset(i as isize))
                                    .name)
                                        .gc
                                        .u
                                        .type_info,
                                ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                {
                                    IS_STR_VALID_UTF8
                                } else {
                                    0 as ::core::ffi::c_int
                                }))
                                as uint32_t;
                            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                    && (*accel_globals.current_persistent_script).corrupted
                                        as ::core::ffi::c_int
                                        != 0
                            {
                                (*(*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name)
                                    .gc
                                    .u
                                    .type_info =
                                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                flags_2 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            } else {
                                flags_2 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            }
                            (*(*(&raw mut (*copy).args as *mut zend_attribute_arg)
                                .offset(i as isize))
                            .name)
                                .gc
                                .u
                                .type_info = flags_2;
                        }
                    }
                }
                zend_persist_zval(
                    &raw mut (*(&raw mut (*copy).args as *mut zend_attribute_arg)
                        .offset(i as isize))
                    .value,
                );
                i = i.wrapping_add(1);
            }
            (*v).value.ptr = copy as *mut ::core::ffi::c_void;
            (*v).u1.type_info = IS_PTR as uint32_t;
        }
        _z = _z.offset(1);
        _idx = _idx.wrapping_add(1);
    }
    let mut ptr: *mut HashTable = zend_shared_memdup_put_free(
        attributes as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<HashTable>() as size_t,
    ) as *mut HashTable;
    zend_gc_set_refcount(&raw mut (*ptr).gc, 2 as uint32_t);
    (*ptr).gc.u.type_info =
        (GC_ARRAY | (IS_ARRAY_IMMUTABLE | GC_NOT_COLLECTABLE) << GC_FLAGS_SHIFT) as uint32_t;
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_pending_ce_cache_begin() {
    zend_accel_pending_ce_cache_discard();
    accel_globals.pending_ce_cache = (if 0 != 0 {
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
    _zend_hash_init(
        accel_globals.pending_ce_cache,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_pending_ce_cache_discard() {
    if php_zend_type_core::ptr_is_present(accel_globals.pending_ce_cache.is_null()) {
        zend_hash_destroy(accel_globals.pending_ce_cache);
        _efree(accel_globals.pending_ce_cache as *mut ::core::ffi::c_void);
        accel_globals.pending_ce_cache = ::core::ptr::null_mut::<HashTable>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_get_class_name_map_ptr(mut type_name: *mut zend_string) {
    let mut ret: uint32_t = 0;
    let mut slot: *mut zval = ::core::ptr::null_mut::<zval>();
    if (*type_name).len
        == (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*type_name).val as *mut ::core::ffi::c_char,
            (*type_name).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).val
                as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len,
        ) == 0
        || (*type_name).len
            == (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len
            && zend_binary_strcasecmp(
                &raw mut (*type_name).val as *mut ::core::ffi::c_char,
                (*type_name).len,
                &raw mut (**zend_known_strings
                    .offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
                (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len,
            ) == 0
    {
        return;
    }
    if zstr_has_ce_cache(type_name) {
        return;
    }
    if php_zend_type_core::flags_any_set(zval_gc_flags((*type_name).gc.u.type_info), GC_IMMUTABLE as uint32_t)
        && php_zend_type_core::flags_any_set(zval_gc_flags((*type_name).gc.u.type_info), IS_STR_PERMANENT as uint32_t)
    {
        slot = zend_hash_index_lookup(
            accel_globals.pending_ce_cache,
            type_name as uintptr_t as zend_ulong,
        ) as *mut zval;
        if zval_get_type(slot) as ::core::ffi::c_int != IS_NULL {
            return;
        }
        loop {
            ret = zend_map_ptr_new() as uintptr_t as uint32_t;
            if !(ret <= 2 as uint32_t) {
                break;
            }
        }
        let mut __z: *mut zval = slot;
        (*__z).value.lval = ret as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    }
}
unsafe extern "C" fn zend_persist_type(mut type_0: *mut zend_type) {
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut list: *mut zend_type_list = (*type_0).ptr as *mut zend_type_list;
        if (*type_0).type_mask & _ZEND_TYPE_ARENA_BIT as uint32_t != 0 as uint32_t
            || php_zend_type_core::value_is_nonzero(zend_accel_in_shm(list as *mut ::core::ffi::c_void) as ::core::ffi::c_int)
        {
            list = zend_shared_memdup_put(
                list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zend_type_list>() as size_t).wrapping_add(
                    ((*list).num_types.wrapping_sub(1 as uint32_t) as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
                ),
            ) as *mut zend_type_list;
            (*type_0).type_mask =
                ((*type_0).type_mask as ::core::ffi::c_uint & !_ZEND_TYPE_ARENA_BIT) as uint32_t;
        } else {
            list = zend_shared_memdup_put_free(
                list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zend_type_list>() as size_t).wrapping_add(
                    ((*list).num_types.wrapping_sub(1 as uint32_t) as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
                ),
            ) as *mut zend_type_list;
        }
        (*type_0).ptr = list as *mut ::core::ffi::c_void;
    }
    let mut single_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _cur: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = (*type_0).ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        if (*single_type).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            zend_persist_type(single_type);
        } else if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut type_name: *mut zend_string = (*single_type).ptr as *mut zend_string;
            if !(type_name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && (type_name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry(type_name as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        type_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    type_name = new_str;
                } else {
                    new_str = zend_shared_memdup_put(
                        type_name as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*type_name).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        type_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    type_name = new_str;
                    zend_string_hash_val(type_name as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*type_name).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*type_name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*type_name).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*type_name).gc.u.type_info = flags;
                }
            }
            (*single_type).ptr = type_name as *mut ::core::ffi::c_void;
            if !(*accel_globals.current_persistent_script).corrupted {
                zend_accel_get_class_name_map_ptr(type_name);
            }
        }
        _cur = _cur.offset(1);
        if !(_cur < _end as *mut zend_type) {
            break;
        }
    }
}
unsafe extern "C" fn zend_persist_op_array_ex(
    mut op_array: *mut zend_op_array,
    mut main_persistent_script: *mut zend_persistent_script,
) {
    let mut persist_ptr: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut orig_literals: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present((*op_array).refcount.is_null()) && {
        *(*op_array).refcount = (*(*op_array).refcount).wrapping_sub(1);
        *(*op_array).refcount == 0 as uint32_t
    } {
        _efree((*op_array).refcount as *mut ::core::ffi::c_void);
    }
    (*op_array).refcount = ::core::ptr::null_mut::<uint32_t>();
    if php_zend_type_core::ptr_is_present(main_persistent_script.is_null()) {
        let mut orig_execute_data: *mut zend_execute_data =
            executor_globals.current_execute_data as *mut zend_execute_data;
        let mut fake_execute_data: zend_execute_data = _zend_execute_data {
            opline: ::core::ptr::null::<zend_op>(),
            call: ::core::ptr::null_mut::<zend_execute_data>(),
            return_value: ::core::ptr::null_mut::<zval>(),
            func: ::core::ptr::null_mut::<zend_function>(),
            This: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            prev_execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
            symbol_table: ::core::ptr::null_mut::<zend_array>(),
            run_time_cache: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            extra_named_params: ::core::ptr::null_mut::<zend_array>(),
        };
        let mut offset: *mut zval = ::core::ptr::null_mut::<zval>();
        memset(
            &raw mut fake_execute_data as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_execute_data>() as size_t,
        );
        fake_execute_data.func = op_array as *mut zend_function;
        executor_globals.current_execute_data =
            &raw mut fake_execute_data as *mut _zend_execute_data;
        offset = zend_get_constant_str(
            b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if php_zend_type_core::ptr_is_present(offset.is_null()) {
            (*main_persistent_script).compiler_halt_offset = (*offset).value.lval;
        }
        executor_globals.current_execute_data = orig_execute_data as *mut _zend_execute_data;
    }
    if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        let mut old_name: *mut zend_string = (*op_array).function_name;
        if !((*op_array).function_name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).function_name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                (*op_array).function_name as *const ::core::ffi::c_void,
            ) as *mut zend_string;
            if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                zend_string_release_ex(
                    (*op_array).function_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                (*op_array).function_name = new_str;
            } else {
                new_str = zend_shared_memdup_put(
                    (*op_array).function_name as *mut ::core::ffi::c_void,
                    (_ZSTR_HEADER_SIZE as size_t)
                        .wrapping_add((*(*op_array).function_name).len)
                        .wrapping_add(1 as size_t),
                ) as *mut zend_string;
                zend_string_release_ex(
                    (*op_array).function_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                (*op_array).function_name = new_str;
                zend_string_hash_val((*op_array).function_name as *mut zend_string);
                zend_gc_set_refcount(&raw mut (*(*op_array).function_name).gc, 2 as uint32_t);
                let mut flags: uint32_t = (GC_STRING
                    | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*op_array).function_name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                    {
                        IS_STR_VALID_UTF8
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t;
                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                        && (*accel_globals.current_persistent_script).corrupted
                            as ::core::ffi::c_int
                            != 0
                {
                    (*(*op_array).function_name).gc.u.type_info =
                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    flags |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*(*op_array).function_name).gc.u.type_info = flags;
            }
        }
        if (*op_array).function_name != old_name
            && zend_shared_alloc_get_xlat_entry(
                &raw mut (*op_array).function_name as *const ::core::ffi::c_void,
            )
            .is_null()
        {
            zend_shared_alloc_register_xlat_entry(
                &raw mut (*op_array).function_name as *const ::core::ffi::c_void,
                old_name as *const ::core::ffi::c_void,
            );
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
        let mut scope: *mut zend_class_entry =
            zend_shared_alloc_get_xlat_entry((*op_array).scope as *const ::core::ffi::c_void)
                as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_present(scope.is_null()) {
            (*op_array).scope = scope;
        }
        if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
            let mut ptr: *mut zend_function = zend_shared_alloc_get_xlat_entry(
                (*op_array).prototype as *const ::core::ffi::c_void,
            ) as *mut zend_function;
            if php_zend_type_core::ptr_is_present(ptr.is_null()) {
                (*op_array).prototype = ptr;
            }
        }
        persist_ptr =
            zend_shared_alloc_get_xlat_entry((*op_array).opcodes as *const ::core::ffi::c_void)
                as *mut zend_op;
        if php_zend_type_core::ptr_is_present(persist_ptr.is_null()) {
            (*op_array).opcodes = persist_ptr as *mut zend_op;
            if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
                (*op_array).static_variables = zend_shared_alloc_get_xlat_entry(
                    (*op_array).static_variables as *const ::core::ffi::c_void,
                ) as *mut HashTable;
            }
            if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
                (*op_array).literals = zend_shared_alloc_get_xlat_entry(
                    (*op_array).literals as *const ::core::ffi::c_void,
                ) as *mut zval;
            }
            if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
                (*op_array).filename = zend_shared_alloc_get_xlat_entry(
                    (*op_array).filename as *const ::core::ffi::c_void,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
                let mut arg_info: *mut zend_arg_info = (*op_array).arg_info;
                if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
                    arg_info = arg_info.offset(-1);
                }
                arg_info = zend_shared_alloc_get_xlat_entry(arg_info as *const ::core::ffi::c_void)
                    as *mut zend_arg_info;
                if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
                    arg_info = arg_info.offset(1);
                }
                (*op_array).arg_info = arg_info;
            }
            if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
                (*op_array).live_range = zend_shared_alloc_get_xlat_entry(
                    (*op_array).live_range as *const ::core::ffi::c_void,
                ) as *mut zend_live_range;
            }
            if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
                if accel_globals.accel_directives.save_comments {
                    (*op_array).doc_comment = zend_shared_alloc_get_xlat_entry(
                        (*op_array).doc_comment as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                } else {
                    (*op_array).doc_comment = ::core::ptr::null_mut::<zend_string>();
                }
            }
            if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
                (*op_array).attributes = zend_shared_alloc_get_xlat_entry(
                    (*op_array).attributes as *const ::core::ffi::c_void,
                ) as *mut HashTable;
            }
            if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
                (*op_array).try_catch_array = zend_shared_alloc_get_xlat_entry(
                    (*op_array).try_catch_array as *const ::core::ffi::c_void,
                ) as *mut zend_try_catch_element;
            }
            if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
                (*op_array).vars = zend_shared_alloc_get_xlat_entry(
                    (*op_array).vars as *const ::core::ffi::c_void,
                ) as *mut *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*op_array).dynamic_func_defs.is_null()) {
                (*op_array).dynamic_func_defs = zend_shared_alloc_get_xlat_entry(
                    (*op_array).dynamic_func_defs as *const ::core::ffi::c_void,
                ) as *mut *mut zend_op_array;
            }
            accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char).offset(
                (zend_extensions_op_array_persist(op_array, accel_globals.mem).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as size_t
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as size_t),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as size_t
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as size_t)) as isize,
            ) as *mut ::core::ffi::c_void;
            return;
        }
    } else {
        (*op_array).prototype = ::core::ptr::null_mut::<zend_function>();
    }
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null())
        && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_CLOSURE as uint32_t)
        && php_zend_type_core::flags_any_set((*(*op_array).scope).ce_flags, ZEND_ACC_CACHED as uint32_t)
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null())
        && !zend_accel_in_shm((*op_array).static_variables as *mut ::core::ffi::c_void)
    {
        let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        zend_hash_persist((*op_array).static_variables);
        let mut __ht: *const HashTable = (*op_array).static_variables;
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
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p;
                if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_0: *mut zend_string =
                        zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                            as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_0 as *mut zend_string;
                    } else {
                        new_str_0 = zend_shared_memdup_put(
                            (*p).key as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_0 as *mut zend_string;
                        zend_string_hash_val((*p).key as *mut zend_string);
                        zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                        let mut flags_0: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*p).key).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_0 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*p).key).gc.u.type_info = flags_0;
                    }
                }
                zend_persist_zval(&raw mut (*p).val);
            }
            _p = _p.offset(1);
        }
        (*op_array).static_variables = zend_shared_memdup_put_free(
            (*op_array).static_variables as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
        zend_gc_set_refcount(&raw mut (*(*op_array).static_variables).gc, 2 as uint32_t);
        (*(*op_array).static_variables).gc.u.type_info =
            (GC_ARRAY | (IS_ARRAY_IMMUTABLE | GC_NOT_COLLECTABLE) << GC_FLAGS_SHIFT) as uint32_t;
    }
    if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut p_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        orig_literals = (*op_array).literals;
        p_0 = zend_shared_memdup_put(
            (*op_array).literals as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zval>() as size_t)
                .wrapping_mul((*op_array).last_literal as size_t),
        ) as *mut zval;
        end = p_0.offset((*op_array).last_literal as isize);
        (*op_array).literals = p_0;
        while p_0 < end {
            zend_persist_zval(p_0);
            p_0 = p_0.offset(1);
        }
    }
    let mut new_opcodes: *mut zend_op = zend_shared_memdup_put(
        (*op_array).opcodes as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<zend_op>() as size_t).wrapping_mul((*op_array).last as size_t),
    ) as *mut zend_op;
    let mut opline: *mut zend_op = new_opcodes;
    let mut end_0: *mut zend_op = new_opcodes.offset((*op_array).last as isize);
    while opline < end_0 {
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((*op_array).literals.offset(
                (((*op_array)
                    .opcodes
                    .offset(opline.offset_from(new_opcodes) as ::core::ffi::c_long as isize)
                    as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize)
                    as *mut zval)
                    .offset_from(orig_literals) as ::core::ffi::c_long as isize,
            ) as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_SEND_VAL
                || (*opline).opcode as ::core::ffi::c_int == ZEND_SEND_VAL_EX
                || (*opline).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
            {
                zend_vm_set_opcode_handler_ex(opline, 0 as uint32_t, 0 as uint32_t, 0 as uint32_t);
            }
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((*op_array).literals.offset(
                (((*op_array)
                    .opcodes
                    .offset(opline.offset_from(new_opcodes) as ::core::ffi::c_long as isize)
                    as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize)
                    as *mut zval)
                    .offset_from(orig_literals) as ::core::ffi::c_long as isize,
            ) as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).opcode as ::core::ffi::c_int == ZEND_OP_DATA
            && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
                == ZEND_DECLARE_ATTRIBUTED_CONST
        {
            let mut literal: *mut zval = (opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval;
            let mut attributes: *mut HashTable = (*literal).value.ptr as *mut HashTable;
            attributes = zend_persist_attributes(attributes);
            (*literal).value.ptr = attributes as *mut ::core::ffi::c_void;
            (*literal).u1.type_info = IS_PTR as uint32_t;
        }
        opline = opline.offset(1);
    }
    _efree((*op_array).opcodes as *mut ::core::ffi::c_void);
    (*op_array).opcodes = new_opcodes as *mut zend_op;
    if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
        let mut new_str_1: *mut zend_string =
            zend_shared_alloc_get_xlat_entry((*op_array).filename as *const ::core::ffi::c_void)
                as *mut zend_string;
        if php_zend_type_core::ptr_is_present(new_str_1.is_null()) {
            zend_string_release_ex(
                (*op_array).filename as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*op_array).filename = new_str_1;
        } else {
            new_str_1 = zend_shared_memdup_put(
                (*op_array).filename as *mut ::core::ffi::c_void,
                (_ZSTR_HEADER_SIZE as size_t)
                    .wrapping_add((*(*op_array).filename).len)
                    .wrapping_add(1 as size_t),
            ) as *mut zend_string;
            zend_string_release_ex(
                (*op_array).filename as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*op_array).filename = new_str_1;
            zend_string_hash_val((*op_array).filename as *mut zend_string);
            zend_gc_set_refcount(&raw mut (*(*op_array).filename).gc, 2 as uint32_t);
            let mut flags_1: uint32_t = (GC_STRING
                | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*op_array).filename).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                {
                    IS_STR_VALID_UTF8
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t;
            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                    && (*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
                        != 0
            {
                (*(*op_array).filename).gc.u.type_info =
                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                flags_1 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                flags_1 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
            }
            (*(*op_array).filename).gc.u.type_info = flags_1;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
        let mut arg_info_0: *mut zend_arg_info = (*op_array).arg_info;
        let mut num_args: uint32_t = (*op_array).num_args;
        let mut i: uint32_t = 0;
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            arg_info_0 = arg_info_0.offset(-1);
            num_args = num_args.wrapping_add(1);
        }
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        arg_info_0 = zend_shared_memdup_put_free(
            arg_info_0 as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zend_arg_info>() as size_t).wrapping_mul(num_args as size_t),
        ) as *mut zend_arg_info;
        i = 0 as uint32_t;
        while i < num_args {
            if !(*arg_info_0.offset(i as isize)).name.is_null() {
                if !((*arg_info_0.offset(i as isize)).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*arg_info_0.offset(i as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_2: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*arg_info_0.offset(i as isize)).name as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_2.is_null()) {
                        zend_string_release_ex(
                            (*arg_info_0.offset(i as isize)).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh11 = (*arg_info_0.offset(i as isize)).name;
                        *fresh11 = new_str_2;
                    } else {
                        new_str_2 = zend_shared_memdup_put(
                            (*arg_info_0.offset(i as isize)).name as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*arg_info_0.offset(i as isize)).name).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*arg_info_0.offset(i as isize)).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh12 = (*arg_info_0.offset(i as isize)).name;
                        *fresh12 = new_str_2;
                        zend_string_hash_val(
                            (*arg_info_0.offset(i as isize)).name as *mut zend_string,
                        );
                        zend_gc_set_refcount(
                            &raw mut (*(*arg_info_0.offset(i as isize)).name).gc,
                            2 as uint32_t,
                        );
                        let mut flags_2: uint32_t = (GC_STRING
                            | (if zval_gc_flags(
                                (*(*arg_info_0.offset(i as isize)).name).gc.u.type_info,
                            ) & IS_STR_VALID_UTF8 as uint32_t != 0
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*arg_info_0.offset(i as isize)).name).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_2 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_2 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*arg_info_0.offset(i as isize)).name).gc.u.type_info = flags_2;
                    }
                }
            }
            zend_persist_type(&raw mut (*arg_info_0.offset(i as isize)).type_0);
            i = i.wrapping_add(1);
        }
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            arg_info_0 = arg_info_0.offset(1);
        }
        (*op_array).arg_info = arg_info_0;
    }
    if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        (*op_array).live_range = zend_shared_memdup_put_free(
            (*op_array).live_range as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zend_live_range>() as size_t)
                .wrapping_mul((*op_array).last_live_range as size_t),
        ) as *mut zend_live_range;
    }
    if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
        if accel_globals.accel_directives.save_comments {
            if !((*op_array).doc_comment as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*op_array).doc_comment as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_3: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*op_array).doc_comment as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_3.is_null()) {
                    zend_string_release_ex(
                        (*op_array).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*op_array).doc_comment = new_str_3;
                } else {
                    new_str_3 = zend_shared_memdup_put(
                        (*op_array).doc_comment as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*op_array).doc_comment).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*op_array).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*op_array).doc_comment = new_str_3;
                    zend_string_hash_val((*op_array).doc_comment as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*op_array).doc_comment).gc, 2 as uint32_t);
                    let mut flags_3: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*op_array).doc_comment).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*op_array).doc_comment).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_3 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_3 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*op_array).doc_comment).gc.u.type_info = flags_3;
                }
            }
        } else {
            zend_string_release_ex(
                (*op_array).doc_comment as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*op_array).doc_comment = ::core::ptr::null_mut::<zend_string>();
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
        (*op_array).attributes = zend_persist_attributes((*op_array).attributes);
    }
    if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
        (*op_array).try_catch_array = zend_shared_memdup_put_free(
            (*op_array).try_catch_array as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zend_try_catch_element>() as size_t)
                .wrapping_mul((*op_array).last_try_catch as size_t),
        ) as *mut zend_try_catch_element;
    }
    if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
        let mut i_0: ::core::ffi::c_int = 0;
        (*op_array).vars = zend_shared_memdup_put_free(
            (*op_array).vars as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_string>() as size_t)
                .wrapping_mul((*op_array).last_var as size_t),
        ) as *mut *mut zend_string;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < (*op_array).last_var {
            if !(*(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && (*(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_4: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    *(*op_array).vars.offset(i_0 as isize) as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_4.is_null()) {
                    zend_string_release_ex(
                        *(*op_array).vars.offset(i_0 as isize) as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh13 = *(*op_array).vars.offset(i_0 as isize);
                    *fresh13 = new_str_4;
                } else {
                    new_str_4 = zend_shared_memdup_put(
                        *(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((**(*op_array).vars.offset(i_0 as isize)).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        *(*op_array).vars.offset(i_0 as isize) as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh14 = *(*op_array).vars.offset(i_0 as isize);
                    *fresh14 = new_str_4;
                    zend_string_hash_val(*(*op_array).vars.offset(i_0 as isize) as *mut zend_string);
                    zend_gc_set_refcount(
                        &raw mut (**(*op_array).vars.offset(i_0 as isize)).gc,
                        2 as uint32_t,
                    );
                    let mut flags_4: uint32_t = (GC_STRING
                        | (if zval_gc_flags(
                            (**(*op_array).vars.offset(i_0 as isize)).gc.u.type_info,
                        ) & IS_STR_VALID_UTF8 as uint32_t != 0
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (**(*op_array).vars.offset(i_0 as isize)).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_4 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_4 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (**(*op_array).vars.offset(i_0 as isize)).gc.u.type_info = flags_4;
                }
            }
            i_0 += 1;
        }
    }
    if php_zend_type_core::value_is_nonzero((*op_array).num_dynamic_func_defs) {
        (*op_array).dynamic_func_defs = zend_shared_memdup_put_free(
            (*op_array).dynamic_func_defs as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_function>() as size_t)
                .wrapping_mul((*op_array).num_dynamic_func_defs as size_t),
        ) as *mut *mut zend_op_array;
        let mut i_1: uint32_t = 0 as uint32_t;
        while i_1 < (*op_array).num_dynamic_func_defs {
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            tmp.value.ptr =
                *(*op_array).dynamic_func_defs.offset(i_1 as isize) as *mut ::core::ffi::c_void;
            tmp.u1.type_info = IS_PTR as uint32_t;
            zend_persist_op_array(&raw mut tmp);
            let ref mut fresh15 = *(*op_array).dynamic_func_defs.offset(i_1 as isize);
            *fresh15 = tmp.value.ptr as *mut zend_op_array;
            i_1 = i_1.wrapping_add(1);
        }
    }
    accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char).offset(
        (zend_extensions_op_array_persist(op_array, accel_globals.mem).wrapping_add(
            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as size_t
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as size_t),
        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t)) as isize,
    ) as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn zend_persist_op_array(mut zv: *mut zval) {
    let mut op_array: *mut zend_op_array = (*zv).value.ptr as *mut zend_op_array;
    let mut old_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    old_op_array = zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void)
        as *mut zend_op_array;
    if php_zend_type_core::ptr_is_absent(old_op_array.is_null()) {
        (*zv).value.ptr = zend_shared_memdup_put(
            (*zv).value.ptr,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
        op_array = (*zv).value.ptr as *mut zend_op_array;
        zend_persist_op_array_ex(op_array, ::core::ptr::null_mut::<zend_persistent_script>());
        if !(*accel_globals.current_persistent_script).corrupted {
            (*op_array).fn_flags |= ZEND_ACC_IMMUTABLE as uint32_t;
            (*op_array).run_time_cache__ptr = zend_map_ptr_new() as *mut *mut ::core::ffi::c_void;
            if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
                (*op_array).static_variables_ptr__ptr = zend_map_ptr_new() as *mut HashTable;
            }
        }
        if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int)
            && jit_globals.opt_level as ::core::ffi::c_int <= ZEND_JIT_LEVEL_OPT_FUNCS
            && (php_zend_type_core::ptr_is_absent(accel_globals.current_persistent_script.is_null())
                || !(*accel_globals.current_persistent_script).corrupted)
        {
            zend_jit_op_array(
                op_array,
                if php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null()) {
                    &raw mut (*accel_globals.current_persistent_script).script
                } else {
                    ::core::ptr::null_mut::<zend_script>()
                },
            );
        }
    } else {
        (*zv).value.ptr = old_op_array as *mut ::core::ffi::c_void;
    };
}
unsafe extern "C" fn zend_persist_class_method(
    mut op_array: *mut zend_op_array,
    mut ce: *mut zend_class_entry,
) -> *mut zend_op_array {
    let mut old_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    if (*op_array).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_ARENA_ALLOCATED as uint32_t) {
            old_op_array = zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void)
                as *mut zend_op_array;
            if php_zend_type_core::ptr_is_present(old_op_array.is_null()) {
                return old_op_array;
            } else {
                op_array = zend_shared_memdup_put(
                    op_array as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_internal_function>() as size_t,
                ) as *mut zend_op_array;
                if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
                    let mut persist_ptr: *mut ::core::ffi::c_void =
                        ::core::ptr::null_mut::<::core::ffi::c_void>();
                    persist_ptr = zend_shared_alloc_get_xlat_entry(
                        (*op_array).scope as *const ::core::ffi::c_void,
                    );
                    if php_zend_type_core::ptr_is_present(persist_ptr.is_null()) {
                        (*op_array).scope = persist_ptr as *mut zend_class_entry;
                    }
                    if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
                        persist_ptr = zend_shared_alloc_get_xlat_entry(
                            (*op_array).prototype as *const ::core::ffi::c_void,
                        );
                        if php_zend_type_core::ptr_is_present(persist_ptr.is_null()) {
                            (*op_array).prototype = persist_ptr as *mut zend_function;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_absent((*op_array).scope.is_null())
                    || (*op_array).scope == ce
                        && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                {
                    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_PRELOADED as uint32_t) {
                        (*op_array).run_time_cache__ptr =
                            zend_map_ptr_new_static() as *mut *mut ::core::ffi::c_void;
                    } else {
                        (*op_array).run_time_cache__ptr =
                            zend_map_ptr_new() as *mut *mut ::core::ffi::c_void;
                    }
                }
            }
        }
        return op_array;
    }
    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_IMMUTABLE as uint32_t)
        && !(*accel_globals.current_persistent_script).corrupted
        && php_zend_type_core::value_is_nonzero(zend_accel_in_shm(op_array as *mut ::core::ffi::c_void) as ::core::ffi::c_int)
    {
        zend_shared_alloc_register_xlat_entry(
            op_array as *const ::core::ffi::c_void,
            op_array as *const ::core::ffi::c_void,
        );
        return op_array;
    }
    old_op_array = zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void)
        as *mut zend_op_array;
    if php_zend_type_core::ptr_is_present(old_op_array.is_null()) {
        if php_zend_type_core::ptr_is_present((*op_array).refcount.is_null()) && {
            *(*op_array).refcount = (*(*op_array).refcount).wrapping_sub(1);
            *(*op_array).refcount == 0 as uint32_t
        } {
            _efree((*op_array).refcount as *mut ::core::ffi::c_void);
        }
        let mut old_function_name: *mut zend_string = zend_shared_alloc_get_xlat_entry(
            &raw mut (*old_op_array).function_name as *const ::core::ffi::c_void,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_present(old_function_name.is_null()) {
            zend_string_release_ex(
                old_function_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        return old_op_array;
    }
    op_array = zend_shared_memdup_put(
        op_array as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zend_op_array>() as size_t,
    ) as *mut zend_op_array;
    zend_persist_op_array_ex(op_array, ::core::ptr::null_mut::<zend_persistent_script>());
    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
        (*op_array).fn_flags |= ZEND_ACC_IMMUTABLE as uint32_t;
        if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            (*op_array).run_time_cache__ptr = zend_map_ptr_new() as *mut *mut ::core::ffi::c_void;
            if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
                (*op_array).static_variables_ptr__ptr = zend_map_ptr_new() as *mut HashTable;
            }
        } else {
            (*op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
            (*op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
        }
    }
    return op_array;
}
unsafe extern "C" fn zend_persist_property_info(
    mut prop: *mut zend_property_info,
) -> *mut zend_property_info {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    prop = zend_shared_memdup_put(
        prop as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zend_property_info>() as size_t,
    ) as *mut zend_property_info;
    ce = zend_shared_alloc_get_xlat_entry((*prop).ce as *const ::core::ffi::c_void)
        as *mut zend_class_entry;
    if php_zend_type_core::ptr_is_present(ce.is_null()) {
        (*prop).ce = ce;
    }
    if !((*prop).name as *mut ::core::ffi::c_char
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && ((*prop).name as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut new_str: *mut zend_string =
            zend_shared_alloc_get_xlat_entry((*prop).name as *const ::core::ffi::c_void)
                as *mut zend_string;
        if php_zend_type_core::ptr_is_present(new_str.is_null()) {
            zend_string_release_ex(
                (*prop).name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*prop).name = new_str;
        } else {
            new_str = zend_shared_memdup_put(
                (*prop).name as *mut ::core::ffi::c_void,
                (_ZSTR_HEADER_SIZE as size_t)
                    .wrapping_add((*(*prop).name).len)
                    .wrapping_add(1 as size_t),
            ) as *mut zend_string;
            zend_string_release_ex(
                (*prop).name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*prop).name = new_str;
            zend_string_hash_val((*prop).name as *mut zend_string);
            zend_gc_set_refcount(&raw mut (*(*prop).name).gc, 2 as uint32_t);
            let mut flags: uint32_t = (GC_STRING
                | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*prop).name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                {
                    IS_STR_VALID_UTF8
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t;
            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                    && (*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
                        != 0
            {
                (*(*prop).name).gc.u.type_info =
                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                flags |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
            }
            (*(*prop).name).gc.u.type_info = flags;
        }
    }
    if php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null()) {
        if accel_globals.accel_directives.save_comments {
            if !((*prop).doc_comment as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*prop).doc_comment as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_0: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*prop).doc_comment as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                    zend_string_release_ex(
                        (*prop).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*prop).doc_comment = new_str_0;
                } else {
                    new_str_0 = zend_shared_memdup_put(
                        (*prop).doc_comment as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*prop).doc_comment).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*prop).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*prop).doc_comment = new_str_0;
                    zend_string_hash_val((*prop).doc_comment as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*prop).doc_comment).gc, 2 as uint32_t);
                    let mut flags_0: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*prop).doc_comment).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*prop).doc_comment).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_0 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*prop).doc_comment).gc.u.type_info = flags_0;
                }
            }
        } else {
            if zend_shared_alloc_get_xlat_entry((*prop).doc_comment as *const ::core::ffi::c_void)
                .is_null()
            {
                zend_shared_alloc_register_xlat_entry(
                    (*prop).doc_comment as *const ::core::ffi::c_void,
                    (*prop).doc_comment as *const ::core::ffi::c_void,
                );
            }
            zend_string_release_ex(
                (*prop).doc_comment as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*prop).doc_comment = ::core::ptr::null_mut::<zend_string>();
        }
    }
    if php_zend_type_core::ptr_is_present((*prop).attributes.is_null()) {
        (*prop).attributes = zend_persist_attributes((*prop).attributes);
    }
    if php_zend_type_core::ptr_is_present((*prop).prototype.is_null()) {
        let mut new_prototype: *mut zend_property_info =
            zend_shared_alloc_get_xlat_entry((*prop).prototype as *const ::core::ffi::c_void)
                as *mut zend_property_info;
        if php_zend_type_core::ptr_is_present(new_prototype.is_null()) {
            (*prop).prototype = new_prototype;
        }
    }
    if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
        (*prop).hooks = zend_shared_memdup_put(
            (*prop).hooks as *mut ::core::ffi::c_void,
            ZEND_PROPERTY_HOOK_STRUCT_SIZE,
        ) as *mut *mut zend_function;
        let mut i: uint32_t = 0 as uint32_t;
        while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
            if !(*(*prop).hooks.offset(i as isize)).is_null() {
                let mut hook: *mut zend_op_array = zend_persist_class_method(
                    &raw mut (**(*prop).hooks.offset(i as isize)).op_array,
                    ce,
                );
                if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int)
                    && jit_globals.opt_level as ::core::ffi::c_int <= ZEND_JIT_LEVEL_OPT_FUNCS
                    && (php_zend_type_core::ptr_is_absent(accel_globals.current_persistent_script.is_null())
                        || !(*accel_globals.current_persistent_script).corrupted)
                {
                    if (*hook).scope == ce
                        && php_zend_type_core::flags_are_clear((*hook).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                    {
                        zend_jit_op_array(
                            hook,
                            if php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null()) {
                                &raw mut (*accel_globals.current_persistent_script).script
                            } else {
                                ::core::ptr::null_mut::<zend_script>()
                            },
                        );
                    }
                }
                let mut new_prop_info: *mut zend_property_info = zend_shared_alloc_get_xlat_entry(
                    (*hook).prop_info as *const ::core::ffi::c_void,
                )
                    as *mut zend_property_info;
                if php_zend_type_core::ptr_is_present(new_prop_info.is_null()) {
                    (*hook).prop_info = new_prop_info;
                }
                let ref mut fresh45 = *(*prop).hooks.offset(i as isize);
                *fresh45 = hook as *mut zend_function;
            }
            i = i.wrapping_add(1);
        }
    }
    zend_persist_type(&raw mut (*prop).type_0);
    return prop;
}
unsafe extern "C" fn zend_persist_class_constant(mut zv: *mut zval) {
    let mut orig_c: *mut zend_class_constant = (*zv).value.ptr as *mut zend_class_constant;
    let mut c: *mut zend_class_constant =
        zend_shared_alloc_get_xlat_entry(orig_c as *const ::core::ffi::c_void)
            as *mut zend_class_constant;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if php_zend_type_core::ptr_is_present(c.is_null()) {
        (*zv).value.ptr = c as *mut ::core::ffi::c_void;
        return;
    } else if php_zend_type_core::flags_any_set((*(*orig_c).ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
        && php_zend_type_core::flags_are_clear((*orig_c).value.u2.constant_flags, CONST_OWNED as uint32_t)
        || (*(*orig_c).ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
    {
        return;
    } else if !(*accel_globals.current_persistent_script).corrupted
        && php_zend_type_core::value_is_nonzero(zend_accel_in_shm((*zv).value.ptr) as ::core::ffi::c_int)
    {
        return;
    }
    (*zv).value.ptr = zend_shared_memdup_put(
        (*zv).value.ptr,
        ::core::mem::size_of::<zend_class_constant>() as size_t,
    );
    c = (*zv).value.ptr as *mut zend_class_constant;
    zend_persist_zval(&raw mut (*c).value);
    ce = zend_shared_alloc_get_xlat_entry((*c).ce as *const ::core::ffi::c_void)
        as *mut zend_class_entry;
    if php_zend_type_core::ptr_is_present(ce.is_null()) {
        (*c).ce = ce;
    }
    if php_zend_type_core::ptr_is_present((*c).doc_comment.is_null()) {
        if accel_globals.accel_directives.save_comments {
            let mut doc_comment: *mut zend_string =
                zend_shared_alloc_get_xlat_entry((*c).doc_comment as *const ::core::ffi::c_void)
                    as *mut zend_string;
            if php_zend_type_core::ptr_is_present(doc_comment.is_null()) {
                (*c).doc_comment = doc_comment;
            } else if !((*c).doc_comment as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*c).doc_comment as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*c).doc_comment as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*c).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*c).doc_comment = new_str;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*c).doc_comment as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*c).doc_comment).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*c).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*c).doc_comment = new_str;
                    zend_string_hash_val((*c).doc_comment as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*c).doc_comment).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*c).doc_comment).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*c).doc_comment).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*c).doc_comment).gc.u.type_info = flags;
                }
            }
        } else {
            let mut doc_comment_0: *mut zend_string =
                zend_shared_alloc_get_xlat_entry((*c).doc_comment as *const ::core::ffi::c_void)
                    as *mut zend_string;
            if php_zend_type_core::ptr_is_absent(doc_comment_0.is_null()) {
                zend_shared_alloc_register_xlat_entry(
                    (*c).doc_comment as *const ::core::ffi::c_void,
                    (*c).doc_comment as *const ::core::ffi::c_void,
                );
                zend_string_release_ex(
                    (*c).doc_comment as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            (*c).doc_comment = ::core::ptr::null_mut::<zend_string>();
        }
    }
    if php_zend_type_core::ptr_is_present((*c).attributes.is_null()) {
        (*c).attributes = zend_persist_attributes((*c).attributes);
    }
    zend_persist_type(&raw mut (*c).type_0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_persist_class_entry(
    mut orig_ce: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut ce: *mut zend_class_entry = orig_ce;
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        let mut new_ce: *mut zend_class_entry =
            zend_shared_alloc_get_xlat_entry(ce as *const ::core::ffi::c_void)
                as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_present(new_ce.is_null()) {
            return new_ce;
        }
        ce = zend_shared_memdup_put(
            ce as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<zend_class_entry>() as size_t,
        ) as *mut zend_class_entry;
        if !(*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            (*ce).ce_flags |= ZEND_ACC_IMMUTABLE as uint32_t;
            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
                && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CONSTANTS_UPDATED as uint32_t)
            {
                (*ce).mutable_data__ptr = zend_map_ptr_new() as *mut zend_class_mutable_data;
            } else {
                (*ce).mutable_data__ptr = ::core::ptr::null_mut::<zend_class_mutable_data>();
            }
        } else {
            (*ce).ce_flags |= ZEND_ACC_FILE_CACHED as uint32_t;
        }
        (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
        if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
            if zstr_has_ce_cache((*ce).name) {
                if 0 as ::core::ffi::c_int == 0
                    || ((zend_gc_refcount(&raw mut (*(*ce).name).gc).wrapping_sub(1 as uint32_t)
                        as usize)
                        .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                        < compiler_globals.map_ptr_last)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    let ref mut fresh21 = *((compiler_globals.map_ptr_base
                        as *mut ::core::ffi::c_char)
                        .offset(zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize)
                        as *mut *mut ::core::ffi::c_void
                        as *mut *mut zend_class_entry);
                    *fresh21 = ::core::ptr::null_mut::<zend_class_entry>();
                }
            }
            if !((*ce).name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*ce).name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry((*ce).name as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*ce).name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*ce).name = new_str;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*ce).name as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*ce).name).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*ce).name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*ce).name = new_str;
                    zend_string_hash_val((*ce).name as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*ce).name).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*ce).name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*ce).name).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*ce).name).gc.u.type_info = flags;
                }
            }
            if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t)
                && !(*accel_globals.current_persistent_script).corrupted
            {
                zend_accel_get_class_name_map_ptr((*ce).name);
            }
            if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null())
                && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
            {
                if !((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_0: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*ce).c2rust_unnamed.parent_name as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                        zend_string_release_ex(
                            (*ce).c2rust_unnamed.parent_name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*ce).c2rust_unnamed.parent_name = new_str_0;
                    } else {
                        new_str_0 = zend_shared_memdup_put(
                            (*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*ce).c2rust_unnamed.parent_name).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*ce).c2rust_unnamed.parent_name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*ce).c2rust_unnamed.parent_name = new_str_0;
                        zend_string_hash_val((*ce).c2rust_unnamed.parent_name as *mut zend_string);
                        zend_gc_set_refcount(
                            &raw mut (*(*ce).c2rust_unnamed.parent_name).gc,
                            2 as uint32_t,
                        );
                        let mut flags_0: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*ce).c2rust_unnamed.parent_name).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_0 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info = flags_0;
                    }
                }
            }
        }
        zend_hash_persist(&raw mut (*ce).function_table);
        let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p;
                if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_1: *mut zend_string =
                        zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                            as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_1.is_null()) {
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_1 as *mut zend_string;
                    } else {
                        new_str_1 = zend_shared_memdup_put(
                            (*p).key as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_1 as *mut zend_string;
                        zend_string_hash_val((*p).key as *mut zend_string);
                        zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                        let mut flags_1: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*p).key).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_1 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_1 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*p).key).gc.u.type_info = flags_1;
                    }
                }
                (*p).val.value.ptr =
                    zend_persist_class_method((*p).val.value.ptr as *mut zend_op_array, ce)
                        as *mut ::core::ffi::c_void;
            }
            _p = _p.offset(1);
        }
        (*ce).function_table.u.flags &=
            (HASH_FLAG_UNINITIALIZED | HASH_FLAG_STATIC_KEYS) as uint32_t;
        if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
            let mut i: ::core::ffi::c_int = 0;
            (*ce).default_properties_table = zend_shared_memdup_free(
                (*ce).default_properties_table as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*ce).default_properties_count as size_t),
            ) as *mut zval;
            i = 0 as ::core::ffi::c_int;
            while i < (*ce).default_properties_count {
                zend_persist_zval((*ce).default_properties_table.offset(i as isize) as *mut zval);
                i += 1;
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
            let mut i_0: ::core::ffi::c_int = 0;
            (*ce).default_static_members_table = zend_shared_memdup_free(
                (*ce).default_static_members_table as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*ce).default_static_members_count as size_t),
            ) as *mut zval;
            i_0 = 0 as ::core::ffi::c_int;
            while i_0 < (*ce).default_static_members_count {
                if zval_get_type(
                    (*ce).default_static_members_table.offset(i_0 as isize) as *mut zval
                ) as ::core::ffi::c_int
                    != IS_INDIRECT
                {
                    zend_persist_zval(
                        (*ce).default_static_members_table.offset(i_0 as isize) as *mut zval
                    );
                }
                i_0 += 1;
            }
            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
                if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                    (*ce).static_members_table__ptr = zend_map_ptr_new() as *mut zval;
                } else {
                    (*ce).static_members_table__ptr = ::core::ptr::null_mut::<zval>();
                }
            }
        }
        zend_hash_persist(&raw mut (*ce).constants_table);
        let mut __ht_0: *const HashTable = &raw mut (*ce).constants_table;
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
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p_0;
                if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_2: *mut zend_string =
                        zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                            as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_2.is_null()) {
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_2 as *mut zend_string;
                    } else {
                        new_str_2 = zend_shared_memdup_put(
                            (*p).key as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_2 as *mut zend_string;
                        zend_string_hash_val((*p).key as *mut zend_string);
                        zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                        let mut flags_2: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*p).key).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_2 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_2 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*p).key).gc.u.type_info = flags_2;
                    }
                }
                zend_persist_class_constant(&raw mut (*p).val);
            }
            _p_0 = _p_0.offset(1);
        }
        (*ce).constants_table.u.flags &=
            (HASH_FLAG_UNINITIALIZED | HASH_FLAG_STATIC_KEYS) as uint32_t;
        zend_hash_persist(&raw mut (*ce).properties_info);
        let mut __ht_1: *const HashTable = &raw mut (*ce).properties_info;
        let mut _p_1: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p_1;
                let mut prop: *mut zend_property_info =
                    (*p).val.value.ptr as *mut zend_property_info;
                if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_3: *mut zend_string =
                        zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                            as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_3.is_null()) {
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_3 as *mut zend_string;
                    } else {
                        new_str_3 = zend_shared_memdup_put(
                            (*p).key as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*p).key as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*p).key = new_str_3 as *mut zend_string;
                        zend_string_hash_val((*p).key as *mut zend_string);
                        zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                        let mut flags_3: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*p).key).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_3 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_3 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*p).key).gc.u.type_info = flags_3;
                    }
                }
                if (*prop).ce == orig_ce {
                    (*p).val.value.ptr =
                        zend_persist_property_info(prop) as *mut ::core::ffi::c_void;
                } else {
                    prop = zend_shared_alloc_get_xlat_entry(prop as *const ::core::ffi::c_void)
                        as *mut zend_property_info;
                    if php_zend_type_core::ptr_is_present(prop.is_null()) {
                        (*p).val.value.ptr = prop as *mut ::core::ffi::c_void;
                    }
                }
            }
            _p_1 = _p_1.offset(1);
        }
        (*ce).properties_info.u.flags &=
            (HASH_FLAG_UNINITIALIZED | HASH_FLAG_STATIC_KEYS) as uint32_t;
        if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
            let mut i_1: ::core::ffi::c_int = 0;
            let mut size: size_t = (::core::mem::size_of::<*mut zend_property_info>() as size_t)
                .wrapping_mul((*ce).default_properties_count as size_t);
            (*ce).properties_info_table = zend_shared_memdup(
                (*ce).properties_info_table as *mut ::core::ffi::c_void,
                size,
            ) as *mut *mut _zend_property_info;
            i_1 = 0 as ::core::ffi::c_int;
            while i_1 < (*ce).default_properties_count {
                if !(*(*ce).properties_info_table.offset(i_1 as isize)).is_null() {
                    let mut prop_info: *mut zend_property_info = zend_shared_alloc_get_xlat_entry(
                        *(*ce).properties_info_table.offset(i_1 as isize)
                            as *const ::core::ffi::c_void,
                    )
                        as *mut zend_property_info;
                    if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                        let ref mut fresh22 = *(*ce).properties_info_table.offset(i_1 as isize);
                        *fresh22 = prop_info as *mut _zend_property_info;
                    }
                }
                i_1 += 1;
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
            (*ce).iterator_funcs_ptr = zend_shared_memdup(
                (*ce).iterator_funcs_ptr as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<zend_class_iterator_funcs>() as size_t,
            ) as *mut zend_class_iterator_funcs;
        }
        if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
            (*ce).arrayaccess_funcs_ptr = zend_shared_memdup(
                (*ce).arrayaccess_funcs_ptr as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<zend_class_arrayaccess_funcs>() as size_t,
            ) as *mut zend_class_arrayaccess_funcs;
        }
        if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
            return ce;
        }
        (*ce).ce_flags |= ZEND_ACC_CACHED as uint32_t;
        if php_zend_type_core::ptr_is_present((*ce).info.user.filename.is_null()) {
            let mut new_str_4: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                (*ce).info.user.filename as *const ::core::ffi::c_void,
            ) as *mut zend_string;
            if php_zend_type_core::ptr_is_present(new_str_4.is_null()) {
                zend_string_release_ex(
                    (*ce).info.user.filename as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                (*ce).info.user.filename = new_str_4;
            } else {
                new_str_4 = zend_shared_memdup_put(
                    (*ce).info.user.filename as *mut ::core::ffi::c_void,
                    (_ZSTR_HEADER_SIZE as size_t)
                        .wrapping_add((*(*ce).info.user.filename).len)
                        .wrapping_add(1 as size_t),
                ) as *mut zend_string;
                zend_string_release_ex(
                    (*ce).info.user.filename as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                (*ce).info.user.filename = new_str_4;
                zend_string_hash_val((*ce).info.user.filename as *mut zend_string);
                zend_gc_set_refcount(&raw mut (*(*ce).info.user.filename).gc, 2 as uint32_t);
                let mut flags_4: uint32_t = (GC_STRING
                    | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*ce).info.user.filename).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                    {
                        IS_STR_VALID_UTF8
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t;
                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                        && (*accel_globals.current_persistent_script).corrupted
                            as ::core::ffi::c_int
                            != 0
                {
                    (*(*ce).info.user.filename).gc.u.type_info =
                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    flags_4 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    flags_4 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*(*ce).info.user.filename).gc.u.type_info = flags_4;
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).doc_comment.is_null()) {
            if accel_globals.accel_directives.save_comments {
                if !((*ce).doc_comment as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*ce).doc_comment as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_5: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*ce).doc_comment as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_5.is_null()) {
                        zend_string_release_ex(
                            (*ce).doc_comment as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*ce).doc_comment = new_str_5;
                    } else {
                        new_str_5 = zend_shared_memdup_put(
                            (*ce).doc_comment as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*ce).doc_comment).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*ce).doc_comment as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        (*ce).doc_comment = new_str_5;
                        zend_string_hash_val((*ce).doc_comment as *mut zend_string);
                        zend_gc_set_refcount(&raw mut (*(*ce).doc_comment).gc, 2 as uint32_t);
                        let mut flags_5: uint32_t = (GC_STRING
                            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*ce).doc_comment).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*ce).doc_comment).gc.u.type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_5 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_5 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*ce).doc_comment).gc.u.type_info = flags_5;
                    }
                }
            } else {
                if zend_shared_alloc_get_xlat_entry((*ce).doc_comment as *const ::core::ffi::c_void)
                    .is_null()
                {
                    zend_shared_alloc_register_xlat_entry(
                        (*ce).doc_comment as *const ::core::ffi::c_void,
                        (*ce).doc_comment as *const ::core::ffi::c_void,
                    );
                    zend_string_release_ex(
                        (*ce).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                (*ce).doc_comment = ::core::ptr::null_mut::<zend_string>();
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
            (*ce).attributes = zend_persist_attributes((*ce).attributes);
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            let mut i_2: uint32_t = 0 as uint32_t;
            i_2 = 0 as uint32_t;
            while i_2 < (*ce).num_interfaces {
                if !((*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                    as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                        as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_6: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                            as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_6.is_null()) {
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh23 =
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name;
                        *fresh23 = new_str_6;
                    } else {
                        new_str_6 = zend_shared_memdup_put(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                                as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add(
                                    (*(*(*ce)
                                        .c2rust_unnamed_1
                                        .interface_names
                                        .offset(i_2 as isize))
                                    .name)
                                        .len,
                                )
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh24 =
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name;
                        *fresh24 = new_str_6;
                        zend_string_hash_val(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name
                                as *mut zend_string,
                        );
                        zend_gc_set_refcount(
                            &raw mut (*(*(*ce)
                                .c2rust_unnamed_1
                                .interface_names
                                .offset(i_2 as isize))
                            .name)
                                .gc,
                            2 as uint32_t,
                        );
                        let mut flags_6: uint32_t = (GC_STRING
                            | (if zval_gc_flags(
                                (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize))
                                    .name)
                                    .gc
                                    .u
                                    .type_info,
                            ) & IS_STR_VALID_UTF8 as uint32_t != 0
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize))
                                .name)
                                .gc
                                .u
                                .type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_6 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_6 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).name)
                            .gc
                            .u
                            .type_info = flags_6;
                    }
                }
                if !((*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                    as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                        as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_7: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                            as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_7.is_null()) {
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh25 =
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name;
                        *fresh25 = new_str_7;
                    } else {
                        new_str_7 = zend_shared_memdup_put(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                                as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add(
                                    (*(*(*ce)
                                        .c2rust_unnamed_1
                                        .interface_names
                                        .offset(i_2 as isize))
                                    .lc_name)
                                        .len,
                                )
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh26 =
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name;
                        *fresh26 = new_str_7;
                        zend_string_hash_val(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name
                                as *mut zend_string,
                        );
                        zend_gc_set_refcount(
                            &raw mut (*(*(*ce)
                                .c2rust_unnamed_1
                                .interface_names
                                .offset(i_2 as isize))
                            .lc_name)
                                .gc,
                            2 as uint32_t,
                        );
                        let mut flags_7: uint32_t = (GC_STRING
                            | (if zval_gc_flags(
                                (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize))
                                    .lc_name)
                                    .gc
                                    .u
                                    .type_info,
                            ) & IS_STR_VALID_UTF8 as uint32_t != 0
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize))
                                .lc_name)
                                .gc
                                .u
                                .type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_7 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_7 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_2 as isize)).lc_name)
                            .gc
                            .u
                            .type_info = flags_7;
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            (*ce).c2rust_unnamed_1.interface_names = zend_shared_memdup_free(
                (*ce).c2rust_unnamed_1.interface_names as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zend_class_name>() as size_t)
                    .wrapping_mul((*ce).num_interfaces as size_t),
            ) as *mut zend_class_name;
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_traits) {
            let mut i_3: uint32_t = 0 as uint32_t;
            i_3 = 0 as uint32_t;
            while i_3 < (*ce).num_traits {
                if !((*(*ce).trait_names.offset(i_3 as isize)).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).trait_names.offset(i_3 as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_8: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*(*ce).trait_names.offset(i_3 as isize)).name
                            as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_8.is_null()) {
                        zend_string_release_ex(
                            (*(*ce).trait_names.offset(i_3 as isize)).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh27 = (*(*ce).trait_names.offset(i_3 as isize)).name;
                        *fresh27 = new_str_8;
                    } else {
                        new_str_8 = zend_shared_memdup_put(
                            (*(*ce).trait_names.offset(i_3 as isize)).name
                                as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add((*(*(*ce).trait_names.offset(i_3 as isize)).name).len)
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*(*ce).trait_names.offset(i_3 as isize)).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh28 = (*(*ce).trait_names.offset(i_3 as isize)).name;
                        *fresh28 = new_str_8;
                        zend_string_hash_val(
                            (*(*ce).trait_names.offset(i_3 as isize)).name as *mut zend_string,
                        );
                        zend_gc_set_refcount(
                            &raw mut (*(*(*ce).trait_names.offset(i_3 as isize)).name).gc,
                            2 as uint32_t,
                        );
                        let mut flags_8: uint32_t = (GC_STRING
                            | (if zval_gc_flags(
                                (*(*(*ce).trait_names.offset(i_3 as isize)).name)
                                    .gc
                                    .u
                                    .type_info,
                            ) & IS_STR_VALID_UTF8 as uint32_t != 0
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*(*ce).trait_names.offset(i_3 as isize)).name)
                                .gc
                                .u
                                .type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_8 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_8 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*(*ce).trait_names.offset(i_3 as isize)).name)
                            .gc
                            .u
                            .type_info = flags_8;
                    }
                }
                if !((*(*ce).trait_names.offset(i_3 as isize)).lc_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).trait_names.offset(i_3 as isize)).lc_name
                        as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut new_str_9: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                        (*(*ce).trait_names.offset(i_3 as isize)).lc_name
                            as *const ::core::ffi::c_void,
                    ) as *mut zend_string;
                    if php_zend_type_core::ptr_is_present(new_str_9.is_null()) {
                        zend_string_release_ex(
                            (*(*ce).trait_names.offset(i_3 as isize)).lc_name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh29 = (*(*ce).trait_names.offset(i_3 as isize)).lc_name;
                        *fresh29 = new_str_9;
                    } else {
                        new_str_9 = zend_shared_memdup_put(
                            (*(*ce).trait_names.offset(i_3 as isize)).lc_name
                                as *mut ::core::ffi::c_void,
                            (_ZSTR_HEADER_SIZE as size_t)
                                .wrapping_add(
                                    (*(*(*ce).trait_names.offset(i_3 as isize)).lc_name).len,
                                )
                                .wrapping_add(1 as size_t),
                        ) as *mut zend_string;
                        zend_string_release_ex(
                            (*(*ce).trait_names.offset(i_3 as isize)).lc_name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        let ref mut fresh30 = (*(*ce).trait_names.offset(i_3 as isize)).lc_name;
                        *fresh30 = new_str_9;
                        zend_string_hash_val(
                            (*(*ce).trait_names.offset(i_3 as isize)).lc_name as *mut zend_string,
                        );
                        zend_gc_set_refcount(
                            &raw mut (*(*(*ce).trait_names.offset(i_3 as isize)).lc_name).gc,
                            2 as uint32_t,
                        );
                        let mut flags_9: uint32_t = (GC_STRING
                            | (if zval_gc_flags(
                                (*(*(*ce).trait_names.offset(i_3 as isize)).lc_name)
                                    .gc
                                    .u
                                    .type_info,
                            ) & IS_STR_VALID_UTF8 as uint32_t != 0
                            {
                                IS_STR_VALID_UTF8
                            } else {
                                0 as ::core::ffi::c_int
                            })) as uint32_t;
                        if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                            || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                && (*accel_globals.current_persistent_script).corrupted
                                    as ::core::ffi::c_int
                                    != 0
                        {
                            (*(*(*ce).trait_names.offset(i_3 as isize)).lc_name)
                                .gc
                                .u
                                .type_info =
                                (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            flags_9 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            flags_9 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        (*(*(*ce).trait_names.offset(i_3 as isize)).lc_name)
                            .gc
                            .u
                            .type_info = flags_9;
                    }
                }
                i_3 = i_3.wrapping_add(1);
            }
            (*ce).trait_names = zend_shared_memdup_free(
                (*ce).trait_names as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zend_class_name>() as size_t)
                    .wrapping_mul((*ce).num_traits as size_t),
            ) as *mut zend_class_name;
            i_3 = 0 as uint32_t;
            if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
                while !(*(*ce).trait_aliases.offset(i_3 as isize)).is_null() {
                    if !(**(*ce).trait_aliases.offset(i_3 as isize))
                        .trait_method
                        .method_name
                        .is_null()
                    {
                        if !((**(*ce).trait_aliases.offset(i_3 as isize))
                            .trait_method
                            .method_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_3 as isize))
                                .trait_method
                                .method_name
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut new_str_10: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                                (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .method_name
                                    as *const ::core::ffi::c_void,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_present(new_str_10.is_null()) {
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh31 = (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .method_name;
                                *fresh31 = new_str_10;
                            } else {
                                new_str_10 = zend_shared_memdup_put(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut ::core::ffi::c_void,
                                    (_ZSTR_HEADER_SIZE as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                                .trait_method
                                                .method_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as *mut zend_string;
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh32 = (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .method_name;
                                *fresh32 = new_str_10;
                                zend_string_hash_val(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut zend_string,
                                );
                                zend_gc_set_refcount(
                                    &raw mut (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name)
                                        .gc,
                                    2 as uint32_t,
                                );
                                let mut flags_10: uint32_t = (GC_STRING
                                    | (if zval_gc_flags(
                                        (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                            .trait_method
                                            .method_name)
                                            .gc
                                            .u
                                            .type_info,
                                    ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                    {
                                        IS_STR_VALID_UTF8
                                    } else {
                                        0 as ::core::ffi::c_int
                                    }))
                                    as uint32_t;
                                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                        && (*accel_globals.current_persistent_script).corrupted
                                            as ::core::ffi::c_int
                                            != 0
                                {
                                    (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .method_name)
                                        .gc
                                        .u
                                        .type_info =
                                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                    flags_10 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                } else {
                                    flags_10 |= ((IS_STR_INTERNED | IS_STR_PERMANENT)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                                (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .method_name)
                                    .gc
                                    .u
                                    .type_info = flags_10;
                            }
                        }
                    }
                    if !(**(*ce).trait_aliases.offset(i_3 as isize))
                        .trait_method
                        .class_name
                        .is_null()
                    {
                        if !((**(*ce).trait_aliases.offset(i_3 as isize))
                            .trait_method
                            .class_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_3 as isize))
                                .trait_method
                                .class_name
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut new_str_11: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                                (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .class_name
                                    as *const ::core::ffi::c_void,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_present(new_str_11.is_null()) {
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh33 = (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .class_name;
                                *fresh33 = new_str_11;
                            } else {
                                new_str_11 = zend_shared_memdup_put(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut ::core::ffi::c_void,
                                    (_ZSTR_HEADER_SIZE as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                                .trait_method
                                                .class_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as *mut zend_string;
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh34 = (**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .class_name;
                                *fresh34 = new_str_11;
                                zend_string_hash_val(
                                    (**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut zend_string,
                                );
                                zend_gc_set_refcount(
                                    &raw mut (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name)
                                        .gc,
                                    2 as uint32_t,
                                );
                                let mut flags_11: uint32_t = (GC_STRING
                                    | (if zval_gc_flags(
                                        (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                            .trait_method
                                            .class_name)
                                            .gc
                                            .u
                                            .type_info,
                                    ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                    {
                                        IS_STR_VALID_UTF8
                                    } else {
                                        0 as ::core::ffi::c_int
                                    }))
                                    as uint32_t;
                                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                        && (*accel_globals.current_persistent_script).corrupted
                                            as ::core::ffi::c_int
                                            != 0
                                {
                                    (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                        .trait_method
                                        .class_name)
                                        .gc
                                        .u
                                        .type_info =
                                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                    flags_11 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                } else {
                                    flags_11 |= ((IS_STR_INTERNED | IS_STR_PERMANENT)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                                (*(**(*ce).trait_aliases.offset(i_3 as isize))
                                    .trait_method
                                    .class_name)
                                    .gc
                                    .u
                                    .type_info = flags_11;
                            }
                        }
                    }
                    if !(**(*ce).trait_aliases.offset(i_3 as isize)).alias.is_null() {
                        if !((**(*ce).trait_aliases.offset(i_3 as isize)).alias
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut new_str_12: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                                (**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                    as *const ::core::ffi::c_void,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_present(new_str_12.is_null()) {
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh35 =
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias;
                                *fresh35 = new_str_12;
                            } else {
                                new_str_12 = zend_shared_memdup_put(
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                        as *mut ::core::ffi::c_void,
                                    (_ZSTR_HEADER_SIZE as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_3 as isize)).alias)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as *mut zend_string;
                                zend_string_release_ex(
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh36 =
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias;
                                *fresh36 = new_str_12;
                                zend_string_hash_val(
                                    (**(*ce).trait_aliases.offset(i_3 as isize)).alias
                                        as *mut zend_string,
                                );
                                zend_gc_set_refcount(
                                    &raw mut (*(**(*ce).trait_aliases.offset(i_3 as isize)).alias)
                                        .gc,
                                    2 as uint32_t,
                                );
                                let mut flags_12: uint32_t = (GC_STRING
                                    | (if zval_gc_flags(
                                        (*(**(*ce).trait_aliases.offset(i_3 as isize)).alias)
                                            .gc
                                            .u
                                            .type_info,
                                    ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                    {
                                        IS_STR_VALID_UTF8
                                    } else {
                                        0 as ::core::ffi::c_int
                                    }))
                                    as uint32_t;
                                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                        && (*accel_globals.current_persistent_script).corrupted
                                            as ::core::ffi::c_int
                                            != 0
                                {
                                    (*(**(*ce).trait_aliases.offset(i_3 as isize)).alias)
                                        .gc
                                        .u
                                        .type_info =
                                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                    flags_12 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                } else {
                                    flags_12 |= ((IS_STR_INTERNED | IS_STR_PERMANENT)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                                (*(**(*ce).trait_aliases.offset(i_3 as isize)).alias)
                                    .gc
                                    .u
                                    .type_info = flags_12;
                            }
                        }
                    }
                    let ref mut fresh37 = *(*ce).trait_aliases.offset(i_3 as isize);
                    *fresh37 = zend_shared_memdup_free(
                        *(*ce).trait_aliases.offset(i_3 as isize) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_trait_alias>() as size_t,
                    ) as *mut zend_trait_alias;
                    i_3 = i_3.wrapping_add(1);
                }
                (*ce).trait_aliases = zend_shared_memdup_free(
                    (*ce).trait_aliases as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<*mut zend_trait_alias>() as size_t)
                        .wrapping_mul(i_3.wrapping_add(1 as uint32_t) as size_t),
                ) as *mut *mut zend_trait_alias;
            }
            if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
                let mut j: uint32_t = 0;
                i_3 = 0 as uint32_t;
                while !(*(*ce).trait_precedences.offset(i_3 as isize)).is_null() {
                    if !((**(*ce).trait_precedences.offset(i_3 as isize))
                        .trait_method
                        .method_name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((**(*ce).trait_precedences.offset(i_3 as isize))
                            .trait_method
                            .method_name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut new_str_13: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                            (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .method_name
                                as *const ::core::ffi::c_void,
                        )
                            as *mut zend_string;
                        if php_zend_type_core::ptr_is_present(new_str_13.is_null()) {
                            zend_string_release_ex(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name
                                    as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh38 = (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .method_name;
                            *fresh38 = new_str_13;
                        } else {
                            new_str_13 = zend_shared_memdup_put(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name
                                    as *mut ::core::ffi::c_void,
                                (_ZSTR_HEADER_SIZE as size_t)
                                    .wrapping_add(
                                        (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                            .trait_method
                                            .method_name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as *mut zend_string;
                            zend_string_release_ex(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name
                                    as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh39 = (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .method_name;
                            *fresh39 = new_str_13;
                            zend_string_hash_val(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name
                                    as *mut zend_string,
                            );
                            zend_gc_set_refcount(
                                &raw mut (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name)
                                    .gc,
                                2 as uint32_t,
                            );
                            let mut flags_13: uint32_t = (GC_STRING
                                | (if zval_gc_flags(
                                    (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                        .trait_method
                                        .method_name)
                                        .gc
                                        .u
                                        .type_info,
                                ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                {
                                    IS_STR_VALID_UTF8
                                } else {
                                    0 as ::core::ffi::c_int
                                }))
                                as uint32_t;
                            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                    && (*accel_globals.current_persistent_script).corrupted
                                        as ::core::ffi::c_int
                                        != 0
                            {
                                (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .method_name)
                                    .gc
                                    .u
                                    .type_info =
                                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                flags_13 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            } else {
                                flags_13 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            }
                            (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .method_name)
                                .gc
                                .u
                                .type_info = flags_13;
                        }
                    }
                    if !((**(*ce).trait_precedences.offset(i_3 as isize))
                        .trait_method
                        .class_name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((**(*ce).trait_precedences.offset(i_3 as isize))
                            .trait_method
                            .class_name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut new_str_14: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                            (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .class_name
                                as *const ::core::ffi::c_void,
                        )
                            as *mut zend_string;
                        if php_zend_type_core::ptr_is_present(new_str_14.is_null()) {
                            zend_string_release_ex(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh40 = (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .class_name;
                            *fresh40 = new_str_14;
                        } else {
                            new_str_14 = zend_shared_memdup_put(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name
                                    as *mut ::core::ffi::c_void,
                                (_ZSTR_HEADER_SIZE as size_t)
                                    .wrapping_add(
                                        (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                            .trait_method
                                            .class_name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as *mut zend_string;
                            zend_string_release_ex(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                            let ref mut fresh41 = (**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .class_name;
                            *fresh41 = new_str_14;
                            zend_string_hash_val(
                                (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name as *mut zend_string,
                            );
                            zend_gc_set_refcount(
                                &raw mut (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name)
                                    .gc,
                                2 as uint32_t,
                            );
                            let mut flags_14: uint32_t = (GC_STRING
                                | (if zval_gc_flags(
                                    (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                        .trait_method
                                        .class_name)
                                        .gc
                                        .u
                                        .type_info,
                                ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                {
                                    IS_STR_VALID_UTF8
                                } else {
                                    0 as ::core::ffi::c_int
                                }))
                                as uint32_t;
                            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                    && (*accel_globals.current_persistent_script).corrupted
                                        as ::core::ffi::c_int
                                        != 0
                            {
                                (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                    .trait_method
                                    .class_name)
                                    .gc
                                    .u
                                    .type_info =
                                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                flags_14 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                            } else {
                                flags_14 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            }
                            (*(**(*ce).trait_precedences.offset(i_3 as isize))
                                .trait_method
                                .class_name)
                                .gc
                                .u
                                .type_info = flags_14;
                        }
                    }
                    j = 0 as uint32_t;
                    while j < (**(*ce).trait_precedences.offset(i_3 as isize)).num_excludes {
                        if !(*(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                            .exclude_class_names
                            as *mut *mut zend_string)
                            .offset(j as isize)
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && (*(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                .exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut new_str_15: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                                *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize)
                                    as *const ::core::ffi::c_void,
                            )
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_present(new_str_15.is_null()) {
                                zend_string_release_ex(
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize)
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh42 =
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize);
                                *fresh42 = new_str_15;
                            } else {
                                new_str_15 = zend_shared_memdup_put(
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_void,
                                    (_ZSTR_HEADER_SIZE as size_t)
                                        .wrapping_add(
                                            (**(&raw mut (**(*ce)
                                                .trait_precedences
                                                .offset(i_3 as isize))
                                            .exclude_class_names
                                                as *mut *mut zend_string)
                                                .offset(j as isize))
                                            .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as *mut zend_string;
                                zend_string_release_ex(
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize)
                                        as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                let ref mut fresh43 =
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize);
                                *fresh43 = new_str_15;
                                zend_string_hash_val(
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize)
                                        as *mut zend_string,
                                );
                                zend_gc_set_refcount(
                                    &raw mut (**(&raw mut (**(*ce)
                                        .trait_precedences
                                        .offset(i_3 as isize))
                                    .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize))
                                    .gc,
                                    2 as uint32_t,
                                );
                                let mut flags_15: uint32_t = (GC_STRING
                                    | (if zval_gc_flags(
                                        (**(&raw mut (**(*ce)
                                            .trait_precedences
                                            .offset(i_3 as isize))
                                        .exclude_class_names
                                            as *mut *mut zend_string)
                                            .offset(j as isize))
                                        .gc
                                        .u
                                        .type_info,
                                    ) & IS_STR_VALID_UTF8 as uint32_t != 0
                                    {
                                        IS_STR_VALID_UTF8
                                    } else {
                                        0 as ::core::ffi::c_int
                                    }))
                                    as uint32_t;
                                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                                        && (*accel_globals.current_persistent_script).corrupted
                                            as ::core::ffi::c_int
                                            != 0
                                {
                                    (**(&raw mut (**(*ce)
                                        .trait_precedences
                                        .offset(i_3 as isize))
                                        .exclude_class_names as *mut *mut zend_string)
                                        .offset(j as isize))
                                        .gc
                                        .u
                                        .type_info = (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                    flags_15 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                                } else {
                                    flags_15 |= ((IS_STR_INTERNED | IS_STR_PERMANENT)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                                (**(&raw mut (**(*ce).trait_precedences.offset(i_3 as isize))
                                    .exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize))
                                .gc
                                .u
                                .type_info = flags_15;
                            }
                        }
                        j = j.wrapping_add(1);
                    }
                    let ref mut fresh44 = *(*ce).trait_precedences.offset(i_3 as isize);
                    *fresh44 = zend_shared_memdup_free(
                        *(*ce).trait_precedences.offset(i_3 as isize) as *mut ::core::ffi::c_void,
                        (::core::mem::size_of::<zend_trait_precedence>() as size_t).wrapping_add(
                            ((**(*ce).trait_precedences.offset(i_3 as isize))
                                .num_excludes
                                .wrapping_sub(1 as uint32_t)
                                as size_t)
                                .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as size_t),
                        ),
                    ) as *mut zend_trait_precedence;
                    i_3 = i_3.wrapping_add(1);
                }
                (*ce).trait_precedences = zend_shared_memdup_free(
                    (*ce).trait_precedences as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<*mut zend_trait_precedence>() as size_t)
                        .wrapping_mul(i_3.wrapping_add(1 as uint32_t) as size_t),
                ) as *mut *mut zend_trait_precedence;
            }
        }
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_parent_ce(mut ce: *mut zend_class_entry) {
    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
        if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
            let mut i: ::core::ffi::c_int = 0;
            let mut end: ::core::ffi::c_int = 0;
            let mut parent: *mut zend_class_entry =
                (*ce).c2rust_unnamed.parent as *mut zend_class_entry;
            if (*parent).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                let mut p: *mut zend_class_entry =
                    zend_shared_alloc_get_xlat_entry(parent as *const ::core::ffi::c_void)
                        as *mut zend_class_entry;
                if php_zend_type_core::ptr_is_present(p.is_null()) {
                    parent = p;
                    (*ce).c2rust_unnamed.parent = parent as *mut zend_class_entry;
                }
            }
            i = (*parent).default_static_members_count - 1 as ::core::ffi::c_int;
            while php_zend_type_core::ptr_is_present(parent.is_null()) && php_zend_type_core::ptr_is_present((*parent).default_static_members_table.is_null()) {
                end = if php_zend_type_core::ptr_is_present((*parent).c2rust_unnamed.parent.is_null()) {
                    (*(*parent).c2rust_unnamed.parent).default_static_members_count
                } else {
                    0 as ::core::ffi::c_int
                };
                while i >= end {
                    let mut p_0: *mut zval =
                        (*ce).default_static_members_table.offset(i as isize) as *mut zval;
                    if zval_get_type(p_0) as ::core::ffi::c_int == IS_INDIRECT {
                        (*p_0).value.zv =
                            (*parent).default_static_members_table.offset(i as isize) as *mut zval;
                        (*p_0).u1.type_info = IS_INDIRECT as uint32_t;
                    }
                    i -= 1;
                }
                parent = (*parent).c2rust_unnamed.parent as *mut zend_class_entry;
            }
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) {
            let mut i_0: uint32_t = 0 as uint32_t;
            (*ce).c2rust_unnamed_1.interfaces = zend_shared_memdup_free(
                (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                    .wrapping_mul((*ce).num_interfaces as size_t),
            ) as *mut *mut zend_class_entry;
            i_0 = 0 as uint32_t;
            while i_0 < (*ce).num_interfaces {
                if (**(*ce).c2rust_unnamed_1.interfaces.offset(i_0 as isize)).type_0
                    as ::core::ffi::c_int
                    == ZEND_USER_CLASS
                {
                    let mut tmp: *mut zend_class_entry = zend_shared_alloc_get_xlat_entry(
                        *(*ce).c2rust_unnamed_1.interfaces.offset(i_0 as isize)
                            as *const ::core::ffi::c_void,
                    )
                        as *mut zend_class_entry;
                    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                        let ref mut fresh20 =
                            *(*ce).c2rust_unnamed_1.interfaces.offset(i_0 as isize);
                        *fresh20 = tmp as *mut zend_class_entry;
                    }
                }
                i_0 = i_0.wrapping_add(1);
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
            memset(
                (*ce).iterator_funcs_ptr as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<zend_class_iterator_funcs>() as size_t,
            );
            if zend_class_implements_interface(ce, zend_ce_aggregate) {
                (*(*ce).iterator_funcs_ptr).zf_new_iterator = zend_hash_str_find_ptr(
                    &raw mut (*ce).function_table,
                    b"getiterator\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                    as *mut zend_function;
            }
            if zend_class_implements_interface(ce, zend_ce_iterator) {
                (*(*ce).iterator_funcs_ptr).zf_rewind = zend_hash_str_find_ptr(
                    &raw mut (*ce).function_table,
                    b"rewind\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                (*(*ce).iterator_funcs_ptr).zf_valid = zend_hash_str_find_ptr(
                    &raw mut (*ce).function_table,
                    b"valid\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                (*(*ce).iterator_funcs_ptr).zf_key = zend_hash_find_ptr(
                    &raw mut (*ce).function_table,
                    *zend_known_strings.offset(ZEND_STR_KEY as ::core::ffi::c_int as isize),
                ) as *mut zend_function;
                (*(*ce).iterator_funcs_ptr).zf_current = zend_hash_str_find_ptr(
                    &raw mut (*ce).function_table,
                    b"current\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                (*(*ce).iterator_funcs_ptr).zf_next = zend_hash_str_find_ptr(
                    &raw mut (*ce).function_table,
                    b"next\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetget = zend_hash_str_find_ptr(
                &raw mut (*ce).function_table,
                b"offsetget\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetexists = zend_hash_str_find_ptr(
                &raw mut (*ce).function_table,
                b"offsetexists\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetset = zend_hash_str_find_ptr(
                &raw mut (*ce).function_table,
                b"offsetset\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetunset = zend_hash_str_find_ptr(
                &raw mut (*ce).function_table,
                b"offsetunset\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).constructor.is_null()) {
        let mut tmp_0: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).constructor as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_0.is_null()) {
            (*ce).constructor = tmp_0 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).destructor.is_null()) {
        let mut tmp_1: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).destructor as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_1.is_null()) {
            (*ce).destructor = tmp_1 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).clone.is_null()) {
        let mut tmp_2: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).clone as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_2.is_null()) {
            (*ce).clone = tmp_2 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__get.is_null()) {
        let mut tmp_3: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__get as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_3.is_null()) {
            (*ce).__get = tmp_3 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__set.is_null()) {
        let mut tmp_4: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__set as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
            (*ce).__set = tmp_4 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__call.is_null()) {
        let mut tmp_5: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__call as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_5.is_null()) {
            (*ce).__call = tmp_5 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__serialize.is_null()) {
        let mut tmp_6: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__serialize as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_6.is_null()) {
            (*ce).__serialize = tmp_6 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__unserialize.is_null()) {
        let mut tmp_7: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__unserialize as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_7.is_null()) {
            (*ce).__unserialize = tmp_7 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__isset.is_null()) {
        let mut tmp_8: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__isset as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_8.is_null()) {
            (*ce).__isset = tmp_8 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__unset.is_null()) {
        let mut tmp_9: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__unset as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_9.is_null()) {
            (*ce).__unset = tmp_9 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__tostring.is_null()) {
        let mut tmp_10: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__tostring as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_10.is_null()) {
            (*ce).__tostring = tmp_10 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__callstatic.is_null()) {
        let mut tmp_11: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__callstatic as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_11.is_null()) {
            (*ce).__callstatic = tmp_11 as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).__debugInfo.is_null()) {
        let mut tmp_12: *mut zend_function =
            zend_shared_alloc_get_xlat_entry((*ce).__debugInfo as *const ::core::ffi::c_void)
                as *mut zend_function;
        if php_zend_type_core::ptr_is_present(tmp_12.is_null()) {
            (*ce).__debugInfo = tmp_12 as *mut zend_function;
        }
    }
}
unsafe extern "C" fn zend_accel_persist_jit_op_array(
    mut op_array: *mut zend_op_array,
    mut ce: *mut zend_class_entry,
) {
    if (*op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        if (*op_array).scope == ce
            && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
            && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
        {
            zend_jit_op_array(
                op_array,
                if php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null()) {
                    &raw mut (*accel_globals.current_persistent_script).script
                } else {
                    ::core::ptr::null_mut::<zend_script>()
                },
            );
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*op_array).num_dynamic_func_defs {
                zend_jit_op_array(
                    *(*op_array).dynamic_func_defs.offset(i as isize),
                    if php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null()) {
                        &raw mut (*accel_globals.current_persistent_script).script
                    } else {
                        ::core::ptr::null_mut::<zend_script>()
                    },
                );
                i = i.wrapping_add(1);
            }
        }
    }
}
unsafe extern "C" fn zend_accel_persist_link_func_info(
    mut op_array: *mut zend_op_array,
    mut ce: *mut zend_class_entry,
) {
    if (*op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
    {
        if ((*op_array).scope != ce || php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t))
            && (jit_globals.trigger as ::core::ffi::c_int == ZEND_JIT_ON_FIRST_EXEC
                || jit_globals.trigger as ::core::ffi::c_int == ZEND_JIT_ON_PROF_REQUEST
                || jit_globals.trigger as ::core::ffi::c_int == ZEND_JIT_ON_HOT_COUNTERS
                || jit_globals.trigger as ::core::ffi::c_int == ZEND_JIT_ON_HOT_TRACE)
        {
            let mut jit_extension: *mut ::core::ffi::c_void =
                zend_shared_alloc_get_xlat_entry((*op_array).opcodes as *const ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(jit_extension.is_null()) {
                let mut pinfo: *mut *mut zend_func_info = (&raw mut (*op_array).reserved
                    as *mut *mut ::core::ffi::c_void)
                    .offset(zend_func_info_rid as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_func_info;
                *pinfo = jit_extension as *mut zend_func_info;
            }
        }
    }
}
unsafe extern "C" fn zend_accel_persist_class_table(mut class_table: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut orig_jit_on: bool = jit_globals.on;
    jit_globals.on = 0 as ::core::ffi::c_int != 0;
    zend_hash_persist(class_table);
    let mut __ht: *const HashTable = class_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            if !((*p).key as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*p).key as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*p).key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*p).key = new_str as *mut zend_string;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*p).key as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*p).key).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*p).key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*p).key = new_str as *mut zend_string;
                    zend_string_hash_val((*p).key as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                    let mut flags: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*p).key).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*p).key).gc.u.type_info = flags;
                }
            }
            (*p).val.value.ce = zend_persist_class_entry((*p).val.value.ce as *mut zend_class_entry)
                as *mut zend_class_entry;
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = class_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_0;
            if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int != 14 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                ce = (*p).val.value.ptr as *mut zend_class_entry;
                zend_update_parent_ce(ce);
            }
        }
        _p_0 = _p_0.offset(1);
    }
    jit_globals.on = orig_jit_on;
    if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int)
        && jit_globals.opt_level as ::core::ffi::c_int <= ZEND_JIT_LEVEL_OPT_FUNCS
        && !(*accel_globals.current_persistent_script).corrupted
    {
        let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
        let mut prop: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut __ht_1: *const HashTable = class_table;
        let mut _p_1: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p_1;
                if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                    != 14 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    ce = (*p).val.value.ptr as *mut zend_class_entry;
                    let mut __ht_2: *const HashTable = &raw mut (*ce).function_table;
                    let mut _p_2: *mut Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_2: *const Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_2).nNumUsed as isize);
                    while _p_2 != _end_2 as *mut Bucket {
                        let mut _z_2: *mut zval = &raw mut (*_p_2).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_2 = (*_z_2).value.zv as *mut zval;
                        }
                        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            op_array = (*_z_2).value.ptr as *mut zend_op_array;
                            zend_accel_persist_jit_op_array(op_array, ce);
                        }
                        _p_2 = _p_2.offset(1);
                    }
                    if php_zend_type_core::value_is_positive((*ce).num_hooked_props) {
                        let mut __ht_3: *const HashTable = &raw mut (*ce).properties_info;
                        let mut _p_3: *mut Bucket = (*__ht_3)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_3: *const Bucket = (*__ht_3)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_3).nNumUsed as isize);
                        while _p_3 != _end_3 as *mut Bucket {
                            let mut _z_3: *mut zval = &raw mut (*_p_3).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_3 = (*_z_3).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_3) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                prop = (*_z_3).value.ptr as *mut zend_property_info;
                                if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                                    let mut i: uint32_t = 0 as uint32_t;
                                    while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                        if !(*(*prop).hooks.offset(i as isize)).is_null() {
                                            op_array =
                                                &raw mut (**(*prop).hooks.offset(i as isize))
                                                    .op_array;
                                            zend_accel_persist_jit_op_array(op_array, ce);
                                        }
                                        i = i.wrapping_add(1);
                                    }
                                }
                            }
                            _p_3 = _p_3.offset(1);
                        }
                    }
                }
            }
            _p_1 = _p_1.offset(1);
        }
        let mut __ht_4: *const HashTable = class_table;
        let mut _p_4: *mut Bucket = (*__ht_4)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_4: *const Bucket = (*__ht_4)
            .c2rust_unnamed
            .arData
            .offset((*__ht_4).nNumUsed as isize);
        while _p_4 != _end_4 as *mut Bucket {
            let mut _z_4: *mut zval = &raw mut (*_p_4).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_4 = (*_z_4).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                p = _p_4;
                if (zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int
                    != 14 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    ce = (*p).val.value.ptr as *mut zend_class_entry;
                    let mut __ht_5: *const HashTable = &raw mut (*ce).function_table;
                    let mut _p_5: *mut Bucket = (*__ht_5)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_5: *const Bucket = (*__ht_5)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_5).nNumUsed as isize);
                    while _p_5 != _end_5 as *mut Bucket {
                        let mut _z_5: *mut zval = &raw mut (*_p_5).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_5 = (*_z_5).value.zv as *mut zval;
                        }
                        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            op_array = (*_z_5).value.ptr as *mut zend_op_array;
                            zend_accel_persist_link_func_info(op_array, ce);
                        }
                        _p_5 = _p_5.offset(1);
                    }
                    if php_zend_type_core::value_is_positive((*ce).num_hooked_props) {
                        let mut __ht_6: *const HashTable = &raw mut (*ce).properties_info;
                        let mut _p_6: *mut Bucket = (*__ht_6)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_6: *const Bucket = (*__ht_6)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_6).nNumUsed as isize);
                        while _p_6 != _end_6 as *mut Bucket {
                            let mut _z_6: *mut zval = &raw mut (*_p_6).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_6 = (*_z_6).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_6) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                prop = (*_z_6).value.ptr as *mut zend_property_info;
                                if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                                    let mut i_0: uint32_t = 0 as uint32_t;
                                    while i_0 < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                        if !(*(*prop).hooks.offset(i_0 as isize)).is_null() {
                                            op_array =
                                                &raw mut (**(*prop).hooks.offset(i_0 as isize))
                                                    .op_array;
                                            zend_accel_persist_link_func_info(op_array, ce);
                                        }
                                        i_0 = i_0.wrapping_add(1);
                                    }
                                }
                            }
                            _p_6 = _p_6.offset(1);
                        }
                    }
                }
            }
            _p_4 = _p_4.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_persist_warnings(
    mut num_warnings: uint32_t,
    mut warnings: *mut *mut zend_error_info,
) -> *mut *mut zend_error_info {
    if php_zend_type_core::ptr_is_present(warnings.is_null()) {
        warnings = zend_shared_memdup(
            warnings as *mut ::core::ffi::c_void,
            (num_warnings as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut zend_error_info>() as size_t),
        ) as *mut *mut zend_error_info;
        let mut i: uint32_t = 0 as uint32_t;
        while i < num_warnings {
            let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                (**warnings.offset(i as isize)).filename as *const ::core::ffi::c_void,
            ) as *mut zend_string;
            if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                zend_string_release_ex(
                    (**warnings.offset(i as isize)).filename as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                let ref mut fresh6 = (**warnings.offset(i as isize)).filename;
                *fresh6 = new_str;
            } else {
                new_str = zend_shared_memdup_put(
                    (**warnings.offset(i as isize)).filename as *mut ::core::ffi::c_void,
                    (_ZSTR_HEADER_SIZE as size_t)
                        .wrapping_add((*(**warnings.offset(i as isize)).filename).len)
                        .wrapping_add(1 as size_t),
                ) as *mut zend_string;
                zend_string_release_ex(
                    (**warnings.offset(i as isize)).filename as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                let ref mut fresh7 = (**warnings.offset(i as isize)).filename;
                *fresh7 = new_str;
                zend_string_hash_val((**warnings.offset(i as isize)).filename as *mut zend_string);
                zend_gc_set_refcount(
                    &raw mut (*(**warnings.offset(i as isize)).filename).gc,
                    2 as uint32_t,
                );
                let mut flags: uint32_t = (GC_STRING
                    | (if zval_gc_flags((*(**warnings.offset(i as isize)).filename).gc.u.type_info) & IS_STR_VALID_UTF8 as uint32_t != 0
                    {
                        IS_STR_VALID_UTF8
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t;
                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                        && (*accel_globals.current_persistent_script).corrupted
                            as ::core::ffi::c_int
                            != 0
                {
                    (*(**warnings.offset(i as isize)).filename).gc.u.type_info =
                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    flags |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*(**warnings.offset(i as isize)).filename).gc.u.type_info = flags;
            }
            let mut new_str_0: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                (**warnings.offset(i as isize)).message as *const ::core::ffi::c_void,
            ) as *mut zend_string;
            if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                zend_string_release_ex(
                    (**warnings.offset(i as isize)).message as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                let ref mut fresh8 = (**warnings.offset(i as isize)).message;
                *fresh8 = new_str_0;
            } else {
                new_str_0 = zend_shared_memdup_put(
                    (**warnings.offset(i as isize)).message as *mut ::core::ffi::c_void,
                    (_ZSTR_HEADER_SIZE as size_t)
                        .wrapping_add((*(**warnings.offset(i as isize)).message).len)
                        .wrapping_add(1 as size_t),
                ) as *mut zend_string;
                zend_string_release_ex(
                    (**warnings.offset(i as isize)).message as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                let ref mut fresh9 = (**warnings.offset(i as isize)).message;
                *fresh9 = new_str_0;
                zend_string_hash_val((**warnings.offset(i as isize)).message as *mut zend_string);
                zend_gc_set_refcount(
                    &raw mut (*(**warnings.offset(i as isize)).message).gc,
                    2 as uint32_t,
                );
                let mut flags_0: uint32_t = (GC_STRING
                    | (if zval_gc_flags((*(**warnings.offset(i as isize)).message).gc.u.type_info) & IS_STR_VALID_UTF8 as uint32_t != 0
                    {
                        IS_STR_VALID_UTF8
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t;
                if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                    || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                        && (*accel_globals.current_persistent_script).corrupted
                            as ::core::ffi::c_int
                            != 0
                {
                    (*(**warnings.offset(i as isize)).message).gc.u.type_info =
                        (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    flags_0 |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*(**warnings.offset(i as isize)).message).gc.u.type_info = flags_0;
            }
            let ref mut fresh10 = *warnings.offset(i as isize);
            *fresh10 = zend_shared_memdup(
                *warnings.offset(i as isize) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<zend_error_info>() as size_t,
            ) as *mut zend_error_info;
            i = i.wrapping_add(1);
        }
    }
    return warnings;
}
unsafe extern "C" fn zend_persist_early_bindings(
    mut num_early_bindings: uint32_t,
    mut early_bindings: *mut zend_early_binding,
) -> *mut zend_early_binding {
    if php_zend_type_core::ptr_is_present(early_bindings.is_null()) {
        early_bindings = zend_shared_memdup_free(
            early_bindings as *mut ::core::ffi::c_void,
            (num_early_bindings as size_t)
                .wrapping_mul(::core::mem::size_of::<zend_early_binding>() as size_t),
        ) as *mut zend_early_binding;
        let mut i: uint32_t = 0 as uint32_t;
        while i < num_early_bindings {
            if !((*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*early_bindings.offset(i as isize)).lcname as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str.is_null()) {
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).lcname as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh0 = (*early_bindings.offset(i as isize)).lcname;
                    *fresh0 = new_str;
                } else {
                    new_str = zend_shared_memdup_put(
                        (*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*early_bindings.offset(i as isize)).lcname).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).lcname as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh1 = (*early_bindings.offset(i as isize)).lcname;
                    *fresh1 = new_str;
                    zend_string_hash_val(
                        (*early_bindings.offset(i as isize)).lcname as *mut zend_string,
                    );
                    zend_gc_set_refcount(
                        &raw mut (*(*early_bindings.offset(i as isize)).lcname).gc,
                        2 as uint32_t,
                    );
                    let mut flags: uint32_t = (GC_STRING
                        | (if zval_gc_flags(
                            (*(*early_bindings.offset(i as isize)).lcname)
                                .gc
                                .u
                                .type_info,
                        ) & IS_STR_VALID_UTF8 as uint32_t != 0
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*early_bindings.offset(i as isize)).lcname)
                            .gc
                            .u
                            .type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*early_bindings.offset(i as isize)).lcname)
                        .gc
                        .u
                        .type_info = flags;
                }
            }
            if !((*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_0: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*early_bindings.offset(i as isize)).rtd_key as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).rtd_key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh2 = (*early_bindings.offset(i as isize)).rtd_key;
                    *fresh2 = new_str_0;
                } else {
                    new_str_0 = zend_shared_memdup_put(
                        (*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*early_bindings.offset(i as isize)).rtd_key).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).rtd_key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh3 = (*early_bindings.offset(i as isize)).rtd_key;
                    *fresh3 = new_str_0;
                    zend_string_hash_val(
                        (*early_bindings.offset(i as isize)).rtd_key as *mut zend_string,
                    );
                    zend_gc_set_refcount(
                        &raw mut (*(*early_bindings.offset(i as isize)).rtd_key).gc,
                        2 as uint32_t,
                    );
                    let mut flags_0: uint32_t = (GC_STRING
                        | (if zval_gc_flags(
                            (*(*early_bindings.offset(i as isize)).rtd_key)
                                .gc
                                .u
                                .type_info,
                        ) & IS_STR_VALID_UTF8 as uint32_t != 0
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*early_bindings.offset(i as isize)).rtd_key)
                            .gc
                            .u
                            .type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_0 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*early_bindings.offset(i as isize)).rtd_key)
                        .gc
                        .u
                        .type_info = flags_0;
                }
            }
            if !((*early_bindings.offset(i as isize)).lc_parent_name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*early_bindings.offset(i as isize)).lc_parent_name
                    as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_1: *mut zend_string = zend_shared_alloc_get_xlat_entry(
                    (*early_bindings.offset(i as isize)).lc_parent_name
                        as *const ::core::ffi::c_void,
                ) as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_1.is_null()) {
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).lc_parent_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh4 = (*early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh4 = new_str_1;
                } else {
                    new_str_1 = zend_shared_memdup_put(
                        (*early_bindings.offset(i as isize)).lc_parent_name
                            as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add(
                                (*(*early_bindings.offset(i as isize)).lc_parent_name).len,
                            )
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*early_bindings.offset(i as isize)).lc_parent_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    let ref mut fresh5 = (*early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh5 = new_str_1;
                    zend_string_hash_val(
                        (*early_bindings.offset(i as isize)).lc_parent_name as *mut zend_string,
                    );
                    zend_gc_set_refcount(
                        &raw mut (*(*early_bindings.offset(i as isize)).lc_parent_name).gc,
                        2 as uint32_t,
                    );
                    let mut flags_1: uint32_t = (GC_STRING
                        | (if zval_gc_flags(
                            (*(*early_bindings.offset(i as isize)).lc_parent_name)
                                .gc
                                .u
                                .type_info,
                        ) & IS_STR_VALID_UTF8 as uint32_t != 0
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*early_bindings.offset(i as isize)).lc_parent_name)
                            .gc
                            .u
                            .type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_1 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_1 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*early_bindings.offset(i as isize)).lc_parent_name)
                        .gc
                        .u
                        .type_info = flags_1;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    return early_bindings;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_script_persist(
    mut script: *mut zend_persistent_script,
    mut for_shm: ::core::ffi::c_int,
) -> *mut zend_persistent_script {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    (*script).mem = accel_globals.mem;
    script = zend_shared_memdup_free(
        script as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zend_persistent_script>() as size_t,
    ) as *mut zend_persistent_script;
    (*script).corrupted = false_0 != 0;
    accel_globals.current_persistent_script = script;
    if php_zend_type_core::value_is_zero(for_shm) {
        (*script).corrupted = true_0 != 0;
    }
    if !((*script).script.filename as *mut ::core::ffi::c_char
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && ((*script).script.filename as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut new_str: *mut zend_string = zend_shared_alloc_get_xlat_entry(
            (*script).script.filename as *const ::core::ffi::c_void,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_present(new_str.is_null()) {
            zend_string_release_ex(
                (*script).script.filename as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*script).script.filename = new_str;
        } else {
            new_str = zend_shared_memdup_put(
                (*script).script.filename as *mut ::core::ffi::c_void,
                (_ZSTR_HEADER_SIZE as size_t)
                    .wrapping_add((*(*script).script.filename).len)
                    .wrapping_add(1 as size_t),
            ) as *mut zend_string;
            zend_string_release_ex(
                (*script).script.filename as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*script).script.filename = new_str;
            zend_string_hash_val((*script).script.filename as *mut zend_string);
            zend_gc_set_refcount(&raw mut (*(*script).script.filename).gc, 2 as uint32_t);
            let mut flags: uint32_t = (GC_STRING
                | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*script).script.filename).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                {
                    IS_STR_VALID_UTF8
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t;
            if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                    && (*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int
                        != 0
            {
                (*(*script).script.filename).gc.u.type_info =
                    (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                flags |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                flags |= ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
            }
            (*(*script).script.filename).gc.u.type_info = flags;
        }
    }
    accel_globals.mem =
        ((accel_globals.mem as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
            & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
    if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(for_shm) {
        zend_jit_unprotect();
    }
    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
    if php_zend_type_core::value_is_nonzero(for_shm) {
        zend_accel_pending_ce_cache_begin();
    }
    zend_accel_persist_class_table(&raw mut (*script).script.class_table);
    zend_hash_persist(&raw mut (*script).script.function_table);
    let mut __ht: *const HashTable = &raw mut (*script).script.function_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            if !((*p).key as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*p).key as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut new_str_0: *mut zend_string =
                    zend_shared_alloc_get_xlat_entry((*p).key as *const ::core::ffi::c_void)
                        as *mut zend_string;
                if php_zend_type_core::ptr_is_present(new_str_0.is_null()) {
                    zend_string_release_ex(
                        (*p).key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*p).key = new_str_0 as *mut zend_string;
                } else {
                    new_str_0 = zend_shared_memdup_put(
                        (*p).key as *mut ::core::ffi::c_void,
                        (_ZSTR_HEADER_SIZE as size_t)
                            .wrapping_add((*(*p).key).len)
                            .wrapping_add(1 as size_t),
                    ) as *mut zend_string;
                    zend_string_release_ex(
                        (*p).key as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    (*p).key = new_str_0 as *mut zend_string;
                    zend_string_hash_val((*p).key as *mut zend_string);
                    zend_gc_set_refcount(&raw mut (*(*p).key).gc, 2 as uint32_t);
                    let mut flags_0: uint32_t = (GC_STRING
                        | (if php_zend_type_core::flags_any_set(zval_gc_flags((*(*p).key).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t)
                        {
                            IS_STR_VALID_UTF8
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t;
                    if php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
                        || php_zend_type_core::ptr_is_present(accel_globals.current_persistent_script.is_null())
                            && (*accel_globals.current_persistent_script).corrupted
                                as ::core::ffi::c_int
                                != 0
                    {
                        (*(*p).key).gc.u.type_info =
                            (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                        flags_0 |= (IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        flags_0 |=
                            ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*p).key).gc.u.type_info = flags_0;
                }
            }
            zend_persist_op_array(&raw mut (*p).val);
        }
        _p = _p.offset(1);
    }
    zend_persist_op_array_ex(&raw mut (*script).script.main_op_array, script);
    if !(*script).corrupted {
        (*script).script.main_op_array.run_time_cache__ptr =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        if php_zend_type_core::ptr_is_present((*script).script.main_op_array.static_variables.is_null()) {
            (*script).script.main_op_array.static_variables_ptr__ptr =
                zend_map_ptr_new() as *mut HashTable;
        }
        if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int)
            && jit_globals.opt_level as ::core::ffi::c_int <= ZEND_JIT_LEVEL_OPT_FUNCS
        {
            zend_jit_op_array(
                &raw mut (*script).script.main_op_array,
                &raw mut (*script).script,
            );
        }
    }
    (*script).warnings = zend_persist_warnings((*script).num_warnings, (*script).warnings);
    (*script).early_bindings =
        zend_persist_early_bindings((*script).num_early_bindings, (*script).early_bindings);
    if php_zend_type_core::value_is_nonzero(for_shm) {
        (*accel_shared_globals).map_ptr_last = compiler_globals.map_ptr_last;
        (*accel_shared_globals).map_ptr_static_last = zend_map_ptr_static_last;
        zend_accel_pending_ce_cache_commit();
    }
    if php_zend_type_core::value_is_nonzero(jit_globals.on as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(for_shm) {
        if jit_globals.opt_level as ::core::ffi::c_int >= ZEND_JIT_LEVEL_OPT_SCRIPT {
            zend_jit_script(&raw mut (*script).script);
        }
        zend_jit_protect();
    }
    (*script).corrupted = false_0 != 0;
    accel_globals.current_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    return script;
}
pub const ZEND_JIT_LEVEL_OPT_FUNCS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_JIT_LEVEL_OPT_SCRIPT: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZEND_JIT_ON_FIRST_EXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_JIT_ON_PROF_REQUEST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_JIT_ON_HOT_COUNTERS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_JIT_ON_HOT_TRACE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __ATOMIC_RELEASE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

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
pub struct _zend_jit_trace_stack_frame {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_rec {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _sym_node {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_func_info {
    _private: [u8; 0],
}


// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate this function
// ("Unimplemented builtin __c11_atomic_thread_fence"). Faithful
// translation of ext/opcache/zend_persist.c; the only deviation is
// ZEND_ATOMIC_FENCE_RELEASE() -> ::core::sync::atomic::fence(Release)
// (same precedent as zend_alloc_ce_cache in zend.rs, round 9).
// ZEND_ASSERTs are no-ops in this build and are omitted.
// ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn zend_accel_pending_ce_cache_commit() {
    // ZEND_HASH_FOREACH_NUM_KEY_VAL(ZCG(pending_ce_cache), h, zv):
    // the numeric key is the type_name pointer, the value's lval is
    // the map_ptr slot to publish.
    let mut __ht: *const HashTable = accel_globals.pending_ce_cache;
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
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            let mut type_name: *mut zend_string = (*_p).h as *mut zend_string;
            zend_gc_set_refcount(&raw mut (*type_name).gc, (*_z).value.lval as uint32_t);
            ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
            (*type_name).gc.u.type_info |=
                ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
        }
        _p = _p.offset(1);
    }
    zend_accel_pending_ce_cache_discard();
}
