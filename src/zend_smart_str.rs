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

// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)
// instead of another local copy; stable Rust has no VaListImpl.
use crate::zend_API::VaListImpl;

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut zend_printf_to_smart_string: Option<
        unsafe extern "C" fn(
            *mut smart_string,
            *const ::core::ffi::c_char,
            ::core::ffi::VaList,
        ) -> (),
    >;
    static mut zend_printf_to_smart_str: Option<
        unsafe extern "C" fn(*mut smart_str, *const ::core::ffi::c_char, ::core::ffi::VaList) -> (),
    >;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc2(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
        copy_size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _ferealloc2(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
        copy_size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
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
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_MM_OVERHEAD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const _ZSTR_HEADER_SIZE: ::core::ffi::c_ulong = 24 as ::core::ffi::c_ulong;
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
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as zend_ulong) as ::core::ffi::c_char as ::core::ffi::c_int
            + '0' as i32) as ::core::ffi::c_char;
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
        let mut result: *mut ::core::ffi::c_char =
            zend_print_ulong_to_buf(buf, (!(num as zend_ulong)).wrapping_add(1 as zend_ulong));
        result = result.offset(-1);
        *result = '-' as i32 as ::core::ffi::c_char;
        return result;
    } else {
        return zend_print_ulong_to_buf(buf, num as zend_ulong);
    };
}
pub const SMART_STR_OVERHEAD: ::core::ffi::c_ulong = (ZEND_MM_OVERHEAD as ::core::ffi::c_ulong)
    .wrapping_add(_ZSTR_HEADER_SIZE)
    .wrapping_add(1 as ::core::ffi::c_ulong);
pub const SMART_STR_START_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SMART_STR_START_LEN: ::core::ffi::c_ulong =
    (SMART_STR_START_SIZE as ::core::ffi::c_ulong).wrapping_sub(SMART_STR_OVERHEAD);
