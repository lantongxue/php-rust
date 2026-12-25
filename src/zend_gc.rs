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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zend_hash_destroy(ht: *mut HashTable);
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    static mut zend_ce_fiber: *mut zend_class_entry;
    fn zend_fiber_start(fiber: *mut zend_fiber, return_value: *mut zval) -> zend_result;
    fn zend_fiber_resume(fiber: *mut zend_fiber, value: *mut zval, return_value: *mut zval);
    fn zend_fiber_suspend(fiber: *mut zend_fiber, value: *mut zval, return_value: *mut zval);
    fn zend_objects_destroy_object(object: *mut zend_object);
    fn zend_weakmap_get_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_weakmap_get_key_entry_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_weakmap_get_entry_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_weakmap_get_object_key_entry_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_weakmap_get_object_entry_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_exception_set_previous(exception: *mut zend_object, add_previous: *mut zend_object);
    fn clock_gettime(__clock_id: clockid_t, __tp: *mut timespec) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __clockid_t = ::core::ffi::c_int;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type clockid_t = __clockid_t;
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
pub type zend_hrtime_t = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gc_status {
    pub active: bool,
    pub gc_protected: bool,
    pub full: bool,
    pub runs: uint32_t,
    pub collected: uint32_t,
    pub threshold: uint32_t,
    pub buf_size: uint32_t,
    pub num_roots: uint32_t,
    pub application_time: zend_hrtime_t,
    pub collector_time: zend_hrtime_t,
    pub dtor_time: zend_hrtime_t,
    pub free_time: zend_hrtime_t,
}
pub type zend_gc_status = _zend_gc_status;
pub type zend_gc_globals = _zend_gc_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gc_globals {
    pub buf: *mut gc_root_buffer,
    pub gc_enabled: bool,
    pub gc_active: bool,
    pub gc_protected: bool,
    pub gc_full: bool,
    pub unused: uint32_t,
    pub first_unused: uint32_t,
    pub gc_threshold: uint32_t,
    pub buf_size: uint32_t,
    pub num_roots: uint32_t,
    pub gc_runs: uint32_t,
    pub collected: uint32_t,
    pub activated_at: zend_hrtime_t,
    pub collector_time: zend_hrtime_t,
    pub dtor_time: zend_hrtime_t,
    pub free_time: zend_hrtime_t,
    pub dtor_idx: uint32_t,
    pub dtor_end: uint32_t,
    pub dtor_fiber: *mut zend_fiber,
    pub dtor_fiber_running: bool,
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
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type gc_root_buffer = _gc_root_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _gc_root_buffer {
    pub ref_0: *mut zend_refcounted,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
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
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type gc_stack = _gc_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _gc_stack {
    pub prev: *mut gc_stack,
    pub next: *mut gc_stack,
    pub data: [*mut zend_refcounted; 510],
}
pub const ZEND_FIBER_FLAG_DESTROYED: C2RustUnnamed_15 = 4;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_FIBER_FLAG_BAILOUT: C2RustUnnamed_15 = 2;
pub const ZEND_FIBER_FLAG_THREW: C2RustUnnamed_15 = 1;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const Z_TYPE_INFO_EXTRA_SHIFT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_INFO_MASK: ::core::ffi::c_uint = 0xfffffc00 as ::core::ffi::c_uint;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_INFO_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zval_gc_info(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_INFO_SHIFT;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_NULL: ::core::ffi::c_int = IS_NULL | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_OBJ_DESTRUCTOR_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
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
pub const ZEND_LIVE_TMPVAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_LIVE_LOOP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_LIVE_MASK: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_MM_OVERHEAD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_ADDRESS: ::core::ffi::c_uint = 0xfffff as ::core::ffi::c_uint;
pub const GC_COLOR: ::core::ffi::c_uint = 0x300000 as ::core::ffi::c_uint;
pub const GC_BITS: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const GC_ROOT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_UNUSED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const GC_GARBAGE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const GC_DTOR_GARBAGE: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const GC_INVALID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_FIRST_ROOT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GC_DEFAULT_BUF_SIZE: ::core::ffi::c_int =
    16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_BUF_GROW_STEP: ::core::ffi::c_int =
    128 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_MAX_UNCOMPRESSED: ::core::ffi::c_int =
    512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_MAX_BUF_SIZE: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_DEFAULT: ::core::ffi::c_int = 10000 as ::core::ffi::c_int + GC_FIRST_ROOT;
pub const GC_THRESHOLD_STEP: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_MAX: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_TRIGGER: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const GC_HAS_DESTRUCTORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const Z_FROM_WEAKMAP_KEY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const Z_FROM_WEAKMAP: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut gc_collect_cycles: Option<unsafe extern "C" fn() -> ::core::ffi::c_int> = None;
static mut gc_globals: zend_gc_globals = _zend_gc_globals {
    buf: ::core::ptr::null::<gc_root_buffer>() as *mut gc_root_buffer,
    gc_enabled: false,
    gc_active: false,
    gc_protected: false,
    gc_full: false,
    unused: 0,
    first_unused: 0,
    gc_threshold: 0,
    buf_size: 0,
    num_roots: 0,
    gc_runs: 0,
    collected: 0,
    activated_at: 0,
    collector_time: 0,
    dtor_time: 0,
    free_time: 0,
    dtor_idx: 0,
    dtor_end: 0,
    dtor_fiber: ::core::ptr::null::<zend_fiber>() as *mut zend_fiber,
    dtor_fiber_running: false,
};
pub const GC_STACK_SEGMENT_SIZE: usize = ((4096 as ::core::ffi::c_int - ZEND_MM_OVERHEAD) as usize)
    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
    .wrapping_sub(2 as usize);
#[inline(never)]
unsafe extern "C" fn gc_stack_next(mut stack: *mut gc_stack) -> *mut gc_stack {
    if crate::zend_type_core::ptr_is_absent((*stack).next.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut segment: *mut gc_stack = (if 0 != 0 {
            if ::core::mem::size_of::<gc_stack>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<gc_stack>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<gc_stack>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<gc_stack>() as size_t)
        }) as *mut gc_stack;
        (*segment).prev = stack;
        (*segment).next = ::core::ptr::null_mut::<gc_stack>();
        (*stack).next = segment;
    }
    return (*stack).next;
}
#[inline(always)]
unsafe extern "C" fn gc_stack_push(
    mut stack: *mut *mut gc_stack,
    mut top: *mut size_t,
    mut ref_0: *mut zend_refcounted,
) {
    if (*top
        == ((4096 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_sub(2 as usize)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *stack = gc_stack_next(*stack);
        *top = 0 as size_t;
    }
    let fresh3 = *top;
    *top = (*top).wrapping_add(1);
    (**stack).data[fresh3 as usize] = ref_0;
}
#[inline(always)]
unsafe extern "C" fn gc_stack_pop(
    mut stack: *mut *mut gc_stack,
    mut top: *mut size_t,
) -> *mut zend_refcounted {
    if (*top == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (**stack).prev.is_null() {
            return ::core::ptr::null_mut::<zend_refcounted>();
        } else {
            *stack = (**stack).prev;
            *top = GC_STACK_SEGMENT_SIZE.wrapping_sub(1 as usize) as size_t;
            return (**stack).data[GC_STACK_SEGMENT_SIZE.wrapping_sub(1 as usize) as usize];
        }
    } else {
        *top = (*top).wrapping_sub(1);
        return (**stack).data[*top as usize];
    };
}
unsafe extern "C" fn gc_stack_free(mut stack: *mut gc_stack) {
    let mut p: *mut gc_stack = (*stack).next;
    while crate::zend_type_core::ptr_is_present(p.is_null()) {
        stack = (*p).next;
        _efree(p as *mut ::core::ffi::c_void);
        p = stack;
    }
}
#[inline(always)]
unsafe extern "C" fn gc_compress(mut idx: uint32_t) -> uint32_t {
    if (idx < (512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return idx;
    }
    return idx.wrapping_rem(GC_MAX_UNCOMPRESSED as uint32_t) | GC_MAX_UNCOMPRESSED as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn gc_decompress(
    mut ref_0: *mut zend_refcounted,
    mut idx: uint32_t,
) -> *mut gc_root_buffer {
    let mut root: *mut gc_root_buffer = gc_globals.buf.offset(idx as isize);
    if (((*root).ref_0 as uintptr_t & !(0x3 as ::core::ffi::c_int) as uintptr_t)
        as *mut ::core::ffi::c_void
        == ref_0 as *mut ::core::ffi::c_void) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return root;
    }
    loop {
        idx = idx.wrapping_add(GC_MAX_UNCOMPRESSED as uint32_t);
        root = gc_globals.buf.offset(idx as isize);
        if ((*root).ref_0 as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
            == ref_0 as *mut ::core::ffi::c_void
        {
            return root;
        }
    }
}
#[inline(always)]
unsafe extern "C" fn gc_fetch_unused() -> uint32_t {
    let mut idx: uint32_t = 0;
    let mut root: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    idx = gc_globals.unused;
    root = gc_globals.buf.offset(idx as isize);
    gc_globals.unused = ((*root).ref_0 as uintptr_t as uint32_t as usize)
        .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        as uint32_t;
    return idx;
}
#[inline(always)]
unsafe extern "C" fn gc_link_unused(mut root: *mut gc_root_buffer) {
    (*root).ref_0 = ((gc_globals.unused as usize)
        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        | GC_UNUSED as usize) as uintptr_t as *mut ::core::ffi::c_void
        as *mut zend_refcounted;
    gc_globals.unused = root.offset_from(gc_globals.buf) as ::core::ffi::c_long as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn gc_fetch_next_unused() -> uint32_t {
    let mut idx: uint32_t = 0;
    idx = gc_globals.first_unused;
    gc_globals.first_unused = gc_globals.first_unused.wrapping_add(1 as uint32_t);
    return idx;
}
#[inline(always)]
unsafe extern "C" fn gc_remove_from_roots(mut root: *mut gc_root_buffer) {
    gc_link_unused(root);
    gc_globals.num_roots = gc_globals.num_roots.wrapping_sub(1);
}
unsafe extern "C" fn root_buffer_dtor(mut gc_globals_0: *mut zend_gc_globals) {
    if crate::zend_type_core::ptr_is_present((*gc_globals_0).buf.is_null()) {
        free((*gc_globals_0).buf as *mut ::core::ffi::c_void);
        (*gc_globals_0).buf = ::core::ptr::null_mut::<gc_root_buffer>();
    }
}
unsafe extern "C" fn gc_globals_ctor_ex(mut gc_globals_0: *mut zend_gc_globals) {
    (*gc_globals_0).gc_enabled = 0 as ::core::ffi::c_int != 0;
    (*gc_globals_0).gc_active = 0 as ::core::ffi::c_int != 0;
    (*gc_globals_0).gc_protected = 1 as ::core::ffi::c_int != 0;
    (*gc_globals_0).gc_full = 0 as ::core::ffi::c_int != 0;
    (*gc_globals_0).buf = ::core::ptr::null_mut::<gc_root_buffer>();
    (*gc_globals_0).unused = GC_INVALID as uint32_t;
    (*gc_globals_0).first_unused = GC_INVALID as uint32_t;
    (*gc_globals_0).gc_threshold = GC_INVALID as uint32_t;
    (*gc_globals_0).buf_size = GC_INVALID as uint32_t;
    (*gc_globals_0).num_roots = 0 as uint32_t;
    (*gc_globals_0).gc_runs = 0 as uint32_t;
    (*gc_globals_0).collected = 0 as uint32_t;
    (*gc_globals_0).collector_time = 0 as zend_hrtime_t;
    (*gc_globals_0).dtor_time = 0 as zend_hrtime_t;
    (*gc_globals_0).free_time = 0 as zend_hrtime_t;
    (*gc_globals_0).activated_at = 0 as zend_hrtime_t;
    (*gc_globals_0).dtor_idx = GC_FIRST_ROOT as uint32_t;
    (*gc_globals_0).dtor_end = 0 as uint32_t;
    (*gc_globals_0).dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
    (*gc_globals_0).dtor_fiber_running = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn gc_globals_ctor() {
    gc_globals_ctor_ex(&raw mut gc_globals);
}
#[no_mangle]
pub unsafe extern "C" fn gc_globals_dtor() {
    root_buffer_dtor(&raw mut gc_globals);
}
#[no_mangle]
pub unsafe extern "C" fn gc_reset() {
    if crate::zend_type_core::ptr_is_present(gc_globals.buf.is_null()) {
        gc_globals.gc_active = 0 as ::core::ffi::c_int != 0;
        gc_globals.gc_protected = 0 as ::core::ffi::c_int != 0;
        gc_globals.gc_full = 0 as ::core::ffi::c_int != 0;
        gc_globals.unused = GC_INVALID as uint32_t;
        gc_globals.first_unused = GC_FIRST_ROOT as uint32_t;
        gc_globals.num_roots = 0 as uint32_t;
        gc_globals.gc_runs = 0 as uint32_t;
        gc_globals.collected = 0 as uint32_t;
        gc_globals.collector_time = 0 as zend_hrtime_t;
        gc_globals.dtor_time = 0 as zend_hrtime_t;
        gc_globals.free_time = 0 as zend_hrtime_t;
        gc_globals.dtor_idx = GC_FIRST_ROOT as uint32_t;
        gc_globals.dtor_end = 0 as uint32_t;
        gc_globals.dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
        gc_globals.dtor_fiber_running = false_0 != 0;
    }
    gc_globals.activated_at = zend_hrtime();
}
#[no_mangle]
pub unsafe extern "C" fn gc_enable(mut enable: bool) -> bool {
    let mut old_enabled: bool = gc_globals.gc_enabled;
    gc_globals.gc_enabled = enable;
    if enable as ::core::ffi::c_int != 0 && !old_enabled && crate::zend_type_core::ptr_is_absent(gc_globals.buf.is_null()) {
        gc_globals.buf = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(
                (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                    (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                ),
            )
        } else if 0 != 0 {
            if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                        (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                    ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                        (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                    ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                    (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                ),
            )
        }) as *mut gc_root_buffer;
        let ref mut fresh0 = (*gc_globals.buf.offset(0 as ::core::ffi::c_int as isize)).ref_0;
        *fresh0 = ::core::ptr::null_mut::<zend_refcounted>();
        gc_globals.buf_size = GC_DEFAULT_BUF_SIZE as uint32_t;
        gc_globals.gc_threshold = GC_THRESHOLD_DEFAULT as uint32_t;
        gc_reset();
    }
    return old_enabled;
}
#[no_mangle]
pub unsafe extern "C" fn gc_enabled() -> bool {
    return gc_globals.gc_enabled;
}
#[no_mangle]
pub unsafe extern "C" fn gc_protect(mut protect: bool) -> bool {
    let mut old_protected: bool = gc_globals.gc_protected;
    gc_globals.gc_protected = protect;
    return old_protected;
}
#[no_mangle]
pub unsafe extern "C" fn gc_protected() -> bool {
    return gc_globals.gc_protected;
}
unsafe extern "C" fn gc_grow_root_buffer() {
    let mut new_size: size_t = 0;
    if gc_globals.buf_size >= GC_MAX_BUF_SIZE as uint32_t {
        if !gc_globals.gc_full {
            zend_error(
                E_WARNING,
                b"GC buffer overflow (GC disabled)\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            gc_globals.gc_active = 1 as ::core::ffi::c_int != 0;
            gc_globals.gc_protected = 1 as ::core::ffi::c_int != 0;
            gc_globals.gc_full = 1 as ::core::ffi::c_int != 0;
            return;
        }
    }
    if gc_globals.buf_size < GC_BUF_GROW_STEP as uint32_t {
        new_size = gc_globals.buf_size.wrapping_mul(2 as uint32_t) as size_t;
    } else {
        new_size = gc_globals
            .buf_size
            .wrapping_add(GC_BUF_GROW_STEP as uint32_t) as size_t;
    }
    if new_size > GC_MAX_BUF_SIZE as size_t {
        new_size = GC_MAX_BUF_SIZE as size_t;
    }
    gc_globals.buf = (if 1 as ::core::ffi::c_int != 0 {
        __zend_realloc(
            gc_globals.buf as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(new_size),
        )
    } else {
        _erealloc(
            gc_globals.buf as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(new_size),
        )
    }) as *mut gc_root_buffer;
    gc_globals.buf_size = new_size as uint32_t;
}
unsafe extern "C" fn gc_adjust_threshold(mut count: ::core::ffi::c_int) {
    let mut new_threshold: uint32_t = 0;
    if count < GC_THRESHOLD_TRIGGER || gc_globals.num_roots >= gc_globals.gc_threshold {
        if gc_globals.gc_threshold < GC_THRESHOLD_MAX as uint32_t {
            new_threshold = gc_globals
                .gc_threshold
                .wrapping_add(GC_THRESHOLD_STEP as uint32_t);
            if new_threshold > GC_THRESHOLD_MAX as uint32_t {
                new_threshold = GC_THRESHOLD_MAX as uint32_t;
            }
            if new_threshold > gc_globals.buf_size {
                gc_grow_root_buffer();
            }
            if new_threshold <= gc_globals.buf_size {
                gc_globals.gc_threshold = new_threshold;
            }
        }
    } else if gc_globals.gc_threshold > GC_THRESHOLD_DEFAULT as uint32_t {
        new_threshold = gc_globals
            .gc_threshold
            .wrapping_sub(GC_THRESHOLD_STEP as uint32_t);
        if new_threshold < GC_THRESHOLD_DEFAULT as uint32_t {
            new_threshold = GC_THRESHOLD_DEFAULT as uint32_t;
        }
        gc_globals.gc_threshold = new_threshold;
    }
}
#[inline(never)]
unsafe extern "C" fn gc_possible_root_when_full(mut ref_0: *mut zend_refcounted) {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if gc_globals.gc_enabled as ::core::ffi::c_int != 0 && !gc_globals.gc_active {
        zend_gc_addref(&raw mut (*ref_0).gc);
        gc_adjust_threshold(gc_collect_cycles.expect("non-null function pointer")());
        if (zend_gc_delref(&raw mut (*ref_0).gc) == 0 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            rc_dtor_func(ref_0);
            return;
        } else if (zval_gc_info((*ref_0).gc.u.type_info) != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
    }
    if gc_globals.unused != GC_INVALID as uint32_t {
        idx = gc_fetch_unused();
    } else if (gc_globals.first_unused != gc_globals.buf_size) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !(gc_globals.first_unused != gc_globals.buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    newRoot = gc_globals.buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0x300000 as uint32_t) << GC_INFO_SHIFT;
    gc_globals.num_roots = gc_globals.num_roots.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn gc_possible_root(mut ref_0: *mut zend_refcounted) {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if gc_globals.gc_protected as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if (crate::zend_type_core::value_is_nonzero(gc_globals.unused)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        idx = gc_fetch_unused();
    } else if (gc_globals.first_unused < gc_globals.gc_threshold) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_possible_root_when_full(ref_0);
        return;
    }
    newRoot = gc_globals.buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0x300000 as uint32_t) << GC_INFO_SHIFT;
    gc_globals.num_roots = gc_globals.num_roots.wrapping_add(1);
}
unsafe extern "C" fn gc_extra_root(mut ref_0: *mut zend_refcounted) {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if (crate::zend_type_core::value_is_nonzero(gc_globals.unused)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        idx = gc_fetch_unused();
    } else if (gc_globals.first_unused != gc_globals.buf_size) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !(gc_globals.first_unused != gc_globals.buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    newRoot = gc_globals.buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx
            | ((*ref_0).gc.u.type_info & (0x300000 as uint32_t) << 10 as ::core::ffi::c_int)
                >> 10 as ::core::ffi::c_int)
            << GC_INFO_SHIFT;
    gc_globals.num_roots = gc_globals.num_roots.wrapping_add(1);
}
#[inline(never)]
unsafe extern "C" fn gc_remove_compressed(mut ref_0: *mut zend_refcounted, mut idx: uint32_t) {
    let mut root: *mut gc_root_buffer = gc_decompress(ref_0, idx);
    gc_remove_from_roots(root);
}
#[no_mangle]
pub unsafe extern "C" fn gc_remove_from_buffer(mut ref_0: *mut zend_refcounted) {
    let mut root: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut idx: uint32_t =
        ((*ref_0).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT) >> GC_INFO_SHIFT;
    !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
        == (0 as uint32_t) << GC_INFO_SHIFT);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | ((0 as ::core::ffi::c_int) << GC_INFO_SHIFT) as uint32_t;
    if (gc_globals.first_unused
        >= (512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_remove_compressed(ref_0, idx);
        return;
    }
    root = gc_globals.buf.offset(idx as isize);
    gc_remove_from_roots(root);
}
unsafe extern "C" fn gc_scan_black(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                table = ::core::ptr::null_mut::<zval>();
                len = 0;
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_object_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        let mut weakmap: *mut zval = zv.offset(1 as ::core::ffi::c_int as isize);
                        if (*entry).u1.type_info
                            & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                            != 0 as uint32_t
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            if (*(*weakmap).value.counted).gc.u.type_info
                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                if ((*(*weakmap).value.counted).gc.u.type_info
                                    & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                    >> GC_INFO_SHIFT
                                    == 0
                                {
                                    gc_extra_root((*weakmap).value.counted);
                                }
                            } else if (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                ref_0 = (*entry).value.counted;
                                zend_gc_addref(&raw mut (*ref_0).gc);
                                if !((*ref_0).gc.u.type_info
                                    & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT)
                                {
                                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                        as ::core::ffi::c_uint
                                        & !(GC_COLOR << GC_INFO_SHIFT))
                                        as uint32_t;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut *mut zval,
                                *mut ::core::ffi::c_int,
                            ) -> *mut HashTable,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut key: *mut zval = zv;
                        let mut entry_0: *mut zval =
                            (*zv.offset(1 as ::core::ffi::c_int as isize)).value.ptr as *mut zval;
                        if (*entry_0).u1.type_info
                            & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                            != 0 as uint32_t
                        {
                            let mut _z_0: *mut zval = entry_0;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            if (*(*key).value.counted).gc.u.type_info
                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                if ((*(*key).value.counted).gc.u.type_info
                                    & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                    >> GC_INFO_SHIFT
                                    == 0
                                {
                                    gc_extra_root((*key).value.counted);
                                }
                            } else if (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                ref_0 = (*entry_0).value.counted;
                                zend_gc_addref(&raw mut (*ref_0).gc);
                                if !((*ref_0).gc.u.type_info
                                    & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT)
                                {
                                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                        as ::core::ffi::c_uint
                                        & !(GC_COLOR << GC_INFO_SHIFT))
                                        as uint32_t;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                    current_block = 6552733771315600448;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_gc_addref(&raw mut (*ht).gc);
                        if !((*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ht).gc.u.type_info = ((*ht).gc.u.type_info as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_addref(&raw mut (*ref_0).gc);
                                    if !((*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 8454236078890312632;
                        } else {
                            current_block = 993425571616822999;
                        }
                    } else {
                        current_block = 993425571616822999;
                    }
                }
            } else {
                current_block = 6552733771315600448;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 8454236078890312632;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int
                & IS_TYPE_COLLECTABLE
                != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_addref(&raw mut (*ref_0).gc);
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    continue;
                } else {
                    current_block = 6552733771315600448;
                }
            } else {
                current_block = 6552733771315600448;
            }
        } else {
            current_block = 6552733771315600448;
        }
        match current_block {
            8454236078890312632 => {
                n = (*ht).nNumUsed;
                zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                if (*ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    current_block = 993425571616822999;
                } else {
                    p = zv as *mut Bucket;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_addref(&raw mut (*ref_0).gc);
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_addref(&raw mut (*ref_2).gc);
                                        if !((*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0 as uint32_t) << GC_INFO_SHIFT)
                                        {
                                            (*ref_2).gc.u.type_info = ((*ref_2).gc.u.type_info
                                                as ::core::ffi::c_uint
                                                & !(GC_COLOR << GC_INFO_SHIFT))
                                                as uint32_t;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue '_tail_call;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 6552733771315600448;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                6552733771315600448 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break '_tail_call;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 6552733771315600448;
                        continue;
                    }
                    if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                        != 0 as ::core::ffi::c_int
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_addref(&raw mut (*ref_0).gc);
                        if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_addref(&raw mut (*ref_1).gc);
                                    if !((*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_1).gc.u.type_info = ((*ref_1).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 993425571616822999;
                }
            }
        }
    }
}
unsafe extern "C" fn gc_mark_grey(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    's_20: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                table = ::core::ptr::null_mut::<zval>();
                len = 0;
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_object_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        let mut weakmap: *mut zval = zv.offset(1 as ::core::ffi::c_int as isize);
                        if (*entry).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                | (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry).value.counted;
                            if (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                zend_gc_delref(&raw mut (*ref_0).gc);
                            }
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut *mut zval,
                                *mut ::core::ffi::c_int,
                            ) -> *mut HashTable,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry_0: *mut zval = (*zv).value.ptr as *mut zval;
                        if (*entry_0).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            let mut _z_0: *mut zval = entry_0;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                | (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry_0).value.counted;
                            if (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                zend_gc_delref(&raw mut (*ref_0).gc);
                            }
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 682285036536613779;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_gc_delref(&raw mut (*ht).gc);
                        if !((*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ht).gc.u.type_info = (*ht).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_delref(&raw mut (*ref_0).gc);
                                    if !((*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 7760574910070014878;
                        } else {
                            current_block = 15462640364611497761;
                        }
                    } else {
                        current_block = 15462640364611497761;
                    }
                }
            } else {
                current_block = 682285036536613779;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 7760574910070014878;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int
                & IS_TYPE_COLLECTABLE
                != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_delref(&raw mut (*ref_0).gc);
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                        & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                        | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                    continue;
                } else {
                    current_block = 682285036536613779;
                }
            } else {
                current_block = 682285036536613779;
            }
        } else {
            current_block = 682285036536613779;
        }
        match current_block {
            7760574910070014878 => {
                n = (*ht).nNumUsed;
                if (*ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                    current_block = 15462640364611497761;
                } else {
                    p = (*ht).c2rust_unnamed.arData;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_delref(&raw mut (*ref_0).gc);
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_delref(&raw mut (*ref_2).gc);
                                        if !((*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                        {
                                            (*ref_2).gc.u.type_info = (*ref_2).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue 's_20;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 682285036536613779;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                682285036536613779 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break 's_20;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 682285036536613779;
                        continue;
                    }
                    if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                        != 0 as ::core::ffi::c_int
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_delref(&raw mut (*ref_0).gc);
                        if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_delref(&raw mut (*ref_1).gc);
                                    if !((*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_1).gc.u.type_info = (*ref_1).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 15462640364611497761;
                }
            }
        }
    }
}
unsafe extern "C" fn gc_compact() {
    if gc_globals.num_roots.wrapping_add(GC_FIRST_ROOT as uint32_t) != gc_globals.first_unused {
        if crate::zend_type_core::value_is_nonzero(gc_globals.num_roots) {
            let mut free_0: *mut gc_root_buffer =
                gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
            let mut scan: *mut gc_root_buffer = gc_globals
                .buf
                .offset(gc_globals.first_unused.wrapping_sub(1 as uint32_t) as isize);
            let mut end: *mut gc_root_buffer = gc_globals.buf.offset(gc_globals.num_roots as isize);
            let mut idx: uint32_t = 0;
            let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
            while free_0 < scan {
                while !((*free_0).ref_0 as uintptr_t & GC_BITS as uintptr_t
                    == GC_UNUSED as uintptr_t)
                {
                    free_0 = free_0.offset(1);
                }
                while (*scan).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_UNUSED as uintptr_t {
                    scan = scan.offset(-1);
                }
                if !(scan > free_0) {
                    continue;
                }
                p = (*scan).ref_0;
                (*free_0).ref_0 = p;
                p = (p as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
                    as *mut zend_refcounted;
                idx = gc_compress(
                    free_0.offset_from(gc_globals.buf) as ::core::ffi::c_long as uint32_t
                );
                (*p).gc.u.type_info = (*p).gc.u.type_info
                    & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
                    | (idx
                        | ((*p).gc.u.type_info
                            & (0x300000 as uint32_t) << 10 as ::core::ffi::c_int)
                            >> 10 as ::core::ffi::c_int)
                        << GC_INFO_SHIFT;
                free_0 = free_0.offset(1);
                scan = scan.offset(-1);
                if scan <= end {
                    break;
                }
            }
        }
        gc_globals.unused = GC_INVALID as uint32_t;
        gc_globals.first_unused = gc_globals.num_roots.wrapping_add(GC_FIRST_ROOT as uint32_t);
    }
}
unsafe extern "C" fn gc_mark_roots(mut stack: *mut gc_stack) {
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut last: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    gc_compact();
    current = gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
    last = gc_globals.buf.offset(gc_globals.first_unused as isize);
    while current != last {
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x300000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                gc_mark_grey((*current).ref_0, stack);
            }
        }
        current = current.offset(1);
    }
}
unsafe extern "C" fn gc_scan(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
            == (0x100000 as uint32_t) << GC_INFO_SHIFT
        {
            if zend_gc_refcount(&raw mut (*ref_0).gc) > 0 as uint32_t {
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    if crate::zend_type_core::ptr_is_absent((*_stack).next.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        gc_stack_next(_stack);
                    }
                    (*(*_stack).next).prev = ::core::ptr::null_mut::<gc_stack>();
                    gc_scan_black(ref_0, (*_stack).next);
                    (*(*_stack).next).prev = _stack;
                }
            } else {
                if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                    obj = ref_0 as *mut zend_object;
                    if (zval_gc_flags((*ref_0).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        table = ::core::ptr::null_mut::<zval>();
                        len = 0;
                        if (zval_gc_flags((*obj).gc.u.type_info)
                            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                            n = len as uint32_t;
                            zv = table;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                                if (*entry).u1.type_info
                                    & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                                    != 0 as uint32_t
                                {
                                    ref_0 = (*entry).value.counted;
                                    if (*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                        }
                        ht = (*(*obj).handlers)
                            .get_gc
                            .expect("non-null function pointer")(
                            obj, &raw mut table, &raw mut len
                        );
                        n = len as uint32_t;
                        zv = table;
                        if crate::zend_type_core::ptr_is_present(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            if (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ht).gc.u.type_info = (*ht).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(
                                    &raw mut _stack,
                                    &raw mut _top,
                                    ht as *mut zend_refcounted,
                                );
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        ref_0 = (*zv).value.counted;
                                        if (*ref_0).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                        }
                                    }
                                    zv = zv.offset(1);
                                    n = n.wrapping_sub(1);
                                }
                                current_block = 14712076381794077510;
                            } else {
                                current_block = 9353995356876505083;
                            }
                        } else {
                            current_block = 9353995356876505083;
                        }
                    } else {
                        current_block = 12400209336519961529;
                    }
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
                    ht = ref_0 as *mut HashTable;
                    current_block = 14712076381794077510;
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int
                    == IS_REFERENCE
                {
                    if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int
                        & IS_TYPE_COLLECTABLE
                        != 0 as ::core::ffi::c_int
                    {
                        ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                            continue;
                        } else {
                            current_block = 12400209336519961529;
                        }
                    } else {
                        current_block = 12400209336519961529;
                    }
                } else {
                    current_block = 12400209336519961529;
                }
                match current_block {
                    12400209336519961529 => {}
                    _ => {
                        match current_block {
                            14712076381794077510 => {
                                n = (*ht).nNumUsed;
                                if (*ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                                    current_block = 9353995356876505083;
                                } else {
                                    p = (*ht).c2rust_unnamed.arData;
                                    while crate::zend_type_core::value_is_nonzero(n) {
                                        zv = &raw mut (*p).val as *mut zval;
                                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                            zv = (*zv).value.zv as *mut zval;
                                        }
                                        if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                            & IS_TYPE_COLLECTABLE
                                            != 0 as ::core::ffi::c_int
                                        {
                                            ref_0 = (*zv).value.counted;
                                            if (*ref_0).gc.u.type_info
                                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                            {
                                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                                p = p.offset(1);
                                                loop {
                                                    n = n.wrapping_sub(1);
                                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                        break;
                                                    }
                                                    zv = &raw mut (*p).val as *mut zval;
                                                    if zval_get_type(zv) as ::core::ffi::c_int
                                                        == IS_INDIRECT
                                                    {
                                                        zv = (*zv).value.zv as *mut zval;
                                                    }
                                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                                        & IS_TYPE_COLLECTABLE
                                                        != 0 as ::core::ffi::c_int
                                                    {
                                                        let mut ref_2: *mut zend_refcounted =
                                                            (*zv).value.counted;
                                                        if (*ref_2).gc.u.type_info
                                                            & (GC_COLOR as uint32_t)
                                                                << GC_INFO_SHIFT
                                                            == (0x200000 as uint32_t)
                                                                << GC_INFO_SHIFT
                                                        {
                                                            (*ref_2).gc.u.type_info =
                                                                (*ref_2).gc.u.type_info
                                                                    & !((GC_COLOR as uint32_t)
                                                                        << GC_INFO_SHIFT)
                                                                    | (0x100000 as uint32_t)
                                                                        << GC_INFO_SHIFT;
                                                            gc_stack_push(
                                                                &raw mut _stack,
                                                                &raw mut _top,
                                                                ref_2,
                                                            );
                                                        }
                                                    }
                                                    p = p.offset(1);
                                                }
                                                continue '_tail_call;
                                            }
                                        }
                                        p = p.offset(1);
                                        n = n.wrapping_sub(1);
                                    }
                                    current_block = 12400209336519961529;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            12400209336519961529 => {}
                            _ => {
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        ref_0 = (*zv).value.counted;
                                        if (*ref_0).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                            zv = zv.offset(1);
                                            loop {
                                                n = n.wrapping_sub(1);
                                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                    break;
                                                }
                                                if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                                    & IS_TYPE_COLLECTABLE
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    let mut ref_1: *mut zend_refcounted =
                                                        (*zv).value.counted;
                                                    if (*ref_1).gc.u.type_info
                                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                                    {
                                                        (*ref_1).gc.u.type_info =
                                                            (*ref_1).gc.u.type_info
                                                                & !((GC_COLOR as uint32_t)
                                                                    << GC_INFO_SHIFT)
                                                                | (0x100000 as uint32_t)
                                                                    << GC_INFO_SHIFT;
                                                        gc_stack_push(
                                                            &raw mut _stack,
                                                            &raw mut _top,
                                                            ref_1,
                                                        );
                                                    }
                                                }
                                                zv = zv.offset(1);
                                            }
                                            continue '_tail_call;
                                        }
                                    }
                                    zv = zv.offset(1);
                                    n = n.wrapping_sub(1);
                                }
                            }
                        }
                    }
                }
            }
        }
        ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
        if crate::zend_type_core::ptr_is_absent(ref_0.is_null()) {
            break;
        }
    }
}
unsafe extern "C" fn gc_scan_roots(mut stack: *mut gc_stack) {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    idx = GC_FIRST_ROOT as uint32_t;
    end = gc_globals.first_unused;
    while idx != end {
        current = gc_globals.buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x200000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                gc_scan((*current).ref_0, stack);
            }
        }
        idx = idx.wrapping_add(1);
    }
    while idx != gc_globals.first_unused {
        current = gc_globals.buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x200000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                gc_scan((*current).ref_0, stack);
            }
        }
        idx = idx.wrapping_add(1);
    }
}
unsafe extern "C" fn gc_add_garbage(mut ref_0: *mut zend_refcounted) {
    let mut idx: uint32_t = 0;
    let mut buf: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if gc_globals.unused != GC_INVALID as uint32_t {
        idx = gc_fetch_unused();
    } else if gc_globals.first_unused != gc_globals.buf_size {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !(gc_globals.first_unused != gc_globals.buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    buf = gc_globals.buf.offset(idx as isize);
    (*buf).ref_0 = (ref_0 as uintptr_t | GC_GARBAGE as uintptr_t) as *mut ::core::ffi::c_void
        as *mut zend_refcounted;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0 as uint32_t) << GC_INFO_SHIFT;
    gc_globals.num_roots = gc_globals.num_roots.wrapping_add(1);
}
unsafe extern "C" fn gc_collect_white(
    mut ref_0: *mut zend_refcounted,
    mut flags: *mut uint32_t,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut len: ::core::ffi::c_int = 0;
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int != IS_REFERENCE {
            count += 1;
        }
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                len = 0;
                table = ::core::ptr::null_mut::<zval>();
                if zval_gc_info((*ref_0).gc.u.type_info) == 0 {
                    gc_add_garbage(ref_0);
                }
                if crate::zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t)
                    && ((*(*obj).handlers).dtor_obj
                        != Some(
                            zend_objects_destroy_object
                                as unsafe extern "C" fn(*mut zend_object) -> (),
                        )
                        || !(*(*obj).ce).destructor.is_null())
                {
                    *flags |= GC_HAS_DESTRUCTORS as uint32_t;
                }
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        if (*entry).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                            && (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                != 0
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            let mut _z_0: *mut zval = entry;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry).value.counted;
                            zend_gc_addref(&raw mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut *mut zval,
                                *mut ::core::ffi::c_int,
                            ) -> *mut HashTable,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_weakmap_get_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry_0: *mut zval = (*zv).value.ptr as *mut zval;
                        if (*entry_0).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                            && (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                != 0
                        {
                            let mut _z_1: *mut zval = entry_0;
                            (*_z_1).u1.type_info = (*_z_1).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            let mut _z_2: *mut zval = entry_0;
                            (*_z_2).u1.type_info = (*_z_2).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry_0).value.counted;
                            zend_gc_addref(&raw mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 4336400920984000997;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        zend_gc_addref(&raw mut (*ht).gc);
                        if (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ht).gc.u.type_info = ((*ht).gc.u.type_info as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            if zval_gc_info((*ht).gc.u.type_info) == 0 {
                                gc_add_garbage(ht as *mut zend_refcounted);
                            }
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_addref(&raw mut (*ref_0).gc);
                                    if (*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 11697225552146246054;
                        } else {
                            current_block = 9705665520141849625;
                        }
                    } else {
                        current_block = 9705665520141849625;
                    }
                }
            } else {
                current_block = 4336400920984000997;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            if zval_gc_info((*ref_0).gc.u.type_info) == 0 {
                gc_add_garbage(ref_0);
            }
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 11697225552146246054;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int
                & IS_TYPE_COLLECTABLE
                != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_addref(&raw mut (*ref_0).gc);
                if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0x100000 as uint32_t) << GC_INFO_SHIFT
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    continue;
                } else {
                    current_block = 4336400920984000997;
                }
            } else {
                current_block = 4336400920984000997;
            }
        } else {
            current_block = 4336400920984000997;
        }
        match current_block {
            11697225552146246054 => {
                n = (*ht).nNumUsed;
                if (*ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                    current_block = 9705665520141849625;
                } else {
                    p = (*ht).c2rust_unnamed.arData;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_addref(&raw mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_addref(&raw mut (*ref_2).gc);
                                        if (*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_2).gc.u.type_info = ((*ref_2).gc.u.type_info
                                                as ::core::ffi::c_uint
                                                & !(GC_COLOR << GC_INFO_SHIFT))
                                                as uint32_t;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue '_tail_call;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 4336400920984000997;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                4336400920984000997 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break '_tail_call;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 4336400920984000997;
                        continue;
                    }
                    if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                        != 0 as ::core::ffi::c_int
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_addref(&raw mut (*ref_0).gc);
                        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_addref(&raw mut (*ref_1).gc);
                                    if (*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_1).gc.u.type_info = ((*ref_1).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 9705665520141849625;
                }
            }
        }
    }
    return count;
}
unsafe extern "C" fn gc_collect_roots(
    mut flags: *mut uint32_t,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut ref_0: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current: *mut gc_root_buffer = gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
    let mut last: *mut gc_root_buffer = gc_globals.buf.offset(gc_globals.first_unused as isize);
    while current != last {
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
                    | ((0 as ::core::ffi::c_int) << GC_INFO_SHIFT) as uint32_t;
                gc_remove_from_roots(current);
            }
        }
        current = current.offset(1);
    }
    gc_compact();
    idx = GC_FIRST_ROOT as uint32_t;
    end = gc_globals.first_unused;
    while idx != end {
        current = gc_globals.buf.offset(idx as isize);
        ref_0 = (*current).ref_0;
        (*current).ref_0 = (ref_0 as uintptr_t | GC_GARBAGE as uintptr_t)
            as *mut ::core::ffi::c_void as *mut zend_refcounted;
        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
            == (0x100000 as uint32_t) << GC_INFO_SHIFT
        {
            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                & !(GC_COLOR << GC_INFO_SHIFT)) as uint32_t;
            count += gc_collect_white(ref_0, flags, stack);
        }
        idx = idx.wrapping_add(1);
    }
    return count;
}
unsafe extern "C" fn gc_remove_nested_data_from_buffer(
    mut ref_0: *mut zend_refcounted,
    mut root: *mut gc_root_buffer,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut len: ::core::ffi::c_int = 0;
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if crate::zend_type_core::ptr_is_present(root.is_null()) {
            root = ::core::ptr::null_mut::<gc_root_buffer>();
            count += 1;
            current_block = 15904375183555213903;
        } else if ((*ref_0).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
            >> GC_INFO_SHIFT
            != 0 as uint32_t
            && (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0 as uint32_t) << GC_INFO_SHIFT
        {
            let mut _p: *mut zend_refcounted = ref_0;
            if crate::zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                gc_remove_from_buffer(_p);
            }
            count += 1;
            current_block = 15904375183555213903;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int
                & IS_TYPE_COLLECTABLE
                != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                continue;
            } else {
                current_block = 5025420249633243896;
            }
        } else {
            current_block = 5025420249633243896;
        }
        match current_block {
            15904375183555213903 => {
                if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                    obj = ref_0 as *mut zend_object;
                    if (zval_gc_flags((*ref_0).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        len = 0;
                        table = ::core::ptr::null_mut::<zval>();
                        if (zval_gc_flags((*obj).gc.u.type_info)
                            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                            n = len as uint32_t;
                            zv = table;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                                if (*entry).u1.type_info
                                    & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                                    != 0 as uint32_t
                                {
                                    ref_0 = (*entry).value.counted;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                        }
                        ht = (*(*obj).handlers)
                            .get_gc
                            .expect("non-null function pointer")(
                            obj, &raw mut table, &raw mut len
                        );
                        n = len as uint32_t;
                        zv = table;
                        if crate::zend_type_core::ptr_is_present(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if (*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                                    != 0 as ::core::ffi::c_int
                                {
                                    ref_0 = (*zv).value.counted;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            if ((*ht).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                >> GC_INFO_SHIFT
                                != 0 as uint32_t
                                && (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT
                            {
                                let mut _p_0: *mut zend_refcounted = ht as *mut zend_refcounted;
                                if crate::zend_type_core::flags_any_set((*_p_0).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                                    gc_remove_from_buffer(_p_0);
                                }
                            }
                            current_block = 7217346984712062628;
                        } else {
                            current_block = 3689906465960840878;
                        }
                    } else {
                        current_block = 5025420249633243896;
                    }
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
                    ht = ref_0 as *mut zend_array as *mut HashTable;
                    current_block = 7217346984712062628;
                } else {
                    current_block = 5025420249633243896;
                }
                match current_block {
                    5025420249633243896 => {}
                    _ => {
                        match current_block {
                            7217346984712062628 => {
                                n = (*ht).nNumUsed;
                                if (*ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                                    current_block = 3689906465960840878;
                                } else {
                                    p = (*ht).c2rust_unnamed.arData;
                                    while crate::zend_type_core::value_is_nonzero(n) {
                                        zv = &raw mut (*p).val as *mut zval;
                                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                            zv = (*zv).value.zv as *mut zval;
                                        }
                                        if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                            & IS_TYPE_COLLECTABLE
                                            != 0 as ::core::ffi::c_int
                                        {
                                            ref_0 = (*zv).value.counted;
                                            p = p.offset(1);
                                            loop {
                                                n = n.wrapping_sub(1);
                                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                    break;
                                                }
                                                zv = &raw mut (*p).val as *mut zval;
                                                if zval_get_type(zv) as ::core::ffi::c_int
                                                    == IS_INDIRECT
                                                {
                                                    zv = (*zv).value.zv as *mut zval;
                                                }
                                                if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                                    & IS_TYPE_COLLECTABLE
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    let mut ref_2: *mut zend_refcounted =
                                                        (*zv).value.counted;
                                                    gc_stack_push(
                                                        &raw mut _stack,
                                                        &raw mut _top,
                                                        ref_2,
                                                    );
                                                }
                                                p = p.offset(1);
                                            }
                                            continue '_tail_call;
                                        } else {
                                            p = p.offset(1);
                                            n = n.wrapping_sub(1);
                                        }
                                    }
                                    current_block = 5025420249633243896;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            5025420249633243896 => {}
                            _ => {
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                        & IS_TYPE_COLLECTABLE
                                        != 0 as ::core::ffi::c_int
                                    {
                                        ref_0 = (*zv).value.counted;
                                        zv = zv.offset(1);
                                        loop {
                                            n = n.wrapping_sub(1);
                                            if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                break;
                                            }
                                            if (*zv).u1.v.type_flags as ::core::ffi::c_int
                                                & IS_TYPE_COLLECTABLE
                                                != 0 as ::core::ffi::c_int
                                            {
                                                let mut ref_1: *mut zend_refcounted =
                                                    (*zv).value.counted;
                                                gc_stack_push(
                                                    &raw mut _stack,
                                                    &raw mut _top,
                                                    ref_1,
                                                );
                                            }
                                            zv = zv.offset(1);
                                        }
                                        continue '_tail_call;
                                    } else {
                                        zv = zv.offset(1);
                                        n = n.wrapping_sub(1);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
        if crate::zend_type_core::ptr_is_absent(ref_0.is_null()) {
            break;
        }
    }
    return count;
}
unsafe extern "C" fn gc_create_destructor_fiber_error() -> ! {
    zend_error_noreturn(
        E_ERROR,
        b"Unable to create destructor fiber\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn gc_start_destructor_fiber_error() -> ! {
    zend_error_noreturn(
        E_ERROR,
        b"Unable to start destructor fiber\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[inline(always)]
unsafe extern "C" fn gc_call_destructors(
    mut idx: uint32_t,
    mut end: uint32_t,
    mut fiber: *mut zend_fiber,
) -> zend_result {
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    while idx != end {
        current = gc_globals.buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_DTOR_GARBAGE as uintptr_t {
            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
                as *mut zend_refcounted;
            (*current).ref_0 = p;
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*p).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t) {
                if crate::zend_type_core::ptr_is_present(fiber.is_null()) {
                    gc_globals.dtor_idx = idx;
                }
                let mut obj: *mut zend_object = p as *mut zend_object;
                (*obj).gc.u.type_info |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
                zend_gc_addref(&raw mut (*obj).gc);
                (*(*obj).handlers)
                    .dtor_obj
                    .expect("non-null function pointer")(obj);
                zend_gc_delref(&raw mut (*obj).gc);
                if (crate::zend_type_core::ptr_is_present(fiber.is_null()) && gc_globals.dtor_fiber != fiber) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    gc_check_possible_root(&raw mut (*obj).gc as *mut zend_refcounted);
                    return FAILURE;
                }
            }
        }
        idx = idx.wrapping_add(1);
    }
    return SUCCESS;
}
unsafe extern "C" fn gc_create_destructor_fiber() -> *mut zend_fiber {
    let mut zobj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (object_init_ex(&raw mut zobj, zend_ce_fiber) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_create_destructor_fiber_error();
    }
    fiber = zobj.value.obj as *mut zend_fiber;
    (*fiber).fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    (*fiber).fci_cache.function_handler = &raw mut gc_destructor_fiber as *mut zend_function;
    gc_globals.dtor_fiber = fiber;
    if (zend_fiber_start(fiber, ::core::ptr::null_mut::<zval>()) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_start_destructor_fiber_error();
    }
    return fiber;
}
unsafe extern "C" fn remember_prev_exception(mut prev_exception: *mut *mut zend_object) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        if crate::zend_type_core::ptr_is_present((*prev_exception).is_null()) {
            zend_exception_set_previous(executor_globals.exception, *prev_exception);
        }
        *prev_exception = executor_globals.exception;
        executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    }
}
#[inline(never)]
unsafe extern "C" fn gc_call_destructors_in_fiber(mut end: uint32_t) {
    let mut fiber: *mut zend_fiber = gc_globals.dtor_fiber;
    gc_globals.dtor_idx = GC_FIRST_ROOT as uint32_t;
    gc_globals.dtor_end = gc_globals.first_unused;
    let mut exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut opline_before_exception: *const zend_op = executor_globals.opline_before_exception;
    remember_prev_exception(&raw mut exception);
    let mut old_exception: *mut zend_object = exception;
    if crate::zend_type_core::ptr_is_absent(fiber.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        fiber = gc_create_destructor_fiber();
    } else {
        zend_fiber_resume(
            fiber,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<zval>(),
        );
    }
    remember_prev_exception(&raw mut exception);
    while gc_globals.dtor_fiber_running as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        gc_globals.dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
        gc_globals.dtor_idx = gc_globals.dtor_idx.wrapping_add(1);
        zend_object_release(&raw mut (*fiber).std);
        remember_prev_exception(&raw mut exception);
        fiber = gc_create_destructor_fiber();
        remember_prev_exception(&raw mut exception);
    }
    executor_globals.exception = exception;
    executor_globals.opline_before_exception = opline_before_exception;
    if crate::zend_type_core::ptr_is_present(exception.is_null())
        && crate::zend_type_core::ptr_is_absent(old_exception.is_null())
        && crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
        && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
        && (*(*executor_globals.current_execute_data).func)
            .common
            .type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION
    {
        zend_rethrow_exception(executor_globals.current_execute_data as *mut zend_execute_data);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_gc_collect_cycles() -> ::core::ffi::c_int {
    let mut total_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut should_rerun_gc: bool = 0 as ::core::ffi::c_int != 0;
    let mut did_rerun_gc: bool = 0 as ::core::ffi::c_int != 0;
    let mut start_time: zend_hrtime_t = zend_hrtime();
    if crate::zend_type_core::value_is_nonzero(gc_globals.num_roots) && !gc_globals.gc_active {
        zend_gc_remove_root_tmpvars();
    }
    loop {
        if crate::zend_type_core::value_is_nonzero(gc_globals.num_roots) {
            let mut count: ::core::ffi::c_int = 0;
            let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
            let mut last: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
            let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
            let mut gc_flags: uint32_t = 0 as uint32_t;
            let mut idx: uint32_t = 0;
            let mut end: uint32_t = 0;
            let mut stack: gc_stack = _gc_stack {
                prev: ::core::ptr::null_mut::<gc_stack>(),
                next: ::core::ptr::null_mut::<gc_stack>(),
                data: [::core::ptr::null_mut::<zend_refcounted>(); 510],
            };
            stack.prev = ::core::ptr::null_mut::<gc_stack>();
            stack.next = ::core::ptr::null_mut::<gc_stack>();
            if gc_globals.gc_active {
                gc_globals.collector_time = gc_globals
                    .collector_time
                    .wrapping_add(zend_hrtime().wrapping_sub(start_time));
                return 0 as ::core::ffi::c_int;
            }
            gc_globals.gc_runs = gc_globals.gc_runs.wrapping_add(1);
            gc_globals.gc_active = 1 as ::core::ffi::c_int != 0;
            gc_mark_roots(&raw mut stack);
            gc_scan_roots(&raw mut stack);
            count = gc_collect_roots(&raw mut gc_flags, &raw mut stack);
            if crate::zend_type_core::value_is_zero(gc_globals.num_roots) {
                gc_stack_free(&raw mut stack);
                gc_globals.gc_active = 0 as ::core::ffi::c_int != 0;
                break;
            } else {
                end = gc_globals.first_unused;
                if crate::zend_type_core::flags_any_set(gc_flags, GC_HAS_DESTRUCTORS as uint32_t) {
                    should_rerun_gc = 1 as ::core::ffi::c_int != 0;
                    idx = GC_FIRST_ROOT as uint32_t;
                    current = gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
                    while idx != end {
                        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                            == GC_GARBAGE as uintptr_t
                        {
                            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT
                                && zval_gc_flags((*p).gc.u.type_info)
                                    & IS_OBJ_DESTRUCTOR_CALLED as uint32_t
                                    == 0
                            {
                                let mut obj: *mut zend_object = p as *mut zend_object;
                                if (*(*obj).handlers).dtor_obj
                                    != Some(
                                        zend_objects_destroy_object
                                            as unsafe extern "C" fn(*mut zend_object) -> (),
                                    )
                                    || !(*(*obj).ce).destructor.is_null()
                                {
                                    (*current).ref_0 = (obj as uintptr_t
                                        | GC_DTOR_GARBAGE as uintptr_t)
                                        as *mut ::core::ffi::c_void
                                        as *mut zend_refcounted;
                                    (*obj).gc.u.type_info = (*obj).gc.u.type_info
                                        & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                        | (0x300000 as uint32_t) << GC_INFO_SHIFT;
                                } else {
                                    (*obj).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                                        << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                            }
                        }
                        current = current.offset(1);
                        idx = idx.wrapping_add(1);
                    }
                    idx = GC_FIRST_ROOT as uint32_t;
                    current = gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
                    while idx != end {
                        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                            == GC_DTOR_GARBAGE as uintptr_t
                        {
                            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            count -= gc_remove_nested_data_from_buffer(p, current, &raw mut stack);
                        }
                        current = current.offset(1);
                        idx = idx.wrapping_add(1);
                    }
                    let mut dtor_start_time: zend_hrtime_t = zend_hrtime();
                    if crate::zend_type_core::ptr_is_absent(executor_globals.active_fiber.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        gc_call_destructors(
                            GC_FIRST_ROOT as uint32_t,
                            end,
                            ::core::ptr::null_mut::<zend_fiber>(),
                        );
                    } else {
                        gc_call_destructors_in_fiber(end);
                    }
                    gc_globals.dtor_time = gc_globals
                        .dtor_time
                        .wrapping_add(zend_hrtime().wrapping_sub(dtor_start_time));
                    if gc_globals.gc_protected {
                        zend_get_gc_buffer_release();
                        gc_globals.collector_time = gc_globals
                            .collector_time
                            .wrapping_add(zend_hrtime().wrapping_sub(start_time));
                        return 0 as ::core::ffi::c_int;
                    }
                }
                gc_stack_free(&raw mut stack);
                let mut free_start_time: zend_hrtime_t = zend_hrtime();
                idx = GC_FIRST_ROOT as uint32_t;
                while idx != end {
                    current = gc_globals.buf.offset(idx as isize);
                    if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                        == GC_GARBAGE as uintptr_t
                    {
                        p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                            as *mut ::core::ffi::c_void
                            as *mut zend_refcounted;
                        if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                            let mut obj_0: *mut zend_object = p as *mut zend_object;
                            let ref mut fresh1 = *executor_globals
                                .objects_store
                                .object_buckets
                                .offset((*obj_0).handle as isize);
                            *fresh1 = (obj_0 as uintptr_t | OBJ_BUCKET_INVALID as uintptr_t)
                                as *mut zend_object;
                            (*obj_0).gc.u.type_info = GC_NULL as uint32_t
                                | (*obj_0).gc.u.type_info & !GC_TYPE_MASK as uint32_t;
                            (*current).ref_0 = ((obj_0 as *mut ::core::ffi::c_char)
                                .offset(-((*(*obj_0).handlers).offset as isize))
                                as uintptr_t
                                | GC_GARBAGE as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            if zval_gc_flags((*obj_0).gc.u.type_info)
                                & IS_OBJ_FREE_CALLED as uint32_t
                                == 0
                            {
                                (*obj_0).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                                zend_gc_addref(&raw mut (*obj_0).gc);
                                (*(*obj_0).handlers)
                                    .free_obj
                                    .expect("non-null function pointer")(
                                    obj_0
                                );
                                zend_gc_delref(&raw mut (*obj_0).gc);
                            }
                            let ref mut fresh2 = *executor_globals
                                .objects_store
                                .object_buckets
                                .offset((*obj_0).handle as isize);
                            *fresh2 = ((executor_globals.objects_store.free_list_head as uintptr_t)
                                << 1 as ::core::ffi::c_int
                                | OBJ_BUCKET_INVALID as uintptr_t)
                                as *mut zend_object;
                            executor_globals.objects_store.free_list_head =
                                (*obj_0).handle as ::core::ffi::c_int;
                        } else if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int
                            == IS_ARRAY
                        {
                            let mut arr: *mut zend_array = p as *mut zend_array;
                            (*arr).gc.u.type_info = GC_NULL as uint32_t
                                | (*arr).gc.u.type_info & !GC_TYPE_MASK as uint32_t;
                            zend_hash_destroy(arr as *mut HashTable);
                        }
                    }
                    idx = idx.wrapping_add(1);
                }
                current = gc_globals.buf.offset(1 as ::core::ffi::c_int as isize);
                last = gc_globals.buf.offset(end as isize);
                while current != last {
                    if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                        == GC_GARBAGE as uintptr_t
                    {
                        p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                            as *mut ::core::ffi::c_void
                            as *mut zend_refcounted;
                        gc_link_unused(current);
                        gc_globals.num_roots = gc_globals.num_roots.wrapping_sub(1);
                        _efree(p as *mut ::core::ffi::c_void);
                    }
                    current = current.offset(1);
                }
                gc_globals.free_time = gc_globals
                    .free_time
                    .wrapping_add(zend_hrtime().wrapping_sub(free_start_time));
                gc_globals.collected = gc_globals.collected.wrapping_add(count as uint32_t);
                total_count += count;
                gc_globals.gc_active = 0 as ::core::ffi::c_int != 0;
            }
        }
        gc_compact();
        if !(should_rerun_gc as ::core::ffi::c_int != 0 && !did_rerun_gc) {
            break;
        }
        did_rerun_gc = 1 as ::core::ffi::c_int != 0;
    }
    zend_get_gc_buffer_release();
    gc_globals.gc_active = 1 as ::core::ffi::c_int != 0;
    zend_gc_check_root_tmpvars();
    gc_globals.gc_active = 0 as ::core::ffi::c_int != 0;
    gc_globals.collector_time = gc_globals
        .collector_time
        .wrapping_add(zend_hrtime().wrapping_sub(start_time));
    return total_count;
}
#[no_mangle]
pub unsafe extern "C" fn zend_gc_get_status(mut status: *mut zend_gc_status) {
    (*status).active = gc_globals.gc_active;
    (*status).gc_protected = gc_globals.gc_protected;
    (*status).full = gc_globals.gc_full;
    (*status).runs = gc_globals.gc_runs;
    (*status).collected = gc_globals.collected;
    (*status).threshold = gc_globals.gc_threshold;
    (*status).buf_size = gc_globals.buf_size;
    (*status).num_roots = gc_globals.num_roots;
    (*status).application_time = zend_hrtime().wrapping_sub(gc_globals.activated_at);
    (*status).collector_time = gc_globals.collector_time;
    (*status).dtor_time = gc_globals.dtor_time;
    (*status).free_time = gc_globals.free_time;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer {
    let mut gc_buffer: *mut zend_get_gc_buffer = &raw mut executor_globals.get_gc_buffer;
    (*gc_buffer).cur = (*gc_buffer).start;
    return gc_buffer;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_gc_buffer_grow(mut gc_buffer: *mut zend_get_gc_buffer) {
    let mut old_capacity: size_t =
        (*gc_buffer).end.offset_from((*gc_buffer).start) as ::core::ffi::c_long as size_t;
    let mut new_capacity: size_t = if crate::zend_type_core::value_is_zero(old_capacity) {
        64 as size_t
    } else {
        old_capacity.wrapping_mul(2 as size_t)
    };
    (*gc_buffer).start = _erealloc(
        (*gc_buffer).start as *mut ::core::ffi::c_void,
        new_capacity.wrapping_mul(::core::mem::size_of::<zval>() as size_t),
    ) as *mut zval;
    (*gc_buffer).end = (*gc_buffer).start.offset(new_capacity as isize);
    (*gc_buffer).cur = (*gc_buffer).start.offset(old_capacity as isize);
}
unsafe extern "C" fn zend_get_gc_buffer_release() {
    let mut gc_buffer: *mut zend_get_gc_buffer = &raw mut executor_globals.get_gc_buffer;
    _efree((*gc_buffer).start as *mut ::core::ffi::c_void);
    (*gc_buffer).cur = ::core::ptr::null_mut::<zval>();
    (*gc_buffer).end = (*gc_buffer).cur;
    (*gc_buffer).start = (*gc_buffer).end;
}
unsafe extern "C" fn zend_gc_check_root_tmpvars() {
    let mut ex: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        let mut func: *mut zend_function = (*ex).func;
        if !(crate::zend_type_core::ptr_is_absent(func.is_null()) || !((*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)) {
            // Round 506: when a GC destructor threw, the frame's
            // opline is ZEND_HANDLE_EXCEPTION and the live ranges
            // must be evaluated at opline_before_exception
            // (Zend/zend_gc.c zend_gc_check_root_tmpvars /
            // zend_gc_remove_root_tmpvars). The translation lacked
            // this, so a live loop tmpvar was not re-rooted after a
            // throwing GC destructor and leaked (gc_054).
            let mut opline: *const zend_op = (*ex).opline;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION {
                opline = executor_globals.opline_before_exception;
                if crate::zend_type_core::ptr_is_absent(opline.is_null()) {
                    ex = (*ex).prev_execute_data;
                    continue;
                }
            }
            let mut op_num: uint32_t = opline.offset_from((*(*ex).func).op_array.opcodes)
                as ::core::ffi::c_long as uint32_t;
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*func).op_array.last_live_range as uint32_t {
                let mut range: *const zend_live_range =
                    (*func).op_array.live_range.offset(i as isize) as *mut zend_live_range;
                if (*range).start > op_num {
                    break;
                }
                if !((*range).end <= op_num) {
                    let mut kind: uint32_t = (*range).var & ZEND_LIVE_MASK as uint32_t;
                    if kind == ZEND_LIVE_TMPVAR as uint32_t || kind == ZEND_LIVE_LOOP as uint32_t {
                        let mut var_num: uint32_t = (*range).var & !ZEND_LIVE_MASK as uint32_t;
                        let mut var: *mut zval = (ex as *mut ::core::ffi::c_char)
                            .offset(var_num as ::core::ffi::c_int as isize)
                            as *mut zval;
                        if (*var).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            gc_check_possible_root((*var).value.counted);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        ex = (*ex).prev_execute_data;
    }
}
unsafe extern "C" fn zend_gc_remove_root_tmpvars() {
    let mut ex: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        let mut func: *mut zend_function = (*ex).func;
        if !(crate::zend_type_core::ptr_is_absent(func.is_null()) || !((*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)) {
            // Round 506: when a GC destructor threw, the frame's
            // opline is ZEND_HANDLE_EXCEPTION and the live ranges
            // must be evaluated at opline_before_exception
            // (Zend/zend_gc.c zend_gc_check_root_tmpvars /
            // zend_gc_remove_root_tmpvars). The translation lacked
            // this, so a live loop tmpvar was not re-rooted after a
            // throwing GC destructor and leaked (gc_054).
            let mut opline: *const zend_op = (*ex).opline;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION {
                opline = executor_globals.opline_before_exception;
                if crate::zend_type_core::ptr_is_absent(opline.is_null()) {
                    ex = (*ex).prev_execute_data;
                    continue;
                }
            }
            let mut op_num: uint32_t = opline.offset_from((*(*ex).func).op_array.opcodes)
                as ::core::ffi::c_long as uint32_t;
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*func).op_array.last_live_range as uint32_t {
                let mut range: *const zend_live_range =
                    (*func).op_array.live_range.offset(i as isize) as *mut zend_live_range;
                if (*range).start > op_num {
                    break;
                }
                if !((*range).end <= op_num) {
                    let mut kind: uint32_t = (*range).var & ZEND_LIVE_MASK as uint32_t;
                    if kind == ZEND_LIVE_TMPVAR as uint32_t || kind == ZEND_LIVE_LOOP as uint32_t {
                        let mut var_num: uint32_t = (*range).var & !ZEND_LIVE_MASK as uint32_t;
                        let mut var: *mut zval = (ex as *mut ::core::ffi::c_char)
                            .offset(var_num as ::core::ffi::c_int as isize)
                            as *mut zval;
                        if (*var).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
                            != 0 as ::core::ffi::c_int
                        {
                            let mut _p: *mut zend_refcounted = (*var).value.counted;
                            if crate::zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                                gc_remove_from_buffer(_p);
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        ex = (*ex).prev_execute_data;
    }
}
unsafe extern "C" fn zif_gc_destructor_fiber(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut fiber: *mut zend_fiber = gc_globals.dtor_fiber;
    loop {
        gc_globals.dtor_fiber_running = true_0 != 0;
        idx = gc_globals.dtor_idx;
        end = gc_globals.dtor_end;
        if (gc_call_destructors(idx, end, fiber) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        gc_globals.dtor_fiber_running = false_0 != 0;
        zend_fiber_suspend(
            fiber,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<zval>(),
        );
        if ((*fiber).flags as ::core::ffi::c_int & ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if gc_globals.dtor_fiber == fiber {
                gc_globals.dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
            }
            zend_gc_delref(&raw mut (*fiber).std.gc);
            gc_check_possible_root(&raw mut (*fiber).std.gc as *mut zend_refcounted);
            return;
        }
    }
}
static mut gc_destructor_fiber: zend_internal_function = unsafe {
    _zend_internal_function {
        type_0: ZEND_INTERNAL_FUNCTION as uint8_t,
        arg_flags: [0; 3],
        fn_flags: ZEND_ACC_PUBLIC as uint32_t,
        function_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        prototype: ::core::ptr::null::<zend_function>() as *mut zend_function,
        num_args: 0,
        required_num_args: 0,
        arg_info: ::core::ptr::null::<zend_internal_arg_info>() as *mut zend_internal_arg_info,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        run_time_cache__ptr: ::core::ptr::null::<*mut ::core::ffi::c_void>()
            as *mut *mut ::core::ffi::c_void,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        T: 0,
        prop_info: ::core::ptr::null::<zend_property_info>(),
        handler: Some(
            zif_gc_destructor_fiber
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ),
        module: ::core::ptr::null::<_zend_module_entry>() as *mut _zend_module_entry,
        frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
        reserved: [::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void; 6],
    }
};
#[no_mangle]
pub unsafe extern "C" fn gc_init() {
    gc_destructor_fiber.function_name = zend_string_init_interned
        .expect("non-null function pointer")(
        b"gc_destructor_fiber\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"gc_destructor_fiber\0" as *const u8 as *const ::core::ffi::c_char),
        true_0 != 0,
    ) as *mut zend_string;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
pub const OBJ_BUCKET_INVALID: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    if (*(*execute_data).opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hrtime() -> zend_hrtime_t {
    let mut ts: timespec = timespec {
        tv_sec: 0 as __time_t,
        tv_nsec: 0 as __syscall_slong_t,
    };
    if (0 as ::core::ffi::c_int == clock_gettime(1 as clockid_t, &raw mut ts)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return (ts.tv_sec as zend_hrtime_t)
            .wrapping_mul(1000000000 as ::core::ffi::c_ulong as zend_hrtime_t)
            .wrapping_add(ts.tv_nsec as zend_hrtime_t);
    }
    return 0 as zend_hrtime_t;
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