#[inline(always)]
unsafe extern "C" fn i_smart_str_erealloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut fallible: bool,
) -> bool {
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut a: size_t = if len <= SMART_STR_START_LEN as size_t {
            SMART_STR_START_LEN as size_t
        } else {
            (len.wrapping_add(
                (0 as size_t)
                    .wrapping_add(24 as size_t)
                    .wrapping_add(1 as size_t),
            )
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(SMART_STR_OVERHEAD as size_t)
        };
        (*str).s = zend_string_falloc(a, false_0 != 0, fallible) as *mut zend_string;
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && (*str).s.is_null()
        {
            return false_0 != 0;
        }
        (*str).a = a;
        (*(*str).s).len = 0 as size_t;
    } else {
        let mut a_0: size_t = (len
            .wrapping_add(
                (0 as size_t)
                    .wrapping_add(24 as size_t)
                    .wrapping_add(1 as size_t),
            )
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(SMART_STR_OVERHEAD as size_t);
        let mut s: *mut zend_string = (if fallible as ::core::ffi::c_int != 0 {
            _ferealloc2(
                (*str).s as *mut ::core::ffi::c_void,
                a_0.wrapping_add(24 as size_t).wrapping_add(1 as size_t),
                (24 as size_t).wrapping_add((*(*str).s).len),
            )
        } else {
            _erealloc2(
                (*str).s as *mut ::core::ffi::c_void,
                a_0.wrapping_add(24 as size_t).wrapping_add(1 as size_t),
                (24 as size_t).wrapping_add((*(*str).s).len),
            )
        }) as *mut zend_string;
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && s.is_null()
        {
            return false_0 != 0;
        }
        (*str).a = a_0;
        (*str).s = s;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_erealloc(mut str: *mut smart_str, mut len: size_t) {
    i_smart_str_erealloc(str, len, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_ferealloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut fallible: bool,
) -> bool {
    return i_smart_str_erealloc(str, len, fallible);
}
#[inline(always)]
unsafe extern "C" fn i_smart_str_realloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut fallible: bool,
) -> bool {
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut a: size_t = if len <= SMART_STR_START_LEN as size_t {
            SMART_STR_START_LEN as size_t
        } else {
            (len.wrapping_add(
                (0 as size_t)
                    .wrapping_add(24 as size_t)
                    .wrapping_add(1 as size_t),
            )
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(SMART_STR_OVERHEAD as size_t)
        };
        (*str).s = zend_string_falloc(a, true_0 != 0, fallible) as *mut zend_string;
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && (*str).s.is_null()
        {
            return false_0 != 0;
        }
        (*str).a = a;
        (*(*str).s).len = 0 as size_t;
    } else {
        let mut a_0: size_t = (len
            .wrapping_add(
                (0 as size_t)
                    .wrapping_add(24 as size_t)
                    .wrapping_add(1 as size_t),
            )
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(SMART_STR_OVERHEAD as size_t);
        let mut s: *mut zend_string = (if 1 as ::core::ffi::c_int != 0 {
            _safe_realloc(
                (*str).s as *mut ::core::ffi::c_void,
                1 as size_t,
                a_0,
                (24 as size_t).wrapping_add(1 as size_t),
            )
        } else if fallible as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                (*str).s as *mut ::core::ffi::c_void,
                1 as size_t,
                a_0,
                (24 as size_t).wrapping_add(1 as size_t),
            )
        } else {
            _safe_erealloc(
                (*str).s as *mut ::core::ffi::c_void,
                1 as size_t,
                a_0,
                (24 as size_t).wrapping_add(1 as size_t),
            )
        }) as *mut zend_string;
        if (if 0 != 0 {
            fallible as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) != 0
            && s.is_null()
        {
            return false_0 != 0;
        }
        (*str).a = a_0;
        (*str).s = s;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_realloc(mut str: *mut smart_str, mut len: size_t) {
    i_smart_str_realloc(str, len, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_frealloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut fallible: bool,
) -> bool {
    return i_smart_str_realloc(str, len, fallible);
}
pub const VK_ESCAPE: ::core::ffi::c_int = 27;
unsafe extern "C" fn zend_compute_escaped_string_len(
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) -> size_t {
    let mut i: size_t = 0;
    let mut len: size_t = l;
    i = 0 as size_t;
    while i < l {
        let mut c: ::core::ffi::c_char = *s.offset(i as isize);
        if c as ::core::ffi::c_int == '\n' as i32
            || c as ::core::ffi::c_int == '\r' as i32
            || c as ::core::ffi::c_int == '\t' as i32
            || c as ::core::ffi::c_int == '\u{c}' as i32
            || c as ::core::ffi::c_int == '\u{b}' as i32
            || c as ::core::ffi::c_int == '\\' as i32
            || c as ::core::ffi::c_int == VK_ESCAPE
        {
            len = len.wrapping_add(1 as size_t);
        } else if (c as ::core::ffi::c_int) < 32 as ::core::ffi::c_int
            || c as ::core::ffi::c_int > 126 as ::core::ffi::c_int
        {
            len = len.wrapping_add(3 as size_t);
        }
        i = i.wrapping_add(1);
    }
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_escaped(
    mut str: *mut smart_str,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) {
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: size_t = 0;
    let mut len: size_t = zend_compute_escaped_string_len(s, l);
    smart_str_alloc(str, len, 0 as ::core::ffi::c_int != 0);
    res = (&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize)
        as *mut ::core::ffi::c_char;
    (*(*str).s).len = (*(*str).s).len.wrapping_add(len);
    i = 0 as size_t;
    while i < l {
        let mut c: ::core::ffi::c_uchar = *s.offset(i as isize) as ::core::ffi::c_uchar;
        if (c as ::core::ffi::c_int) < 32 as ::core::ffi::c_int
            || c as ::core::ffi::c_int == '\\' as i32
            || c as ::core::ffi::c_int > 126 as ::core::ffi::c_int
        {
            let fresh0 = res;
            res = res.offset(1);
            *fresh0 = '\\' as i32 as ::core::ffi::c_char;
            match c as ::core::ffi::c_int {
                10 => {
                    let fresh1 = res;
                    res = res.offset(1);
                    *fresh1 = 'n' as i32 as ::core::ffi::c_char;
                }
                13 => {
                    let fresh2 = res;
                    res = res.offset(1);
                    *fresh2 = 'r' as i32 as ::core::ffi::c_char;
                }
                9 => {
                    let fresh3 = res;
                    res = res.offset(1);
                    *fresh3 = 't' as i32 as ::core::ffi::c_char;
                }
                12 => {
                    let fresh4 = res;
                    res = res.offset(1);
                    *fresh4 = 'f' as i32 as ::core::ffi::c_char;
                }
                11 => {
                    let fresh5 = res;
                    res = res.offset(1);
                    *fresh5 = 'v' as i32 as ::core::ffi::c_char;
                }
                92 => {
                    let fresh6 = res;
                    res = res.offset(1);
                    *fresh6 = '\\' as i32 as ::core::ffi::c_char;
                }
                VK_ESCAPE => {
                    let fresh7 = res;
                    res = res.offset(1);
                    *fresh7 = 'e' as i32 as ::core::ffi::c_char;
                }
                _ => {
                    let fresh8 = res;
                    res = res.offset(1);
                    *fresh8 = 'x' as i32 as ::core::ffi::c_char;
                    if (c as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                        < 10 as ::core::ffi::c_int
                    {
                        let fresh9 = res;
                        res = res.offset(1);
                        *fresh9 = ((c as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                            + '0' as i32) as ::core::ffi::c_char;
                    } else {
                        let fresh10 = res;
                        res = res.offset(1);
                        *fresh10 = ((c as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                            + 'A' as i32
                            - 10 as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                    }
                    if (c as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                        < 10 as ::core::ffi::c_int
                    {
                        let fresh11 = res;
                        res = res.offset(1);
                        *fresh11 = ((c as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                            + '0' as i32) as ::core::ffi::c_char;
                    } else {
                        let fresh12 = res;
                        res = res.offset(1);
                        *fresh12 = ((c as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                            + 'A' as i32
                            - 10 as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                    }
                }
            }
        } else {
            let fresh13 = res;
            res = res.offset(1);
            *fresh13 = c as ::core::ffi::c_char;
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_double(
    mut str: *mut smart_str,
    mut num: ::core::ffi::c_double,
    mut precision: ::core::ffi::c_int,
    mut zero_fraction: bool,
) {
    let mut buf: [::core::ffi::c_char; 1077] = [0; 1077];
    zend_gcvt(
        num,
        if precision != 0 {
            precision
        } else {
            1 as ::core::ffi::c_int
        },
        '.' as i32 as ::core::ffi::c_char,
        'E' as i32 as ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    smart_str_appends(str, &raw mut buf as *mut ::core::ffi::c_char);
    if zero_fraction as ::core::ffi::c_int != 0
        && num.is_finite() as i32 != 0
        && strchr(&raw mut buf as *mut ::core::ffi::c_char, '.' as i32).is_null()
    {
        smart_str_appendl(
            str,
            b".0\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_printf(
    mut dest: *mut smart_str,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut arg: VaListImpl;
    arg = VaListImpl::from_va_list(args.clone());
    zend_printf_to_smart_str.expect("non-null function pointer")(dest, format, arg.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn smart_string_append_printf(
    mut dest: *mut smart_string,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut arg: VaListImpl;
    arg = VaListImpl::from_va_list(args.clone());
    zend_printf_to_smart_string.expect("non-null function pointer")(dest, format, arg.as_va_list());
}
pub const SMART_STRING_OVERHEAD: ::core::ffi::c_int = ZEND_MM_OVERHEAD + 1 as ::core::ffi::c_int;
pub const SMART_STRING_START_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SMART_STRING_START_LEN: ::core::ffi::c_int =
    SMART_STRING_START_SIZE - SMART_STRING_OVERHEAD;
#[no_mangle]
pub unsafe extern "C" fn _smart_string_alloc_persistent(
    mut str: *mut smart_string,
    mut len: size_t,
) {
    if (*str).c.is_null() {
        (*str).len = 0 as size_t;
        if len <= SMART_STRING_START_LEN as size_t {
            (*str).a = SMART_STRING_START_LEN as size_t;
        } else {
            (*str).a = (len
                .wrapping_add((0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
                .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(SMART_STRING_OVERHEAD as size_t);
        }
        (*str).c = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc((*str).a.wrapping_add(1 as size_t))
        } else if 0 != 0 {
            if (*str).a.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if (*str).a.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if (*str).a.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if (*str).a.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if (*str).a.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if (*str).a.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if (*str).a.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if (*str).a.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if (*str).a.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if (*str).a.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if (*str).a.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if (*str).a.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if (*str).a.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if (*str).a.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if (*str).a.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if (*str).a.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if (*str).a.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if (*str).a.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if (*str).a.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if (*str).a.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if (*str).a.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if (*str).a.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if (*str).a.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if (*str).a.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if (*str).a.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if (*str).a.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if (*str).a.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if (*str).a.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if (*str).a.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if (*str).a.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if (*str).a.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((*str).a.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge((*str).a.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc((*str).a.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
    } else {
        if (len > (18446744073709551615 as size_t).wrapping_sub((*str).len)) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zend_error_noreturn(
                E_ERROR,
                b"String size overflow\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        len = len.wrapping_add((*str).len);
        (*str).a = (len
            .wrapping_add((0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(SMART_STRING_OVERHEAD as size_t);
        (*str).c = (if 1 as ::core::ffi::c_int != 0 {
            __zend_realloc(
                (*str).c as *mut ::core::ffi::c_void,
                (*str).a.wrapping_add(1 as size_t),
            )
        } else {
            _erealloc(
                (*str).c as *mut ::core::ffi::c_void,
                (*str).a.wrapping_add(1 as size_t),
            )
        }) as *mut ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn _smart_string_alloc(mut str: *mut smart_string, mut len: size_t) {
    if (*str).c.is_null() {
        (*str).len = 0 as size_t;
        if len <= SMART_STRING_START_LEN as size_t {
            (*str).a = SMART_STRING_START_LEN as size_t;
            (*str).c = (if 0 != 0 {
                if 256 as ::core::ffi::c_int - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 8 as ::core::ffi::c_int
                {
                    _emalloc_8()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 16 as ::core::ffi::c_int
                {
                    _emalloc_16()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 24 as ::core::ffi::c_int
                {
                    _emalloc_24()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 32 as ::core::ffi::c_int
                {
                    _emalloc_32()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 40 as ::core::ffi::c_int
                {
                    _emalloc_40()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 48 as ::core::ffi::c_int
                {
                    _emalloc_48()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 56 as ::core::ffi::c_int
                {
                    _emalloc_56()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 64 as ::core::ffi::c_int
                {
                    _emalloc_64()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 80 as ::core::ffi::c_int
                {
                    _emalloc_80()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 96 as ::core::ffi::c_int
                {
                    _emalloc_96()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 112 as ::core::ffi::c_int
                {
                    _emalloc_112()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 128 as ::core::ffi::c_int
                {
                    _emalloc_128()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 160 as ::core::ffi::c_int
                {
                    _emalloc_160()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 192 as ::core::ffi::c_int
                {
                    _emalloc_192()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 224 as ::core::ffi::c_int
                {
                    _emalloc_224()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 256 as ::core::ffi::c_int
                {
                    _emalloc_256()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 320 as ::core::ffi::c_int
                {
                    _emalloc_320()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 384 as ::core::ffi::c_int
                {
                    _emalloc_384()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 448 as ::core::ffi::c_int
                {
                    _emalloc_448()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 512 as ::core::ffi::c_int
                {
                    _emalloc_512()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 640 as ::core::ffi::c_int
                {
                    _emalloc_640()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 768 as ::core::ffi::c_int
                {
                    _emalloc_768()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 896 as ::core::ffi::c_int
                {
                    _emalloc_896()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 1024 as ::core::ffi::c_int
                {
                    _emalloc_1024()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 1280 as ::core::ffi::c_int
                {
                    _emalloc_1280()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 1536 as ::core::ffi::c_int
                {
                    _emalloc_1536()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 1792 as ::core::ffi::c_int
                {
                    _emalloc_1792()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 2048 as ::core::ffi::c_int
                {
                    _emalloc_2048()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 2560 as ::core::ffi::c_int
                {
                    _emalloc_2560()
                } else if 256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int
                    <= 3072 as ::core::ffi::c_int
                {
                    _emalloc_3072()
                } else if (256 as ::core::ffi::c_int
                    - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (256 as ::core::ffi::c_int
                            - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )
                } else {
                    _emalloc_huge(
                        (256 as ::core::ffi::c_int
                            - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )
                }
            } else {
                _emalloc(
                    (256 as ::core::ffi::c_int
                        - (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + 1 as ::core::ffi::c_int) as size_t,
                )
            }) as *mut ::core::ffi::c_char;
        } else {
            (*str).a = (len
                .wrapping_add((0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
                .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(SMART_STRING_OVERHEAD as size_t);
            if ((*str).a
                < ((2 as ::core::ffi::c_int
                    * 1024 as ::core::ffi::c_int
                    * 1024 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub((0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*str).c =
                    _emalloc_large((*str).a.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
            } else {
                (*str).c = (if 0 != 0 {
                    if (*str).a.wrapping_add(1 as size_t) <= 8 as size_t {
                        _emalloc_8()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 16 as size_t {
                        _emalloc_16()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 24 as size_t {
                        _emalloc_24()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 32 as size_t {
                        _emalloc_32()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 40 as size_t {
                        _emalloc_40()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 48 as size_t {
                        _emalloc_48()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 56 as size_t {
                        _emalloc_56()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 64 as size_t {
                        _emalloc_64()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 80 as size_t {
                        _emalloc_80()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 96 as size_t {
                        _emalloc_96()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 112 as size_t {
                        _emalloc_112()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 128 as size_t {
                        _emalloc_128()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 160 as size_t {
                        _emalloc_160()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 192 as size_t {
                        _emalloc_192()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 224 as size_t {
                        _emalloc_224()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 256 as size_t {
                        _emalloc_256()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 320 as size_t {
                        _emalloc_320()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 384 as size_t {
                        _emalloc_384()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 448 as size_t {
                        _emalloc_448()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 512 as size_t {
                        _emalloc_512()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 640 as size_t {
                        _emalloc_640()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 768 as size_t {
                        _emalloc_768()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 896 as size_t {
                        _emalloc_896()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 1024 as size_t {
                        _emalloc_1024()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 1280 as size_t {
                        _emalloc_1280()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 1536 as size_t {
                        _emalloc_1536()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 1792 as size_t {
                        _emalloc_1792()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 2048 as size_t {
                        _emalloc_2048()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 2560 as size_t {
                        _emalloc_2560()
                    } else if (*str).a.wrapping_add(1 as size_t) <= 3072 as size_t {
                        _emalloc_3072()
                    } else if (*str).a.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large((*str).a.wrapping_add(1 as size_t))
                    } else {
                        _emalloc_huge((*str).a.wrapping_add(1 as size_t))
                    }
                } else {
                    _emalloc((*str).a.wrapping_add(1 as size_t))
                }) as *mut ::core::ffi::c_char;
            }
        }
    } else {
        if (len > (18446744073709551615 as size_t).wrapping_sub((*str).len)) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zend_error_noreturn(
                E_ERROR,
                b"String size overflow\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        len = len.wrapping_add((*str).len);
        (*str).a = (len
            .wrapping_add((0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(SMART_STRING_OVERHEAD as size_t);
        (*str).c = _erealloc2(
            (*str).c as *mut ::core::ffi::c_void,
            (*str).a.wrapping_add(1 as size_t),
            (*str).len,
        ) as *mut ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_escaped_truncated(
    mut str: *mut smart_str,
    mut value: *const zend_string,
    mut length: size_t,
) {
    smart_str_append_escaped(
        str,
        &raw const (*value).val as *const ::core::ffi::c_char,
        if length < (*value).len {
            length
        } else {
            (*value).len
        },
    );
    if (*value).len > length {
        smart_str_appendl(
            str,
            b"...\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_scalar(
    mut dest: *mut smart_str,
    mut value: *const zval,
    mut truncate: size_t,
) {
    match zval_get_type(value) as ::core::ffi::c_int {
        IS_UNDEF | IS_NULL => {
            smart_str_appendl(
                dest,
                b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        }
        IS_TRUE | IS_FALSE => {
            smart_str_appends(
                dest,
                if zval_get_type(value) as ::core::ffi::c_int == IS_TRUE {
                    b"true\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"false\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_DOUBLE => {
            smart_str_append_double(
                dest,
                (*value).value.dval,
                executor_globals.precision as ::core::ffi::c_int,
                true_0 != 0,
            );
        }
        IS_LONG => {
            smart_str_append_long(dest, (*value).value.lval);
        }
        IS_STRING => {
            smart_str_appendc(dest, '\'' as i32 as ::core::ffi::c_char);
            smart_str_append_escaped_truncated(dest, (*value).value.str_0, truncate);
            smart_str_appendc(dest, '\'' as i32 as ::core::ffi::c_char);
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn smart_str_append_zval(
    mut dest: *mut smart_str,
    mut value: *const zval,
    mut truncate: size_t,
) -> zend_result {
    if zval_get_type(value) as ::core::ffi::c_int <= IS_STRING {
        smart_str_append_scalar(dest, value, truncate);
    } else if zval_get_type(value) as ::core::ffi::c_int == IS_OBJECT
        && (*(*(*value).value.obj).ce).ce_flags & ZEND_ACC_ENUM as uint32_t != 0
    {
        smart_str_append(dest, (*(*(*value).value.obj).ce).name);
        smart_str_appends(dest, b"::\0" as *const u8 as *const ::core::ffi::c_char);
        smart_str_append(
            dest,
            (*zend_enum_fetch_case_name((*value).value.obj as *mut zend_object))
                .value
                .str_0,
        );
    } else {
        return FAILURE;
    }
    return SUCCESS;
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 5458826125410066005;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 5458826125410066005;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        5458826125410066005 => {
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
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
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
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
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
unsafe extern "C" fn smart_str_append_long(mut dest: *mut smart_str, mut num: zend_long) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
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
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval).offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
}
