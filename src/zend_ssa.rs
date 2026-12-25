// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_function_entry {
    _private: [u8; 0],
}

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

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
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
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_build_dfg(
        op_array: *const zend_op_array,
        cfg: *const zend_cfg,
        dfg: *mut zend_dfg,
        build_flags: uint32_t,
    );
    fn zend_dump_dfg(op_array: *const zend_op_array, cfg: *const zend_cfg, dfg: *const zend_dfg);
    fn zend_dump_phi_placement(op_array: *const zend_op_array, ssa: *const zend_ssa);
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
    fn zend_optimizer_get_class_entry(
        script: *const zend_script,
        op_array: *const zend_op_array,
        lcname: *mut zend_string,
    ) -> *mut zend_class_entry;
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
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_bitset = *mut zend_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_basic_block {
    pub successors: *mut ::core::ffi::c_int,
    pub flags: uint32_t,
    pub start: uint32_t,
    pub len: uint32_t,
    pub successors_count: ::core::ffi::c_int,
    pub predecessors_count: ::core::ffi::c_int,
    pub predecessor_offset: ::core::ffi::c_int,
    pub idom: ::core::ffi::c_int,
    pub loop_header: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub children: ::core::ffi::c_int,
    pub next_child: ::core::ffi::c_int,
    pub successors_storage: [::core::ffi::c_int; 2],
}
pub type zend_basic_block = _zend_basic_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cfg {
    pub blocks_count: ::core::ffi::c_int,
    pub edges_count: ::core::ffi::c_int,
    pub blocks: *mut zend_basic_block,
    pub predecessors: *mut ::core::ffi::c_int,
    pub map: *mut uint32_t,
    pub flags: uint32_t,
}
pub type zend_cfg = _zend_cfg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_dfg {
    pub vars: ::core::ffi::c_int,
    pub size: uint32_t,
    pub tmp: zend_bitset,
    pub def: zend_bitset,
    pub use_0: zend_bitset,
    pub in_0: zend_bitset,
    pub out: zend_bitset,
}
pub type zend_dfg = _zend_dfg;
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
pub struct _zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}
pub type zend_ssa_range = _zend_ssa_range;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;
pub const NEG_UNKNOWN: _zend_ssa_negative_lat = 5;
pub const NEG_USE_GT: _zend_ssa_negative_lat = 4;
pub const NEG_USE_LT: _zend_ssa_negative_lat = 3;
pub const NEG_INVARIANT: _zend_ssa_negative_lat = 2;
pub const NEG_INIT: _zend_ssa_negative_lat = 1;
pub const NEG_NONE: _zend_ssa_negative_lat = 0;
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range_constraint {
    pub range: zend_ssa_range,
    pub min_var: ::core::ffi::c_int,
    pub max_var: ::core::ffi::c_int,
    pub min_ssa_var: ::core::ffi::c_int,
    pub max_ssa_var: ::core::ffi::c_int,
    pub negative: zend_ssa_negative_lat,
}
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_type_constraint {
    pub type_mask: uint32_t,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_ssa_pi_constraint {
    pub range: zend_ssa_range_constraint,
    pub type_0: zend_ssa_type_constraint,
}
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_phi {
    pub next: *mut zend_ssa_phi,
    pub pi: ::core::ffi::c_int,
    pub constraint: zend_ssa_pi_constraint,
    pub var: ::core::ffi::c_int,
    pub ssa_var: ::core::ffi::c_int,
    pub block: ::core::ffi::c_int,
    pub has_range_constraint: bool,
    pub use_chains: *mut *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub sources: *mut ::core::ffi::c_int,
}
pub type zend_ssa_phi = _zend_ssa_phi;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_block {
    pub phis: *mut zend_ssa_phi,
}
pub type zend_ssa_block = _zend_ssa_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_op {
    pub op1_use: ::core::ffi::c_int,
    pub op2_use: ::core::ffi::c_int,
    pub result_use: ::core::ffi::c_int,
    pub op1_def: ::core::ffi::c_int,
    pub op2_def: ::core::ffi::c_int,
    pub result_def: ::core::ffi::c_int,
    pub op1_use_chain: ::core::ffi::c_int,
    pub op2_use_chain: ::core::ffi::c_int,
    pub res_use_chain: ::core::ffi::c_int,
}
pub type zend_ssa_op = _zend_ssa_op;
pub type _zend_ssa_alias_kind = ::core::ffi::c_uint;
pub const HTTP_RESPONSE_HEADER_ALIAS: _zend_ssa_alias_kind = 2;
pub const SYMTABLE_ALIAS: _zend_ssa_alias_kind = 1;
pub const NO_ALIAS: _zend_ssa_alias_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var {
    pub var: ::core::ffi::c_int,
    pub scc: ::core::ffi::c_int,
    pub definition: ::core::ffi::c_int,
    pub use_chain: ::core::ffi::c_int,
    pub definition_phi: *mut zend_ssa_phi,
    pub phi_use_chain: *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub no_val_scc_entry_alias_escape_state: [u8; 1],
    pub c2rust_padding: [u8; 7],
}

// Hand-written bitfield accessors (round 10): no_val is bit 0,
// alias is bits 2..=3 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn set_no_val(&mut self, value: bool) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !1) | (value as u8);
    }
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub fn set_alias(&mut self, value: u32) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(0b11 << 2)) | (((value as u8) & 0b11) << 2);
    }
}
pub type zend_ssa_var = _zend_ssa_var;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var_info {
    pub type_0: uint32_t,
    pub has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference:
        [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub range: zend_ssa_range,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_var_info = _zend_ssa_var_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa {
    pub cfg: zend_cfg,
    pub vars_count: ::core::ffi::c_int,
    pub sccs: ::core::ffi::c_int,
    pub blocks: *mut zend_ssa_block,
    pub ops: *mut zend_ssa_op,
    pub vars: *mut zend_ssa_var,
    pub var_info: *mut zend_ssa_var_info,
}
pub type zend_ssa = _zend_ssa;
pub type zend_worklist_stack = _zend_worklist_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_worklist_stack {
    pub buf: *mut ::core::ffi::c_int,
    pub len: ::core::ffi::c_int,
    pub capacity: ::core::ffi::c_int,
}
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BIND_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SUB: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72;
pub const ZEND_UNSET_DIM: ::core::ffi::c_int = 75;
pub const ZEND_UNSET_OBJ: ::core::ffi::c_int = 76;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_INSTANCEOF: ::core::ffi::c_int = 138 as ::core::ffi::c_int;
pub const ZEND_MAKE_REF: ::core::ffi::c_int = 140;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_UNSET_CV: ::core::ffi::c_int = 153;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_YIELD: ::core::ffi::c_int = 160;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_COPY_TMP: ::core::ffi::c_int = 167;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_BIND_LEXICAL: ::core::ffi::c_int = 182;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    // (Same replacement as round 3's fixup-zend_alloc.py.)
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
pub const ZEND_BB_IRREDUCIBLE_LOOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_SSA_DEBUG_LIVENESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_SSA_DEBUG_PHI_PLACEMENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_SSA_RC_INFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_SSA_USE_CV_RESULTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _zend_ssa_remove_def(mut var: *mut zend_ssa_var) {
    (*var).definition = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_remove_result_def(
    mut ssa: *mut zend_ssa,
    mut ssa_op: *mut zend_ssa_op,
) {
    let mut var: *mut zend_ssa_var =
        (*ssa).vars.offset((*ssa_op).result_def as isize) as *mut zend_ssa_var;
    _zend_ssa_remove_def(var);
    (*ssa_op).result_def = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_remove_op1_def(mut ssa: *mut zend_ssa, mut ssa_op: *mut zend_ssa_op) {
    let mut var: *mut zend_ssa_var =
        (*ssa).vars.offset((*ssa_op).op1_def as isize) as *mut zend_ssa_var;
    _zend_ssa_remove_def(var);
    (*ssa_op).op1_def = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_remove_op2_def(mut ssa: *mut zend_ssa, mut ssa_op: *mut zend_ssa_op) {
    let mut var: *mut zend_ssa_var =
        (*ssa).vars.offset((*ssa_op).op2_def as isize) as *mut zend_ssa_var;
    _zend_ssa_remove_def(var);
    (*ssa_op).op2_def = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_next_use(
    mut ssa_op: *const zend_ssa_op,
    mut var: ::core::ffi::c_int,
    mut use_0: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    ssa_op = ssa_op.offset(use_0 as isize);
    if (*ssa_op).op1_use == var {
        return (*ssa_op).op1_use_chain;
    } else if (*ssa_op).op2_use == var {
        return (*ssa_op).op2_use_chain;
    } else {
        return (*ssa_op).res_use_chain;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_next_use_phi(
    mut ssa: *const zend_ssa,
    mut var: ::core::ffi::c_int,
    mut p: *const zend_ssa_phi,
) -> *mut zend_ssa_phi {
    if (*p).pi >= 0 as ::core::ffi::c_int {
        return *(*p).use_chains.offset(0 as ::core::ffi::c_int as isize);
    } else {
        let mut j: ::core::ffi::c_int = 0;
        j = 0 as ::core::ffi::c_int;
        while j < (*(*ssa).cfg.blocks.offset((*p).block as isize)).predecessors_count {
            if *(*p).sources.offset(j as isize) == var {
                return *(*p).use_chains.offset(j as isize);
            }
            j += 1;
        }
    }
    return ::core::ptr::null_mut::<zend_ssa_phi>();
}
unsafe extern "C" fn dominates(
    mut blocks: *const zend_basic_block,
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> bool {
    while (*blocks.offset(b as isize)).level > (*blocks.offset(a as isize)).level {
        b = (*blocks.offset(b as isize)).idom;
    }
    return a == b;
}
unsafe extern "C" fn will_rejoin(
    mut cfg: *const zend_cfg,
    mut dfg: *const zend_dfg,
    mut block: *const zend_basic_block,
    mut other_successor: ::core::ffi::c_int,
    mut exclude: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) -> bool {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*block).predecessors_count {
        let mut predecessor: ::core::ffi::c_int = *(*cfg)
            .predecessors
            .offset(((*block).predecessor_offset + i) as isize);
        if !(predecessor == exclude) {
            if !zend_bitset_in(
                (*dfg)
                    .def
                    .offset((predecessor as uint32_t).wrapping_mul((*dfg).size) as isize),
                var as uint32_t,
            ) {
                if dominates((*cfg).blocks, other_successor, predecessor) {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn needs_pi(
    mut op_array: *const zend_op_array,
    mut dfg: *const zend_dfg,
    mut ssa: *const zend_ssa,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) -> bool {
    let mut from_block: *const zend_basic_block = ::core::ptr::null::<zend_basic_block>();
    let mut to_block: *const zend_basic_block = ::core::ptr::null::<zend_basic_block>();
    let mut other_successor: ::core::ffi::c_int = 0;
    if !zend_bitset_in(
        (*dfg)
            .in_0
            .offset((to as uint32_t).wrapping_mul((*dfg).size) as isize),
        var as uint32_t,
    ) {
        return 0 as ::core::ffi::c_int != 0;
    }
    from_block = (*ssa).cfg.blocks.offset(from as isize) as *mut zend_basic_block;
    if *(*from_block)
        .successors
        .offset(0 as ::core::ffi::c_int as isize)
        == *(*from_block)
            .successors
            .offset(1 as ::core::ffi::c_int as isize)
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    to_block = (*ssa).cfg.blocks.offset(to as isize) as *mut zend_basic_block;
    if (*to_block).predecessors_count == 1 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int != 0;
    }
    other_successor = if *(*from_block)
        .successors
        .offset(0 as ::core::ffi::c_int as isize)
        == to
    {
        *(*from_block)
            .successors
            .offset(1 as ::core::ffi::c_int as isize)
    } else {
        *(*from_block)
            .successors
            .offset(0 as ::core::ffi::c_int as isize)
    };
    return !will_rejoin(
        &raw const (*ssa).cfg,
        dfg,
        to_block,
        other_successor,
        from,
        var,
    );
}
unsafe extern "C" fn add_pi(
    mut arena: *mut *mut zend_arena,
    mut op_array: *const zend_op_array,
    mut dfg: *mut zend_dfg,
    mut ssa: *mut zend_ssa,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) -> *mut zend_ssa_phi {
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    if !needs_pi(op_array, dfg, ssa, from, to, var) {
        return ::core::ptr::null_mut::<zend_ssa_phi>();
    }
    phi = zend_arena_calloc(
        arena,
        1 as size_t,
        ((::core::mem::size_of::<zend_ssa_phi>() as size_t)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as size_t)
            & ZEND_MM_ALIGNMENT_MASK)
            .wrapping_add(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(
                        (*(*ssa).cfg.blocks.offset(to as isize)).predecessors_count as size_t,
                    )
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as size_t)
                    & ZEND_MM_ALIGNMENT_MASK,
            )
            .wrapping_add(
                (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t).wrapping_mul(
                    (*(*ssa).cfg.blocks.offset(to as isize)).predecessors_count as size_t,
                ),
            ),
    ) as *mut zend_ssa_phi;
    (*phi).sources = (phi as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<zend_ssa_phi>() as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    ) as *mut ::core::ffi::c_int;
    memset(
        (*phi).sources as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((*(*ssa).cfg.blocks.offset(to as isize)).predecessors_count as size_t),
    );
    (*phi).use_chains = ((*phi).sources as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*(*ssa).cfg.blocks.offset(to as isize)).predecessors_count as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    ) as *mut *mut zend_ssa_phi;
    (*phi).pi = from;
    (*phi).var = var;
    (*phi).ssa_var = -(1 as ::core::ffi::c_int);
    (*phi).next = (*(*ssa).blocks.offset(to as isize)).phis;
    let ref mut fresh11 = (*(*ssa).blocks.offset(to as isize)).phis;
    *fresh11 = phi;
    zend_bitset_incl(
        (*dfg)
            .def
            .offset((to as uint32_t).wrapping_mul((*dfg).size) as isize),
        var as uint32_t,
    );
    if (*(*ssa).cfg.blocks.offset(to as isize)).predecessors_count > 1 as ::core::ffi::c_int {
        zend_bitset_incl(
            (*dfg)
                .use_0
                .offset((to as uint32_t).wrapping_mul((*dfg).size) as isize),
            var as uint32_t,
        );
    }
    return phi;
}
unsafe extern "C" fn pi_range(
    mut phi: *mut zend_ssa_phi,
    mut min_var: ::core::ffi::c_int,
    mut max_var: ::core::ffi::c_int,
    mut min: zend_long,
    mut max: zend_long,
    mut underflow: ::core::ffi::c_char,
    mut overflow: ::core::ffi::c_char,
    mut negative: ::core::ffi::c_char,
) {
    let mut constraint: *mut zend_ssa_range_constraint = &raw mut (*phi).constraint.range;
    (*constraint).min_var = min_var;
    (*constraint).max_var = max_var;
    (*constraint).min_ssa_var = -(1 as ::core::ffi::c_int);
    (*constraint).max_ssa_var = -(1 as ::core::ffi::c_int);
    (*constraint).range.min = min;
    (*constraint).range.max = max;
    (*constraint).range.underflow = crate::zend_type_core::value_is_nonzero(underflow);
    (*constraint).range.overflow = crate::zend_type_core::value_is_nonzero(overflow);
    (*constraint).negative = (if negative as ::core::ffi::c_int != 0 {
        NEG_INIT as ::core::ffi::c_int
    } else {
        NEG_NONE as ::core::ffi::c_int
    }) as zend_ssa_negative_lat;
    (*phi).has_range_constraint = true_0 != 0;
}
#[inline]
unsafe extern "C" fn pi_range_equals(
    mut phi: *mut zend_ssa_phi,
    mut var: ::core::ffi::c_int,
    mut val: zend_long,
) {
    pi_range(
        phi,
        var,
        var,
        val,
        val,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    );
}
#[inline]
unsafe extern "C" fn pi_range_not_equals(
    mut phi: *mut zend_ssa_phi,
    mut var: ::core::ffi::c_int,
    mut val: zend_long,
) {
    pi_range(
        phi,
        var,
        var,
        val,
        val,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        1 as ::core::ffi::c_char,
    );
}
#[inline]
unsafe extern "C" fn pi_range_min(
    mut phi: *mut zend_ssa_phi,
    mut var: ::core::ffi::c_int,
    mut val: zend_long,
) {
    pi_range(
        phi,
        var,
        -(1 as ::core::ffi::c_int),
        val,
        ZEND_LONG_MAX as zend_long,
        0 as ::core::ffi::c_char,
        1 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    );
}
#[inline]
unsafe extern "C" fn pi_range_max(
    mut phi: *mut zend_ssa_phi,
    mut var: ::core::ffi::c_int,
    mut val: zend_long,
) {
    pi_range(
        phi,
        -(1 as ::core::ffi::c_int),
        var,
        ZEND_LONG_MIN as zend_long,
        val,
        1 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
    );
}
unsafe extern "C" fn pi_type_mask(mut phi: *mut zend_ssa_phi, mut type_mask: uint32_t) {
    (*phi).has_range_constraint = false_0 != 0;
    (*phi).constraint.type_0.ce = ::core::ptr::null_mut::<zend_class_entry>();
    (*phi).constraint.type_0.type_mask =
        ((MAY_BE_REF | MAY_BE_RC1) as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
    (*phi).constraint.type_0.type_mask |= type_mask;
    if crate::zend_type_core::flags_any_set(type_mask, MAY_BE_NULL as uint32_t) {
        (*phi).constraint.type_0.type_mask |= MAY_BE_UNDEF as uint32_t;
    }
}
#[inline]
unsafe extern "C" fn pi_not_type_mask(mut phi: *mut zend_ssa_phi, mut type_mask: uint32_t) {
    let mut relevant: uint32_t =
        (MAY_BE_ANY | MAY_BE_ARRAY_KEY_ANY | MAY_BE_ARRAY_OF_ANY | MAY_BE_ARRAY_OF_REF) as uint32_t;
    pi_type_mask(phi, !type_mask & relevant);
}
#[inline]
unsafe extern "C" fn mask_for_type_check(mut type_0: uint32_t) -> uint32_t {
    if crate::zend_type_core::flags_any_set(type_0, MAY_BE_ARRAY as uint32_t) {
        return type_0
            | (MAY_BE_ARRAY_KEY_ANY | MAY_BE_ARRAY_OF_ANY | MAY_BE_ARRAY_OF_REF) as uint32_t;
    } else {
        return type_0;
    };
}
unsafe extern "C" fn find_adjusted_tmp_var(
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut opline: *mut zend_op,
    mut var_num: uint32_t,
    mut adjustment: *mut zend_long,
) -> ::core::ffi::c_int {
    let mut op: *mut zend_op = opline;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    while op != (*op_array).opcodes {
        op = op.offset(-1);
        if (*op).result_type as ::core::ffi::c_int != IS_TMP_VAR || (*op).result.var != var_num {
            continue;
        }
        if (*op).opcode as ::core::ffi::c_int == ZEND_POST_DEC {
            if (*op).op1_type as ::core::ffi::c_int == IS_CV {
                *adjustment = -(1 as ::core::ffi::c_int) as zend_long;
                return ((*op).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as ::core::ffi::c_int;
            }
        } else if (*op).opcode as ::core::ffi::c_int == ZEND_POST_INC {
            if (*op).op1_type as ::core::ffi::c_int == IS_CV {
                *adjustment = 1 as zend_long;
                return ((*op).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as ::core::ffi::c_int;
            }
        } else if (*op).opcode as ::core::ffi::c_int == ZEND_ADD {
            if (*op).op1_type as ::core::ffi::c_int == IS_CV
                && (*op).op2_type as ::core::ffi::c_int == IS_CONST
            {
                zv = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                    (op as *mut ::core::ffi::c_char).offset((*op).op2.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*op).op2.constant as isize)
                };
                if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG
                    && (*zv).value.lval != ZEND_LONG_MIN as zend_long
                {
                    *adjustment = -(*zv).value.lval;
                    return ((*op).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t as ::core::ffi::c_int;
                }
            } else if (*op).op2_type as ::core::ffi::c_int == IS_CV
                && (*op).op1_type as ::core::ffi::c_int == IS_CONST
            {
                zv = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                    (op as *mut ::core::ffi::c_char).offset((*op).op1.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*op).op1.constant as isize)
                };
                if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG
                    && (*zv).value.lval != ZEND_LONG_MIN as zend_long
                {
                    *adjustment = -(*zv).value.lval;
                    return ((*op).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t as ::core::ffi::c_int;
                }
            }
        } else if (*op).opcode as ::core::ffi::c_int == ZEND_SUB {
            if (*op).op1_type as ::core::ffi::c_int == IS_CV
                && (*op).op2_type as ::core::ffi::c_int == IS_CONST
            {
                zv = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                    (op as *mut ::core::ffi::c_char).offset((*op).op2.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*op).op2.constant as isize)
                };
                if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
                    *adjustment = (*zv).value.lval;
                    return ((*op).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t as ::core::ffi::c_int;
                }
            }
        }
        break;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn place_essa_pis(
    mut arena: *mut *mut zend_arena,
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut ssa: *mut zend_ssa,
    mut dfg: *mut zend_dfg,
) {
    let mut blocks: *mut zend_basic_block = (*ssa).cfg.blocks;
    let mut j: ::core::ffi::c_int = 0;
    let mut blocks_count: ::core::ffi::c_int = (*ssa).cfg.blocks_count;
    let mut current_block_203: u64;
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        let mut pi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
        let mut opline: *mut zend_op = (*op_array)
            .opcodes
            .offset((*blocks.offset(j as isize)).start as isize)
            .offset((*blocks.offset(j as isize)).len as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        let mut bt: ::core::ffi::c_int = 0;
        let mut bf: ::core::ffi::c_int = 0;
        if !((*blocks.offset(j as isize)).flags & ZEND_BB_REACHABLE as uint32_t == 0 as uint32_t
            || (*blocks.offset(j as isize)).len == 0 as uint32_t)
        {
            match (*opline).opcode as ::core::ffi::c_int {
                ZEND_JMPZ => {
                    current_block_203 = 339823062929574670;
                    match current_block_203 {
                        10394215912951799671 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var_0: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    var_0,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        339823062929574670 => {
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                        12516386833885886431 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    var,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        _ => {
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                    }
                    match current_block_203 {
                        16668937799742929182 => {}
                        _ => {
                            if !((*blocks.offset(j as isize)).len == 1 as uint32_t) {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var1: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut var2: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut val1: zend_long = 0 as zend_long;
                                    let mut val2: zend_long = 0 as zend_long;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var1 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var1 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .var,
                                            &raw mut val2,
                                        );
                                    }
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var2 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var2 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .var,
                                            &raw mut val1,
                                        );
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        if !zend_sub_will_overflow(val1, val2)
                                            && !zend_sub_will_overflow(val2, val1)
                                        {
                                            let mut tmp: zend_long = val1;
                                            val1 -= val2;
                                            val2 -= tmp;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 >= 0 as ::core::ffi::c_int
                                        && var2 < 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val2: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op2
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
                                                add_val2 = (*zv).value.lval;
                                            } else {
                                                var1 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val2, add_val2) {
                                            val2 += add_val2;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 < 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val1: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv_0: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv_0) as ::core::ffi::c_int == IS_LONG
                                            {
                                                add_val1 = (*if (*op_array).fn_flags
                                                    & ((1 as ::core::ffi::c_int)
                                                        << 25 as ::core::ffi::c_int)
                                                        as uint32_t
                                                    != 0
                                                {
                                                    (opline
                                                        .offset(-(1 as ::core::ffi::c_int as isize))
                                                        as *mut ::core::ffi::c_char)
                                                        .offset(
                                                            (*opline.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ))
                                                            .op1
                                                            .constant
                                                                as int32_t
                                                                as isize,
                                                        )
                                                        as *mut zval
                                                } else {
                                                    (*op_array).literals.offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as isize,
                                                    )
                                                })
                                                .value
                                                .lval;
                                            } else {
                                                var2 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val1, add_val1) {
                                            val1 += add_val1;
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val2 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var2, val2 - 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var2, val2);
                                            }
                                            if val2 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var2, val2 + 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                    if var2 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val1 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var1, val1 + 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var1, val1);
                                            }
                                            if val1 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var1, val1 - 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_POST_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_1: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_DEC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_PRE_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_PRE_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_2: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_not_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_TYPE_CHECK
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_3: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut type_0: uint32_t = (*opline
                                        .offset(-(1 as ::core::ffi::c_int as isize)))
                                    .extended_value;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_3);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_type_mask(pi, mask_for_type_check(type_0));
                                    }
                                    if type_0 != MAY_BE_RESOURCE as uint32_t {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_3);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_not_type_mask(pi, mask_for_type_check(type_0));
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_IDENTICAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_IDENTICAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var_4: ::core::ffi::c_int = 0;
                                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                                    let mut type_mask: uint32_t = 0;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CV
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else {
                                        current_block_203 = 16668937799742929182;
                                    }
                                    match current_block_203 {
                                        16668937799742929182 => {}
                                        _ => {
                                            if !(zval_get_type(val) as ::core::ffi::c_int
                                                != IS_NULL
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_TRUE
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_FALSE)
                                            {
                                                type_mask = _const_op_type(val);
                                                if (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .opcode
                                                    as ::core::ffi::c_int
                                                    == ZEND_IS_IDENTICAL
                                                {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                } else {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_INSTANCEOF
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                {
                                    let mut var_5: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut lcname: *mut zend_string = (*(if (*op_array).fn_flags
                                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int)
                                            as uint32_t
                                        != 0
                                    {
                                        (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                            as *mut ::core::ffi::c_char)
                                            .offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as int32_t
                                                    as isize,
                                            ) as *mut zval
                                    } else {
                                        (*op_array).literals.offset(
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                as isize,
                                        )
                                    })
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0
                                        as *mut zend_string;
                                    let mut ce: *mut zend_class_entry =
                                        zend_optimizer_get_class_entry(script, op_array, lcname);
                                    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_5);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_type_mask(pi, MAY_BE_OBJECT as uint32_t);
                                            (*pi).constraint.type_0.ce = ce;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ZEND_JMPNZ => {
                    current_block_203 = 15223522038793840325;
                    match current_block_203 {
                        10394215912951799671 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var_0: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    var_0,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        339823062929574670 => {
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                        12516386833885886431 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    var,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        _ => {
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                    }
                    match current_block_203 {
                        16668937799742929182 => {}
                        _ => {
                            if !((*blocks.offset(j as isize)).len == 1 as uint32_t) {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var1: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut var2: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut val1: zend_long = 0 as zend_long;
                                    let mut val2: zend_long = 0 as zend_long;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var1 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var1 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .var,
                                            &raw mut val2,
                                        );
                                    }
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var2 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var2 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .var,
                                            &raw mut val1,
                                        );
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        if !zend_sub_will_overflow(val1, val2)
                                            && !zend_sub_will_overflow(val2, val1)
                                        {
                                            let mut tmp: zend_long = val1;
                                            val1 -= val2;
                                            val2 -= tmp;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 >= 0 as ::core::ffi::c_int
                                        && var2 < 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val2: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op2
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
                                                add_val2 = (*zv).value.lval;
                                            } else {
                                                var1 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val2, add_val2) {
                                            val2 += add_val2;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 < 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val1: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv_0: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv_0) as ::core::ffi::c_int == IS_LONG
                                            {
                                                add_val1 = (*if (*op_array).fn_flags
                                                    & ((1 as ::core::ffi::c_int)
                                                        << 25 as ::core::ffi::c_int)
                                                        as uint32_t
                                                    != 0
                                                {
                                                    (opline
                                                        .offset(-(1 as ::core::ffi::c_int as isize))
                                                        as *mut ::core::ffi::c_char)
                                                        .offset(
                                                            (*opline.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ))
                                                            .op1
                                                            .constant
                                                                as int32_t
                                                                as isize,
                                                        )
                                                        as *mut zval
                                                } else {
                                                    (*op_array).literals.offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as isize,
                                                    )
                                                })
                                                .value
                                                .lval;
                                            } else {
                                                var2 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val1, add_val1) {
                                            val1 += add_val1;
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val2 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var2, val2 - 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var2, val2);
                                            }
                                            if val2 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var2, val2 + 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                    if var2 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val1 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var1, val1 + 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var1, val1);
                                            }
                                            if val1 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var1, val1 - 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_POST_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_1: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_DEC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_PRE_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_PRE_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_2: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_not_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_TYPE_CHECK
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_3: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut type_0: uint32_t = (*opline
                                        .offset(-(1 as ::core::ffi::c_int as isize)))
                                    .extended_value;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_3);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_type_mask(pi, mask_for_type_check(type_0));
                                    }
                                    if type_0 != MAY_BE_RESOURCE as uint32_t {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_3);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_not_type_mask(pi, mask_for_type_check(type_0));
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_IDENTICAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_IDENTICAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var_4: ::core::ffi::c_int = 0;
                                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                                    let mut type_mask: uint32_t = 0;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CV
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else {
                                        current_block_203 = 16668937799742929182;
                                    }
                                    match current_block_203 {
                                        16668937799742929182 => {}
                                        _ => {
                                            if !(zval_get_type(val) as ::core::ffi::c_int
                                                != IS_NULL
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_TRUE
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_FALSE)
                                            {
                                                type_mask = _const_op_type(val);
                                                if (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .opcode
                                                    as ::core::ffi::c_int
                                                    == ZEND_IS_IDENTICAL
                                                {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                } else {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_INSTANCEOF
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                {
                                    let mut var_5: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut lcname: *mut zend_string = (*(if (*op_array).fn_flags
                                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int)
                                            as uint32_t
                                        != 0
                                    {
                                        (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                            as *mut ::core::ffi::c_char)
                                            .offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as int32_t
                                                    as isize,
                                            ) as *mut zval
                                    } else {
                                        (*op_array).literals.offset(
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                as isize,
                                        )
                                    })
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0
                                        as *mut zend_string;
                                    let mut ce: *mut zend_class_entry =
                                        zend_optimizer_get_class_entry(script, op_array, lcname);
                                    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_5);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_type_mask(pi, MAY_BE_OBJECT as uint32_t);
                                            (*pi).constraint.type_0.ce = ce;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ZEND_COALESCE => {
                    current_block_203 = 12516386833885886431;
                    match current_block_203 {
                        10394215912951799671 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var_0: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    var_0,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        339823062929574670 => {
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                        12516386833885886431 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    var,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        _ => {
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                    }
                    match current_block_203 {
                        16668937799742929182 => {}
                        _ => {
                            if !((*blocks.offset(j as isize)).len == 1 as uint32_t) {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var1: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut var2: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut val1: zend_long = 0 as zend_long;
                                    let mut val2: zend_long = 0 as zend_long;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var1 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var1 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .var,
                                            &raw mut val2,
                                        );
                                    }
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var2 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var2 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .var,
                                            &raw mut val1,
                                        );
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        if !zend_sub_will_overflow(val1, val2)
                                            && !zend_sub_will_overflow(val2, val1)
                                        {
                                            let mut tmp: zend_long = val1;
                                            val1 -= val2;
                                            val2 -= tmp;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 >= 0 as ::core::ffi::c_int
                                        && var2 < 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val2: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op2
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
                                                add_val2 = (*zv).value.lval;
                                            } else {
                                                var1 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val2, add_val2) {
                                            val2 += add_val2;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 < 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val1: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv_0: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv_0) as ::core::ffi::c_int == IS_LONG
                                            {
                                                add_val1 = (*if (*op_array).fn_flags
                                                    & ((1 as ::core::ffi::c_int)
                                                        << 25 as ::core::ffi::c_int)
                                                        as uint32_t
                                                    != 0
                                                {
                                                    (opline
                                                        .offset(-(1 as ::core::ffi::c_int as isize))
                                                        as *mut ::core::ffi::c_char)
                                                        .offset(
                                                            (*opline.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ))
                                                            .op1
                                                            .constant
                                                                as int32_t
                                                                as isize,
                                                        )
                                                        as *mut zval
                                                } else {
                                                    (*op_array).literals.offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as isize,
                                                    )
                                                })
                                                .value
                                                .lval;
                                            } else {
                                                var2 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val1, add_val1) {
                                            val1 += add_val1;
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val2 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var2, val2 - 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var2, val2);
                                            }
                                            if val2 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var2, val2 + 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                    if var2 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val1 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var1, val1 + 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var1, val1);
                                            }
                                            if val1 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var1, val1 - 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_POST_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_1: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_DEC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_PRE_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_PRE_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_2: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_not_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_TYPE_CHECK
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_3: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut type_0: uint32_t = (*opline
                                        .offset(-(1 as ::core::ffi::c_int as isize)))
                                    .extended_value;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_3);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_type_mask(pi, mask_for_type_check(type_0));
                                    }
                                    if type_0 != MAY_BE_RESOURCE as uint32_t {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_3);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_not_type_mask(pi, mask_for_type_check(type_0));
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_IDENTICAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_IDENTICAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var_4: ::core::ffi::c_int = 0;
                                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                                    let mut type_mask: uint32_t = 0;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CV
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else {
                                        current_block_203 = 16668937799742929182;
                                    }
                                    match current_block_203 {
                                        16668937799742929182 => {}
                                        _ => {
                                            if !(zval_get_type(val) as ::core::ffi::c_int
                                                != IS_NULL
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_TRUE
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_FALSE)
                                            {
                                                type_mask = _const_op_type(val);
                                                if (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .opcode
                                                    as ::core::ffi::c_int
                                                    == ZEND_IS_IDENTICAL
                                                {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                } else {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_INSTANCEOF
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                {
                                    let mut var_5: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut lcname: *mut zend_string = (*(if (*op_array).fn_flags
                                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int)
                                            as uint32_t
                                        != 0
                                    {
                                        (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                            as *mut ::core::ffi::c_char)
                                            .offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as int32_t
                                                    as isize,
                                            ) as *mut zval
                                    } else {
                                        (*op_array).literals.offset(
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                as isize,
                                        )
                                    })
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0
                                        as *mut zend_string;
                                    let mut ce: *mut zend_class_entry =
                                        zend_optimizer_get_class_entry(script, op_array, lcname);
                                    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_5);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_type_mask(pi, MAY_BE_OBJECT as uint32_t);
                                            (*pi).constraint.type_0.ce = ce;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ZEND_JMP_NULL => {
                    current_block_203 = 10394215912951799671;
                    match current_block_203 {
                        10394215912951799671 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var_0: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    var_0,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        339823062929574670 => {
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                        12516386833885886431 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                                let mut var: ::core::ffi::c_int = ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t
                                    as ::core::ffi::c_int;
                                pi = add_pi(
                                    arena,
                                    op_array,
                                    dfg,
                                    ssa,
                                    j,
                                    *(*blocks.offset(j as isize))
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    var,
                                );
                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                    pi_not_type_mask(pi, MAY_BE_NULL as uint32_t);
                                }
                            }
                            current_block_203 = 16668937799742929182;
                        }
                        _ => {
                            bt = *(*blocks.offset(j as isize))
                                .successors
                                .offset(0 as ::core::ffi::c_int as isize);
                            bf = *(*blocks.offset(j as isize))
                                .successors
                                .offset(1 as ::core::ffi::c_int as isize);
                            current_block_203 = 5783071609795492627;
                        }
                    }
                    match current_block_203 {
                        16668937799742929182 => {}
                        _ => {
                            if !((*blocks.offset(j as isize)).len == 1 as uint32_t) {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var1: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut var2: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                                    let mut val1: zend_long = 0 as zend_long;
                                    let mut val2: zend_long = 0 as zend_long;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var1 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var1 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .var,
                                            &raw mut val2,
                                        );
                                    }
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    {
                                        var2 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_TMP_VAR
                                    {
                                        var2 = find_adjusted_tmp_var(
                                            op_array,
                                            build_flags,
                                            opline,
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .var,
                                            &raw mut val1,
                                        );
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        if !zend_sub_will_overflow(val1, val2)
                                            && !zend_sub_will_overflow(val2, val1)
                                        {
                                            let mut tmp: zend_long = val1;
                                            val1 -= val2;
                                            val2 -= tmp;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 >= 0 as ::core::ffi::c_int
                                        && var2 < 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val2: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op2
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
                                                add_val2 = (*zv).value.lval;
                                            } else {
                                                var1 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val2, add_val2) {
                                            val2 += add_val2;
                                        } else {
                                            var1 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else if var1 < 0 as ::core::ffi::c_int
                                        && var2 >= 0 as ::core::ffi::c_int
                                    {
                                        let mut add_val1: zend_long = 0 as zend_long;
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                        {
                                            let mut zv_0: *mut zval = if (*op_array).fn_flags
                                                & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                                != 0
                                            {
                                                (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as int32_t
                                                            as isize,
                                                    )
                                                    as *mut zval
                                            } else {
                                                (*op_array).literals.offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as isize,
                                                )
                                            };
                                            if zval_get_type(zv_0) as ::core::ffi::c_int == IS_LONG
                                            {
                                                add_val1 = (*if (*op_array).fn_flags
                                                    & ((1 as ::core::ffi::c_int)
                                                        << 25 as ::core::ffi::c_int)
                                                        as uint32_t
                                                    != 0
                                                {
                                                    (opline
                                                        .offset(-(1 as ::core::ffi::c_int as isize))
                                                        as *mut ::core::ffi::c_char)
                                                        .offset(
                                                            (*opline.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ))
                                                            .op1
                                                            .constant
                                                                as int32_t
                                                                as isize,
                                                        )
                                                        as *mut zval
                                                } else {
                                                    (*op_array).literals.offset(
                                                        (*opline.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ))
                                                        .op1
                                                        .constant
                                                            as isize,
                                                    )
                                                })
                                                .value
                                                .lval;
                                            } else {
                                                var2 = -(1 as ::core::ffi::c_int);
                                            }
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                        if !zend_add_will_overflow(val1, add_val1) {
                                            val1 += add_val1;
                                        } else {
                                            var2 = -(1 as ::core::ffi::c_int);
                                        }
                                    }
                                    if var1 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var2, val2);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val2 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var2, val2 - 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var2, val2);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var1);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var2, val2);
                                            }
                                            if val2 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var1);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var2, val2 + 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                    if var2 >= 0 as ::core::ffi::c_int {
                                        if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_equals(pi, var1, val1);
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_not_equals(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER
                                        {
                                            if val1 < ZEND_LONG_MAX as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_min(pi, var1, val1 + 1 as zend_long);
                                                }
                                            }
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_max(pi, var1, val1);
                                            }
                                        } else if (*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_SMALLER_OR_EQUAL
                                        {
                                            pi = add_pi(arena, op_array, dfg, ssa, j, bt, var2);
                                            if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                pi_range_min(pi, var1, val1);
                                            }
                                            if val1 > ZEND_LONG_MIN as zend_long {
                                                pi = add_pi(arena, op_array, dfg, ssa, j, bf, var2);
                                                if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                    pi_range_max(pi, var1, val1 - 1 as zend_long);
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_POST_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_1: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_DEC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                -(1 as ::core::ffi::c_int) as zend_long,
                                            );
                                        }
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_POST_INC
                                    {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_1);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_range_not_equals(
                                                pi,
                                                -(1 as ::core::ffi::c_int),
                                                1 as zend_long,
                                            );
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_PRE_INC
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_PRE_DEC)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_2: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_2);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_range_not_equals(
                                            pi,
                                            -(1 as ::core::ffi::c_int),
                                            0 as zend_long,
                                        );
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_TYPE_CHECK
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                {
                                    let mut var_3: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut type_0: uint32_t = (*opline
                                        .offset(-(1 as ::core::ffi::c_int as isize)))
                                    .extended_value;
                                    pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_3);
                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                        pi_type_mask(pi, mask_for_type_check(type_0));
                                    }
                                    if type_0 != MAY_BE_RESOURCE as uint32_t {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bf, var_3);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_not_type_mask(pi, mask_for_type_check(type_0));
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_IDENTICAL
                                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .opcode
                                            as ::core::ffi::c_int
                                            == ZEND_IS_NOT_IDENTICAL)
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                {
                                    let mut var_4: ::core::ffi::c_int = 0;
                                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                                    let mut type_mask: uint32_t = 0;
                                    if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CONST
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op2
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else if (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                        && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op2_type
                                            as ::core::ffi::c_int
                                            == IS_CV
                                    {
                                        var_4 = ((*opline
                                            .offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2
                                        .var
                                            as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                        val = if (*op_array).fn_flags
                                            & ZEND_ACC_DONE_PASS_TWO as uint32_t
                                            != 0
                                        {
                                            (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    (*opline.offset(
                                                        -(1 as ::core::ffi::c_int as isize),
                                                    ))
                                                    .op1
                                                    .constant
                                                        as int32_t
                                                        as isize,
                                                )
                                                as *mut zval
                                        } else {
                                            (*op_array).literals.offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op1
                                                .constant
                                                    as isize,
                                            )
                                        };
                                        current_block_203 = 9763808675153183319;
                                    } else {
                                        current_block_203 = 16668937799742929182;
                                    }
                                    match current_block_203 {
                                        16668937799742929182 => {}
                                        _ => {
                                            if !(zval_get_type(val) as ::core::ffi::c_int
                                                != IS_NULL
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_TRUE
                                                && zval_get_type(val) as ::core::ffi::c_int
                                                    != IS_FALSE)
                                            {
                                                type_mask = _const_op_type(val);
                                                if (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .opcode
                                                    as ::core::ffi::c_int
                                                    == ZEND_IS_IDENTICAL
                                                {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                } else {
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bf, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_type_mask(pi, type_mask);
                                                    }
                                                    pi = add_pi(
                                                        arena, op_array, dfg, ssa, j, bt, var_4,
                                                    );
                                                    if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                                        pi_not_type_mask(pi, type_mask);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_INSTANCEOF
                                    && (*opline).op1.var
                                        == (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .result
                                            .var
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op1_type
                                        as ::core::ffi::c_int
                                        == IS_CV
                                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                        .op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                {
                                    let mut var_5: ::core::ffi::c_int =
                                        ((*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                            .op1
                                            .var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as ::core::ffi::c_int;
                                    let mut lcname: *mut zend_string = (*(if (*op_array).fn_flags
                                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int)
                                            as uint32_t
                                        != 0
                                    {
                                        (opline.offset(-(1 as ::core::ffi::c_int as isize))
                                            as *mut ::core::ffi::c_char)
                                            .offset(
                                                (*opline
                                                    .offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                    as int32_t
                                                    as isize,
                                            ) as *mut zval
                                    } else {
                                        (*op_array).literals.offset(
                                            (*opline.offset(-(1 as ::core::ffi::c_int as isize)))
                                                .op2
                                                .constant
                                                as isize,
                                        )
                                    })
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0
                                        as *mut zend_string;
                                    let mut ce: *mut zend_class_entry =
                                        zend_optimizer_get_class_entry(script, op_array, lcname);
                                    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                                        pi = add_pi(arena, op_array, dfg, ssa, j, bt, var_5);
                                        if crate::zend_type_core::ptr_is_present(pi.is_null()) {
                                            pi_type_mask(pi, MAY_BE_OBJECT as uint32_t);
                                            (*pi).constraint.type_0.ce = ce;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        j += 1;
    }
}
#[inline(always)]
unsafe extern "C" fn _zend_ssa_rename_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut k: uint32_t,
    mut build_flags: uint32_t,
    mut ssa_vars_count: ::core::ffi::c_int,
    mut ssa_ops: *mut zend_ssa_op,
    mut var: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut next: *const zend_op = ::core::ptr::null::<zend_op>();
    if (*opline).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        (*ssa_ops.offset(k as isize)).op1_use = *var.offset(
            ((*opline).op1.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t as isize,
        );
    }
    if (*opline).op2_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        (*ssa_ops.offset(k as isize)).op2_use = *var.offset(
            ((*opline).op2.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t as isize,
        );
    }
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_USE_CV_RESULTS as uint32_t)
        && (*opline).result_type as ::core::ffi::c_int == IS_CV
        && (*opline).opcode as ::core::ffi::c_int != ZEND_RECV
    {
        (*ssa_ops.offset(k as isize)).result_use = *var.offset(
            ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t as isize,
        );
    }
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSIGN => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op2_type as ::core::ffi::c_int == IS_CV
            {
                (*ssa_ops.offset(k as isize)).op2_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_ASSIGN_REF => {
            if (*opline).op2_type as ::core::ffi::c_int == IS_CV {
                (*ssa_ops.offset(k as isize)).op2_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_def =
                        ssa_vars_count;
                    *var.offset(
                        ((*next).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    ) = ssa_vars_count;
                    ssa_vars_count += 1;
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_OBJ_REF => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_def =
                        ssa_vars_count;
                    *var.offset(
                        ((*next).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    ) = ssa_vars_count;
                    ssa_vars_count += 1;
                }
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_STATIC_PROP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_def =
                        ssa_vars_count;
                    *var.offset(
                        ((*next).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    ) = ssa_vars_count;
                    ssa_vars_count += 1;
                }
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_STATIC_PROP_REF => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_def =
                        ssa_vars_count;
                    *var.offset(
                        ((*next).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    ) = ssa_vars_count;
                    ssa_vars_count += 1;
                }
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_STATIC_PROP_OP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var.offset(
                    ((*next).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                );
            }
            current_block = 4736343053266048700;
        }
        ZEND_ASSIGN_OP
        | ZEND_PRE_INC
        | ZEND_PRE_DEC
        | ZEND_POST_INC
        | ZEND_POST_DEC
        | ZEND_BIND_GLOBAL
        | ZEND_BIND_STATIC
        | ZEND_BIND_INIT_STATIC_OR_JMP
        | ZEND_SEND_VAR_NO_REF
        | ZEND_SEND_VAR_NO_REF_EX
        | ZEND_SEND_VAR_EX
        | ZEND_SEND_FUNC_ARG
        | ZEND_SEND_REF
        | ZEND_SEND_UNPACK
        | ZEND_FE_RESET_RW
        | ZEND_MAKE_REF
        | ZEND_PRE_INC_OBJ
        | ZEND_PRE_DEC_OBJ
        | ZEND_POST_INC_OBJ
        | ZEND_POST_DEC_OBJ
        | ZEND_UNSET_DIM
        | ZEND_UNSET_OBJ
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_LIST_W => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_SEND_VAR | ZEND_CAST | ZEND_QM_ASSIGN | ZEND_JMP_SET | ZEND_COALESCE
        | ZEND_FE_RESET_R => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_ADD_ARRAY_UNPACK => {
            (*ssa_ops.offset(k as isize)).result_use = *var.offset(
                ((*opline).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            );
            current_block = 4736343053266048700;
        }
        ZEND_ADD_ARRAY_ELEMENT => {
            (*ssa_ops.offset(k as isize)).result_use = *var.offset(
                ((*opline).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            );
            current_block = 1335759588895155540;
        }
        ZEND_INIT_ARRAY => {
            current_block = 1335759588895155540;
        }
        ZEND_YIELD => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                && ((*op_array).fn_flags & ZEND_ACC_RETURN_REFERENCE as uint32_t != 0
                    || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t))
            {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_UNSET_CV => {
            current_block = 16861604856119533440;
        }
        ZEND_VERIFY_RETURN_TYPE => {
            if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR | IS_CV) != 0 {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            if (*opline).op2_type as ::core::ffi::c_int != IS_CV {
                (*ssa_ops.offset(k as isize)).op2_use = -(1 as ::core::ffi::c_int);
            }
            (*ssa_ops.offset(k as isize)).op2_def = ssa_vars_count;
            *var.offset(
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            ) = ssa_vars_count;
            ssa_vars_count += 1;
            current_block = 4736343053266048700;
        }
        ZEND_BIND_LEXICAL => {
            if (*opline).extended_value & ZEND_BIND_REF as uint32_t != 0
                || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
            {
                (*ssa_ops.offset(k as isize)).op2_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            current_block = 4736343053266048700;
        }
        ZEND_COPY_TMP => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t) {
                (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            current_block = 4736343053266048700;
        }
        ZEND_FRAMELESS_ICALL_1 | ZEND_FRAMELESS_ICALL_2 | ZEND_FRAMELESS_ICALL_3 => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op2_type as ::core::ffi::c_int == IS_CV
            {
                (*ssa_ops.offset(k as isize)).op2_def = ssa_vars_count;
                *var.offset(
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                        as isize,
                ) = ssa_vars_count;
                ssa_vars_count += 1;
            }
            if (*opline).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_3 {
                next = opline.offset(1 as ::core::ffi::c_int as isize);
                if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                    (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_use = *var
                        .offset(
                            ((*next).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                        && (*next).op1_type as ::core::ffi::c_int == IS_CV
                    {
                        (*ssa_ops.offset(k.wrapping_add(1 as uint32_t) as isize)).op1_def =
                            ssa_vars_count;
                        *var.offset(
                            ((*next).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        ) = ssa_vars_count;
                        ssa_vars_count += 1;
                    }
                }
            }
            current_block = 4736343053266048700;
        }
        _ => {
            current_block = 4736343053266048700;
        }
    }
    match current_block {
        1335759588895155540 => {
            if (build_flags & ZEND_SSA_RC_INFERENCE as uint32_t != 0
                || crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t))
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 16861604856119533440;
            } else {
                current_block = 4736343053266048700;
            }
        }
        _ => {}
    }
    match current_block {
        16861604856119533440 => {
            (*ssa_ops.offset(k as isize)).op1_def = ssa_vars_count;
            *var.offset(
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            ) = ssa_vars_count;
            ssa_vars_count += 1;
        }
        _ => {}
    }
    if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        (*ssa_ops.offset(k as isize)).result_def = ssa_vars_count;
        *var.offset(
            ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t as isize,
        ) = ssa_vars_count;
        ssa_vars_count += 1;
    }
    return ssa_vars_count;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_rename_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut k: uint32_t,
    mut build_flags: uint32_t,
    mut ssa_vars_count: ::core::ffi::c_int,
    mut ssa_ops: *mut zend_ssa_op,
    mut var: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return _zend_ssa_rename_op(
        op_array,
        opline,
        k,
        build_flags,
        ssa_vars_count,
        ssa_ops,
        var,
    );
}
unsafe extern "C" fn zend_ssa_rename_in_block(
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut ssa: *mut zend_ssa,
    mut var: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) {
    let mut blocks: *mut zend_basic_block = (*ssa).cfg.blocks;
    let mut ssa_blocks: *mut zend_ssa_block = (*ssa).blocks;
    let mut ssa_ops: *mut zend_ssa_op = (*ssa).ops;
    let mut ssa_vars_count: ::core::ffi::c_int = (*ssa).vars_count;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if !(*ssa_blocks.offset(n as isize)).phis.is_null() {
        let mut phi: *mut zend_ssa_phi = (*ssa_blocks.offset(n as isize)).phis;
        loop {
            if (*phi).ssa_var < 0 as ::core::ffi::c_int {
                (*phi).ssa_var = ssa_vars_count;
                *var.offset((*phi).var as isize) = ssa_vars_count;
                ssa_vars_count += 1;
            } else {
                *var.offset((*phi).var as isize) = (*phi).ssa_var;
            }
            phi = (*phi).next;
            if crate::zend_type_core::ptr_is_absent(phi.is_null()) {
                break;
            }
        }
    }
    opline = (*op_array)
        .opcodes
        .offset((*blocks.offset(n as isize)).start as isize);
    end = opline.offset((*blocks.offset(n as isize)).len as isize);
    while opline < end {
        let mut k: uint32_t =
            opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t;
        if (*opline).opcode as ::core::ffi::c_int != ZEND_OP_DATA {
            ssa_vars_count = _zend_ssa_rename_op(
                op_array,
                opline,
                k,
                build_flags,
                ssa_vars_count,
                ssa_ops,
                var,
            );
        }
        opline = opline.offset(1);
    }
    let mut fe_fetch_ssa_op: *mut zend_ssa_op = if (*blocks.offset(n as isize)).len != 0 as uint32_t
        && ((*end.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
            == ZEND_FE_FETCH_R
            || (*end.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
                == ZEND_FE_FETCH_RW)
        && (*end.offset(-(1 as ::core::ffi::c_int as isize))).op2_type as ::core::ffi::c_int
            == IS_CV
    {
        ssa_ops.offset(
            (*blocks.offset(n as isize))
                .start
                .wrapping_add((*blocks.offset(n as isize)).len)
                .wrapping_sub(1 as uint32_t) as isize,
        ) as *mut zend_ssa_op
    } else {
        ::core::ptr::null_mut::<zend_ssa_op>()
    };
    i = 0 as ::core::ffi::c_int;
    while i < (*blocks.offset(n as isize)).successors_count {
        let mut succ: ::core::ffi::c_int =
            *(*blocks.offset(n as isize)).successors.offset(i as isize);
        let mut p: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
        p = (*ssa_blocks.offset(succ as isize)).phis;
        while crate::zend_type_core::ptr_is_present(p.is_null()) {
            if (*p).pi == n {
                if (*p).has_range_constraint {
                    if (*p).constraint.range.min_var >= 0 as ::core::ffi::c_int {
                        (*p).constraint.range.min_ssa_var =
                            *var.offset((*p).constraint.range.min_var as isize);
                    }
                    if (*p).constraint.range.max_var >= 0 as ::core::ffi::c_int {
                        (*p).constraint.range.max_ssa_var =
                            *var.offset((*p).constraint.range.max_var as isize);
                    }
                }
                j = 0 as ::core::ffi::c_int;
                while j < (*blocks.offset(succ as isize)).predecessors_count {
                    *(*p).sources.offset(j as isize) = *var.offset((*p).var as isize);
                    j += 1;
                }
                if (*p).ssa_var < 0 as ::core::ffi::c_int {
                    (*p).ssa_var = ssa_vars_count;
                    ssa_vars_count += 1;
                }
            } else if (*p).pi < 0 as ::core::ffi::c_int {
                j = 0 as ::core::ffi::c_int;
                while j < (*blocks.offset(succ as isize)).predecessors_count {
                    if *(*ssa)
                        .cfg
                        .predecessors
                        .offset(((*blocks.offset(succ as isize)).predecessor_offset + j) as isize)
                        == n
                    {
                        break;
                    }
                    j += 1;
                }
                *(*p).sources.offset(j as isize) = *var.offset((*p).var as isize);
                if crate::zend_type_core::ptr_is_present(fe_fetch_ssa_op.is_null())
                    && i == 0 as ::core::ffi::c_int
                    && *(*p).sources.offset(j as isize) == (*fe_fetch_ssa_op).op2_def
                {
                    *(*p).sources.offset(j as isize) = (*fe_fetch_ssa_op).op2_use;
                }
            }
            p = (*p).next;
        }
        p = (*ssa_blocks.offset(succ as isize)).phis;
        while crate::zend_type_core::ptr_is_present(p.is_null()) && (*p).pi >= 0 as ::core::ffi::c_int {
            if (*p).pi == n {
                let mut q: *mut zend_ssa_phi = (*p).next;
                while crate::zend_type_core::ptr_is_present(q.is_null()) {
                    if (*q).pi < 0 as ::core::ffi::c_int && (*q).var == (*p).var {
                        j = 0 as ::core::ffi::c_int;
                        while j < (*blocks.offset(succ as isize)).predecessors_count {
                            if *(*ssa).cfg.predecessors.offset(
                                ((*blocks.offset(succ as isize)).predecessor_offset + j) as isize,
                            ) == n
                            {
                                break;
                            }
                            j += 1;
                        }
                        *(*q).sources.offset(j as isize) = (*p).ssa_var;
                    }
                    q = (*q).next;
                }
            }
            p = (*p).next;
        }
        i += 1;
    }
    (*ssa).vars_count = ssa_vars_count;
}
unsafe extern "C" fn zend_ssa_rename(
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut ssa: *mut zend_ssa,
    mut var: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) -> zend_result {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut work: zend_worklist_stack = _zend_worklist_stack {
        buf: ::core::ptr::null_mut::<::core::ffi::c_int>(),
        len: 0,
        capacity: 0,
    };
    let mut work_use_heap: bool = false;
    work_use_heap = ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul((*ssa).cfg.blocks_count as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    work.buf = (if work_use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*ssa).cfg.blocks_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*ssa).cfg.blocks_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*ssa).cfg.blocks_count as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*ssa).cfg.blocks_count as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    work.len = 0 as ::core::ffi::c_int;
    work.capacity = (*ssa).cfg.blocks_count;
    zend_worklist_stack_push(&raw mut work, n + 1 as ::core::ffi::c_int);
    let mut save_vars_use_heap: bool = false;
    let mut save_vars_top: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    save_vars_use_heap = ((::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
        .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    let mut save_vars: *mut *mut ::core::ffi::c_int = (if save_vars_use_heap as ::core::ffi::c_int
        != 0
    {
        if 0 != 0 {
            if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as size_t,
                    ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as size_t,
                    ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
                .wrapping_mul(((*ssa).cfg.blocks_count + 1 as ::core::ffi::c_int) as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut *mut ::core::ffi::c_int;
    let ref mut fresh8 = *save_vars.offset(0 as ::core::ffi::c_int as isize);
    *fresh8 = var;
    while crate::zend_type_core::value_is_nonzero(work.len) {
        n = zend_worklist_stack_pop(&raw mut work);
        let mut current_block_36: u64;
        if n > 0 as ::core::ffi::c_int {
            n -= 1;
            let mut new_var: *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<::core::ffi::c_int>();
            if (*(*ssa).cfg.blocks.offset(n as isize)).next_child >= 0 as ::core::ffi::c_int {
                new_var = (if 0 != 0 {
                    if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 8 as usize
                    {
                        _emalloc_8()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 16 as usize
                    {
                        _emalloc_16()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 24 as usize
                    {
                        _emalloc_24()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 32 as usize
                    {
                        _emalloc_32()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 40 as usize
                    {
                        _emalloc_40()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 48 as usize
                    {
                        _emalloc_48()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 56 as usize
                    {
                        _emalloc_56()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 64 as usize
                    {
                        _emalloc_64()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 80 as usize
                    {
                        _emalloc_80()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 96 as usize
                    {
                        _emalloc_96()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 112 as usize
                    {
                        _emalloc_112()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 128 as usize
                    {
                        _emalloc_128()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 160 as usize
                    {
                        _emalloc_160()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 192 as usize
                    {
                        _emalloc_192()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 224 as usize
                    {
                        _emalloc_224()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 256 as usize
                    {
                        _emalloc_256()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 320 as usize
                    {
                        _emalloc_320()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 384 as usize
                    {
                        _emalloc_384()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 448 as usize
                    {
                        _emalloc_448()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 512 as usize
                    {
                        _emalloc_512()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 640 as usize
                    {
                        _emalloc_640()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 768 as usize
                    {
                        _emalloc_768()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 896 as usize
                    {
                        _emalloc_896()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T)
                                    as size_t,
                            ),
                        )
                    } else {
                        _emalloc_huge(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T)
                                    as size_t,
                            ),
                        )
                    }
                } else {
                    _emalloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T)
                                as size_t,
                        ),
                    )
                }) as *mut ::core::ffi::c_int;
                memcpy(
                    new_var as *mut ::core::ffi::c_void,
                    *save_vars.offset(save_vars_top as isize) as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t,
                    ),
                );
                save_vars_top = save_vars_top.wrapping_add(1);
                let ref mut fresh9 = *save_vars.offset(save_vars_top as isize);
                *fresh9 = new_var;
            } else {
                new_var = *save_vars.offset(save_vars_top as isize);
            }
            zend_ssa_rename_in_block(op_array, build_flags, ssa, new_var, n);
            let mut j: ::core::ffi::c_int = (*(*ssa).cfg.blocks.offset(n as isize)).children;
            if j >= 0 as ::core::ffi::c_int {
                zend_worklist_stack_push(&raw mut work, -(n + 1 as ::core::ffi::c_int));
                let mut child_count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                let mut len_prior: ::core::ffi::c_int = work.len;
                loop {
                    zend_worklist_stack_push(&raw mut work, j + 1 as ::core::ffi::c_int);
                    j = (*(*ssa).cfg.blocks.offset(j as isize)).next_child;
                    child_count = child_count.wrapping_add(1);
                    if !(j >= 0 as ::core::ffi::c_int) {
                        break;
                    }
                }
                let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                while i < child_count.wrapping_div(2 as ::core::ffi::c_uint) {
                    let mut tmp: ::core::ffi::c_int = *work
                        .buf
                        .offset((len_prior as ::core::ffi::c_uint).wrapping_add(i) as isize);
                    *work
                        .buf
                        .offset((len_prior as ::core::ffi::c_uint).wrapping_add(i) as isize) =
                        *work.buf.offset(
                            ((work.len - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                                .wrapping_sub(i) as isize,
                        );
                    *work.buf.offset(
                        ((work.len - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                            .wrapping_sub(i) as isize,
                    ) = tmp;
                    i = i.wrapping_add(1);
                }
                current_block_36 = 17184638872671510253;
            } else {
                current_block_36 = 652864300344834934;
            }
        } else {
            n = -n;
            n -= 1;
            current_block_36 = 652864300344834934;
        }
        match current_block_36 {
            652864300344834934 => {
                if (*(*ssa).cfg.blocks.offset(n as isize)).next_child >= 0 as ::core::ffi::c_int {
                    _efree(*save_vars.offset(save_vars_top as isize) as *mut ::core::ffi::c_void);
                    save_vars_top = save_vars_top.wrapping_sub(1);
                }
            }
            _ => {}
        }
    }
    if save_vars_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(save_vars as *mut ::core::ffi::c_void);
    }
    if work_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(work.buf as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_ssa(
    mut arena: *mut *mut zend_arena,
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut ssa: *mut zend_ssa,
) -> zend_result {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut blocks: *mut zend_basic_block = (*ssa).cfg.blocks;
    let mut ssa_blocks: *mut zend_ssa_block = ::core::ptr::null_mut::<zend_ssa_block>();
    let mut blocks_count: ::core::ffi::c_int = (*ssa).cfg.blocks_count;
    let mut set_size: uint32_t = 0;
    let mut def: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut in_0: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut phi: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut var: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut changed: ::core::ffi::c_int = 0;
    let mut dfg: zend_dfg = _zend_dfg {
        vars: 0,
        size: 0,
        tmp: ::core::ptr::null_mut::<zend_ulong>(),
        def: ::core::ptr::null_mut::<zend_ulong>(),
        use_0: ::core::ptr::null_mut::<zend_ulong>(),
        in_0: ::core::ptr::null_mut::<zend_ulong>(),
        out: ::core::ptr::null_mut::<zend_ulong>(),
    };
    let mut dfg_use_heap: bool = false;
    let mut var_use_heap: bool = false;
    if (blocks_count as uint32_t)
        .wrapping_mul(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T))
        > (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
            as uint32_t
    {
        return FAILURE;
    }
    ssa_blocks = zend_arena_calloc(
        arena,
        blocks_count as size_t,
        ::core::mem::size_of::<zend_ssa_block>() as size_t,
    ) as *mut zend_ssa_block;
    (*ssa).blocks = ssa_blocks;
    dfg.vars = ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as ::core::ffi::c_int;
    set_size = zend_bitset_len(dfg.vars as uint32_t);
    dfg.size = set_size;
    dfg_use_heap = ((set_size as usize)
        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
        .wrapping_mul((blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    dfg.tmp = (if dfg_use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 8 as usize
            {
                _emalloc_8()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 16 as usize
            {
                _emalloc_16()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 24 as usize
            {
                _emalloc_24()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 32 as usize
            {
                _emalloc_32()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 40 as usize
            {
                _emalloc_40()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 48 as usize
            {
                _emalloc_48()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 56 as usize
            {
                _emalloc_56()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 64 as usize
            {
                _emalloc_64()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 80 as usize
            {
                _emalloc_80()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 96 as usize
            {
                _emalloc_96()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 112 as usize
            {
                _emalloc_112()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 128 as usize
            {
                _emalloc_128()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 160 as usize
            {
                _emalloc_160()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 192 as usize
            {
                _emalloc_192()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 224 as usize
            {
                _emalloc_224()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 256 as usize
            {
                _emalloc_256()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 320 as usize
            {
                _emalloc_320()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 384 as usize
            {
                _emalloc_384()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 448 as usize
            {
                _emalloc_448()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 512 as usize
            {
                _emalloc_512()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 640 as usize
            {
                _emalloc_640()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 768 as usize
            {
                _emalloc_768()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 896 as usize
            {
                _emalloc_896()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (set_size as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t)
                        .wrapping_mul(
                            (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                )
            } else {
                _emalloc_huge(
                    (set_size as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t)
                        .wrapping_mul(
                            (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                )
            }
        } else {
            _emalloc(
                (set_size as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t)
                    .wrapping_mul(
                        (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (set_size as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(
                    (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize,
                ) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as zend_bitset;
    memset(
        dfg.tmp as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (set_size as size_t)
            .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t)
            .wrapping_mul(
                (blocks_count * 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
            ),
    );
    dfg.def = dfg.tmp.offset(set_size as isize);
    dfg.use_0 = dfg
        .def
        .offset(set_size.wrapping_mul(blocks_count as uint32_t) as isize);
    dfg.in_0 = dfg
        .use_0
        .offset(set_size.wrapping_mul(blocks_count as uint32_t) as isize);
    dfg.out = dfg
        .in_0
        .offset(set_size.wrapping_mul(blocks_count as uint32_t) as isize);
    zend_build_dfg(op_array, &raw mut (*ssa).cfg, &raw mut dfg, build_flags);
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_DEBUG_LIVENESS as uint32_t) {
        zend_dump_dfg(op_array, &raw mut (*ssa).cfg, &raw mut dfg);
    }
    def = dfg.def;
    in_0 = dfg.in_0;
    phi = dfg.use_0;
    zend_bitset_clear(phi, set_size.wrapping_mul(blocks_count as uint32_t));
    place_essa_pis(arena, script, op_array, build_flags, ssa, &raw mut dfg);
    loop {
        changed = 0 as ::core::ffi::c_int;
        j = 0 as ::core::ffi::c_int;
        while j < blocks_count {
            let mut def_j: zend_bitset =
                def.offset((j as uint32_t).wrapping_mul(set_size) as isize);
            let mut phi_j: zend_bitset =
                phi.offset((j as uint32_t).wrapping_mul(set_size) as isize);
            if !((*blocks.offset(j as isize)).flags & ZEND_BB_REACHABLE as uint32_t
                == 0 as uint32_t)
            {
                if (*blocks.offset(j as isize)).predecessors_count > 1 as ::core::ffi::c_int {
                    if (*blocks.offset(j as isize)).flags & ZEND_BB_IRREDUCIBLE_LOOP as uint32_t
                        != 0
                    {
                        zend_bitset_union(
                            phi_j,
                            in_0.offset((j as uint32_t).wrapping_mul(set_size) as isize),
                            set_size,
                        );
                    } else {
                        k = 0 as ::core::ffi::c_int;
                        while k < (*blocks.offset(j as isize)).predecessors_count {
                            i = *(*ssa).cfg.predecessors.offset(
                                ((*blocks.offset(j as isize)).predecessor_offset + k) as isize,
                            );
                            while i != -(1 as ::core::ffi::c_int)
                                && i != (*blocks.offset(j as isize)).idom
                            {
                                zend_bitset_union_with_intersection(
                                    phi_j,
                                    phi_j,
                                    def.offset((i as uint32_t).wrapping_mul(set_size) as isize),
                                    in_0.offset((j as uint32_t).wrapping_mul(set_size) as isize),
                                    set_size,
                                );
                                i = (*blocks.offset(i as isize)).idom;
                            }
                            k += 1;
                        }
                    }
                    if !zend_bitset_subset(phi_j, def_j, set_size) {
                        zend_bitset_union(def_j, phi_j, set_size);
                        changed = 1 as ::core::ffi::c_int;
                    }
                }
            }
            j += 1;
        }
        if !(crate::zend_type_core::value_is_nonzero(changed)) {
            break;
        }
    }
    var_use_heap = ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    var = (if var_use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t,
                    ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t,
                    ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t,
                ),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize,
            ) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_absent(var.is_null()) {
        if dfg_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(dfg.tmp as *mut ::core::ffi::c_void);
        }
        return FAILURE;
    }
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        if !((*blocks.offset(j as isize)).flags & ZEND_BB_REACHABLE as uint32_t == 0 as uint32_t) {
            if !zend_bitset_empty(
                phi.offset((j as uint32_t).wrapping_mul(set_size) as isize),
                set_size,
            ) {
                let mut _set: zend_bitset =
                    phi.offset((j as uint32_t).wrapping_mul(set_size) as isize);
                let mut _i: uint32_t = set_size;
                let mut _test: zend_ulong = (1 as zend_ulong)
                    << (ZEND_BITSET_ELM_SIZE as usize)
                        .wrapping_mul(8 as usize)
                        .wrapping_sub(1 as usize);
                loop {
                    let fresh7 = _i;
                    _i = _i.wrapping_sub(1);
                    if !(crate::zend_type_core::value_is_positive(fresh7)) {
                        break;
                    }
                    let mut _x: zend_ulong = *_set.offset(_i as isize);
                    if crate::zend_type_core::value_is_nonzero(_x) {
                        i = (ZEND_BITSET_ELM_SIZE as usize)
                            .wrapping_mul(8 as usize)
                            .wrapping_mul(_i.wrapping_add(1 as uint32_t) as usize)
                            .wrapping_sub(1 as usize)
                            as ::core::ffi::c_int;
                        while crate::zend_type_core::value_is_nonzero(_x) {
                            if !(_x & _test == 0) {
                                let mut phi_0: *mut zend_ssa_phi = zend_arena_calloc(
                                    arena,
                                    1 as size_t,
                                    ((::core::mem::size_of::<zend_ssa_phi>() as size_t)
                                        .wrapping_add(ZEND_MM_ALIGNMENT)
                                        .wrapping_sub(1 as size_t)
                                        & ZEND_MM_ALIGNMENT_MASK)
                                        .wrapping_add(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*blocks.offset(j as isize)).predecessors_count
                                                        as size_t,
                                                )
                                                .wrapping_add(ZEND_MM_ALIGNMENT)
                                                .wrapping_sub(1 as size_t)
                                                & ZEND_MM_ALIGNMENT_MASK,
                                        )
                                        .wrapping_add(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_void>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*blocks.offset(j as isize)).predecessors_count
                                                        as size_t,
                                                ),
                                        ),
                                )
                                    as *mut zend_ssa_phi;
                                (*phi_0).sources = (phi_0 as *mut ::core::ffi::c_char).offset(
                                    ((::core::mem::size_of::<zend_ssa_phi>() as usize)
                                        .wrapping_add(ZEND_MM_ALIGNMENT)
                                        .wrapping_sub(1 as usize)
                                        & ZEND_MM_ALIGNMENT_MASK)
                                        as isize,
                                )
                                    as *mut ::core::ffi::c_int;
                                memset(
                                    (*phi_0).sources as *mut ::core::ffi::c_void,
                                    0xff as ::core::ffi::c_int,
                                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                        .wrapping_mul(
                                            (*blocks.offset(j as isize)).predecessors_count
                                                as size_t,
                                        ),
                                );
                                (*phi_0).use_chains =
                                    ((*phi_0).sources as *mut ::core::ffi::c_char).offset(
                                        ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                                            .wrapping_mul(
                                                (*(*ssa).cfg.blocks.offset(j as isize))
                                                    .predecessors_count
                                                    as usize,
                                            )
                                            .wrapping_add(ZEND_MM_ALIGNMENT)
                                            .wrapping_sub(1 as usize)
                                            & ZEND_MM_ALIGNMENT_MASK)
                                            as isize,
                                    ) as *mut *mut zend_ssa_phi;
                                (*phi_0).pi = -(1 as ::core::ffi::c_int);
                                (*phi_0).var = i;
                                (*phi_0).ssa_var = -(1 as ::core::ffi::c_int);
                                let mut pp: *mut *mut zend_ssa_phi =
                                    &raw mut (*ssa_blocks.offset(j as isize)).phis;
                                while crate::zend_type_core::ptr_is_present((*pp).is_null()) {
                                    if (**pp).pi < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    pp = &raw mut (**pp).next;
                                }
                                (*phi_0).next = *pp;
                                *pp = phi_0;
                            }
                            _x <<= 1 as ::core::ffi::c_ulong;
                            i -= 1;
                        }
                    }
                }
            }
        }
        j += 1;
    }
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_DEBUG_PHI_PLACEMENT as uint32_t) {
        zend_dump_phi_placement(op_array, ssa);
    }
    (*ssa).ops = zend_arena_calloc(
        arena,
        (*op_array).last as size_t,
        ::core::mem::size_of::<zend_ssa_op>() as size_t,
    ) as *mut zend_ssa_op;
    memset(
        (*ssa).ops as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        ((*op_array).last as size_t).wrapping_mul(::core::mem::size_of::<zend_ssa_op>() as size_t),
    );
    memset(
        var.offset((*op_array).last_var as isize) as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        ((*op_array).T as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    );
    j = 0 as ::core::ffi::c_int;
    while j < (*op_array).last_var {
        *var.offset(j as isize) = j;
        j += 1;
    }
    (*ssa).vars_count = (*op_array).last_var;
    if zend_ssa_rename(op_array, build_flags, ssa, var, 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        if var_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(var as *mut ::core::ffi::c_void);
        }
        if dfg_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(dfg.tmp as *mut ::core::ffi::c_void);
        }
        return FAILURE;
    }
    if var_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(var as *mut ::core::ffi::c_void);
    }
    if dfg_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(dfg.tmp as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_compute_use_def_chains(
    mut arena: *mut *mut zend_arena,
    mut op_array: *const zend_op_array,
    mut ssa: *mut zend_ssa,
) {
    let mut ssa_vars: *mut zend_ssa_var = ::core::ptr::null_mut::<zend_ssa_var>();
    let mut i: ::core::ffi::c_int = 0;
    if crate::zend_type_core::ptr_is_absent((*ssa).vars.is_null()) {
        (*ssa).vars = zend_arena_calloc(
            arena,
            (*ssa).vars_count as size_t,
            ::core::mem::size_of::<zend_ssa_var>() as size_t,
        ) as *mut zend_ssa_var;
    }
    ssa_vars = (*ssa).vars;
    i = 0 as ::core::ffi::c_int;
    while i < (*op_array).last_var {
        (*ssa_vars.offset(i as isize)).var = i;
        (*ssa_vars.offset(i as isize)).scc = -(1 as ::core::ffi::c_int);
        (*ssa_vars.offset(i as isize)).definition = -(1 as ::core::ffi::c_int);
        (*ssa_vars.offset(i as isize)).use_chain = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    i = (*op_array).last_var;
    while i < (*ssa).vars_count {
        (*ssa_vars.offset(i as isize)).var = -(1 as ::core::ffi::c_int);
        (*ssa_vars.offset(i as isize)).scc = -(1 as ::core::ffi::c_int);
        (*ssa_vars.offset(i as isize)).definition = -(1 as ::core::ffi::c_int);
        (*ssa_vars.offset(i as isize)).use_chain = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    i = (*op_array).last.wrapping_sub(1 as uint32_t) as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        let mut op: *mut zend_ssa_op = (*ssa).ops.offset(i as isize);
        if (*op).op1_use >= 0 as ::core::ffi::c_int {
            (*op).op1_use_chain = (*ssa_vars.offset((*op).op1_use as isize)).use_chain;
            (*ssa_vars.offset((*op).op1_use as isize)).use_chain = i;
        }
        if (*op).op2_use >= 0 as ::core::ffi::c_int && (*op).op2_use != (*op).op1_use {
            (*op).op2_use_chain = (*ssa_vars.offset((*op).op2_use as isize)).use_chain;
            (*ssa_vars.offset((*op).op2_use as isize)).use_chain = i;
        }
        if (*op).result_use >= 0 as ::core::ffi::c_int
            && (*op).result_use != (*op).op1_use
            && (*op).result_use != (*op).op2_use
        {
            (*op).res_use_chain = (*ssa_vars.offset((*op).result_use as isize)).use_chain;
            (*ssa_vars.offset((*op).result_use as isize)).use_chain = i;
        }
        if (*op).op1_def >= 0 as ::core::ffi::c_int {
            (*ssa_vars.offset((*op).op1_def as isize)).var =
                ((*(*op_array).opcodes.offset(i as isize)).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as ::core::ffi::c_int;
            (*ssa_vars.offset((*op).op1_def as isize)).definition = i;
        }
        if (*op).op2_def >= 0 as ::core::ffi::c_int {
            (*ssa_vars.offset((*op).op2_def as isize)).var =
                ((*(*op_array).opcodes.offset(i as isize)).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as ::core::ffi::c_int;
            (*ssa_vars.offset((*op).op2_def as isize)).definition = i;
        }
        if (*op).result_def >= 0 as ::core::ffi::c_int {
            (*ssa_vars.offset((*op).result_def as isize)).var =
                ((*(*op_array).opcodes.offset(i as isize)).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as ::core::ffi::c_int;
            (*ssa_vars.offset((*op).result_def as isize)).definition = i;
        }
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*ssa).cfg.blocks_count {
        let mut phi: *mut zend_ssa_phi = (*(*ssa).blocks.offset(i as isize)).phis;
        while crate::zend_type_core::ptr_is_present(phi.is_null()) {
            (*phi).block = i;
            (*ssa_vars.offset((*phi).ssa_var as isize)).var = (*phi).var;
            let ref mut fresh12 = (*ssa_vars.offset((*phi).ssa_var as isize)).definition_phi;
            *fresh12 = phi;
            if (*phi).pi >= 0 as ::core::ffi::c_int {
                let mut p: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
                p = (*ssa_vars
                    .offset(*(*phi).sources.offset(0 as ::core::ffi::c_int as isize) as isize))
                .phi_use_chain;
                while crate::zend_type_core::ptr_is_present(p.is_null()) && p != phi {
                    p = zend_ssa_next_use_phi(
                        ssa,
                        *(*phi).sources.offset(0 as ::core::ffi::c_int as isize),
                        p,
                    );
                }
                if crate::zend_type_core::ptr_is_absent(p.is_null()) {
                    let ref mut fresh13 =
                        *(*phi).use_chains.offset(0 as ::core::ffi::c_int as isize);
                    *fresh13 = (*ssa_vars
                        .offset(*(*phi).sources.offset(0 as ::core::ffi::c_int as isize) as isize))
                    .phi_use_chain;
                    let ref mut fresh14 = (*ssa_vars
                        .offset(*(*phi).sources.offset(0 as ::core::ffi::c_int as isize) as isize))
                    .phi_use_chain;
                    *fresh14 = phi;
                }
                if (*phi).has_range_constraint {
                    let mut constraint: *mut zend_ssa_range_constraint =
                        &raw mut (*phi).constraint.range;
                    if (*constraint).min_ssa_var >= 0 as ::core::ffi::c_int {
                        (*phi).sym_use_chain =
                            (*ssa_vars.offset((*constraint).min_ssa_var as isize)).sym_use_chain;
                        let ref mut fresh15 =
                            (*ssa_vars.offset((*constraint).min_ssa_var as isize)).sym_use_chain;
                        *fresh15 = phi;
                    } else if (*constraint).max_ssa_var >= 0 as ::core::ffi::c_int {
                        (*phi).sym_use_chain =
                            (*ssa_vars.offset((*constraint).max_ssa_var as isize)).sym_use_chain;
                        let ref mut fresh16 =
                            (*ssa_vars.offset((*constraint).max_ssa_var as isize)).sym_use_chain;
                        *fresh16 = phi;
                    }
                }
            } else {
                let mut j: ::core::ffi::c_int = 0;
                j = 0 as ::core::ffi::c_int;
                while j < (*(*ssa).cfg.blocks.offset(i as isize)).predecessors_count {
                    let mut p_0: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
                    p_0 = (*ssa_vars.offset(*(*phi).sources.offset(j as isize) as isize))
                        .phi_use_chain;
                    while crate::zend_type_core::ptr_is_present(p_0.is_null()) && p_0 != phi {
                        p_0 = zend_ssa_next_use_phi(ssa, *(*phi).sources.offset(j as isize), p_0);
                    }
                    if crate::zend_type_core::ptr_is_absent(p_0.is_null()) {
                        let ref mut fresh17 = *(*phi).use_chains.offset(j as isize);
                        *fresh17 = (*ssa_vars.offset(*(*phi).sources.offset(j as isize) as isize))
                            .phi_use_chain;
                        let ref mut fresh18 = (*ssa_vars
                            .offset(*(*phi).sources.offset(j as isize) as isize))
                        .phi_use_chain;
                        *fresh18 = phi;
                    }
                    j += 1;
                }
            }
            phi = (*phi).next;
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*op_array).last_var {
        if crate::zend_type_core::flags_any_set((*ssa).cfg.flags, ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t) {
            let ref mut fresh19 = *ssa_vars.offset(i as isize);
            (*fresh19).set_alias(
                SYMTABLE_ALIAS as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
            );
        } else if zend_string_equals_cstr(
            *(*op_array).vars.offset(i as isize),
            b"http_response_header\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let ref mut fresh20 = *ssa_vars.offset(i as isize);
            (*fresh20).set_alias(
                HTTP_RESPONSE_HEADER_ALIAS as ::core::ffi::c_int as ::core::ffi::c_uint
                    as ::core::ffi::c_uint,
            );
        }
        i += 1;
    }
    i = (*op_array).last_var;
    while i < (*ssa).vars_count {
        if (*ssa_vars.offset(i as isize)).var < (*op_array).last_var {
            let ref mut fresh21 = *ssa_vars.offset(i as isize);
            (*fresh21).set_alias(
                (*ssa_vars.offset((*ssa_vars.offset(i as isize)).var as isize)).alias()
                    as ::core::ffi::c_uint,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_unlink_use_chain(
    mut ssa: *mut zend_ssa,
    mut op: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) {
    if (*(*ssa).vars.offset(var as isize)).use_chain == op {
        (*(*ssa).vars.offset(var as isize)).use_chain = zend_ssa_next_use((*ssa).ops, var, op);
        return;
    }
    let mut use_0: ::core::ffi::c_int = (*(*ssa).vars.offset(var as isize)).use_chain;
    while use_0 >= 0 as ::core::ffi::c_int {
        if (*(*ssa).ops.offset(use_0 as isize)).result_use == var {
            if (*(*ssa).ops.offset(use_0 as isize)).res_use_chain == op {
                (*(*ssa).ops.offset(use_0 as isize)).res_use_chain =
                    zend_ssa_next_use((*ssa).ops, var, op);
                return;
            } else {
                use_0 = (*(*ssa).ops.offset(use_0 as isize)).res_use_chain;
            }
        } else if (*(*ssa).ops.offset(use_0 as isize)).op1_use == var {
            if (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain == op {
                (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain =
                    zend_ssa_next_use((*ssa).ops, var, op);
                return;
            } else {
                use_0 = (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain;
            }
        } else {
            if !((*(*ssa).ops.offset(use_0 as isize)).op2_use == var) {
                break;
            }
            if (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain == op {
                (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain =
                    zend_ssa_next_use((*ssa).ops, var, op);
                return;
            } else {
                use_0 = (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain;
            }
        }
    }
    unreachable!();
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_replace_use_chain(
    mut ssa: *mut zend_ssa,
    mut op: ::core::ffi::c_int,
    mut new_op: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) {
    if (*(*ssa).vars.offset(var as isize)).use_chain == op {
        (*(*ssa).vars.offset(var as isize)).use_chain = new_op;
        return;
    } else {
        let mut use_0: ::core::ffi::c_int = (*(*ssa).vars.offset(var as isize)).use_chain;
        while use_0 >= 0 as ::core::ffi::c_int {
            if (*(*ssa).ops.offset(use_0 as isize)).result_use == var {
                if (*(*ssa).ops.offset(use_0 as isize)).res_use_chain == op {
                    (*(*ssa).ops.offset(use_0 as isize)).res_use_chain = new_op;
                    return;
                } else {
                    use_0 = (*(*ssa).ops.offset(use_0 as isize)).res_use_chain;
                }
            } else if (*(*ssa).ops.offset(use_0 as isize)).op1_use == var {
                if (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain == op {
                    (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain = new_op;
                    return;
                } else {
                    use_0 = (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain;
                }
            } else {
                if !((*(*ssa).ops.offset(use_0 as isize)).op2_use == var) {
                    break;
                }
                if (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain == op {
                    (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain = new_op;
                    return;
                } else {
                    use_0 = (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain;
                }
            }
        }
    }
    unreachable!();
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_instr(
    mut ssa: *mut zend_ssa,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) {
    if (*ssa_op).result_use >= 0 as ::core::ffi::c_int {
        zend_ssa_unlink_use_chain(
            ssa,
            ssa_op.offset_from((*ssa).ops) as ::core::ffi::c_long as ::core::ffi::c_int,
            (*ssa_op).result_use,
        );
        (*ssa_op).result_use = -(1 as ::core::ffi::c_int);
        (*ssa_op).res_use_chain = -(1 as ::core::ffi::c_int);
    }
    if (*ssa_op).op1_use >= 0 as ::core::ffi::c_int {
        if (*ssa_op).op1_use != (*ssa_op).op2_use {
            zend_ssa_unlink_use_chain(
                ssa,
                ssa_op.offset_from((*ssa).ops) as ::core::ffi::c_long as ::core::ffi::c_int,
                (*ssa_op).op1_use,
            );
        } else {
            (*ssa_op).op2_use_chain = (*ssa_op).op1_use_chain;
        }
        (*ssa_op).op1_use = -(1 as ::core::ffi::c_int);
        (*ssa_op).op1_use_chain = -(1 as ::core::ffi::c_int);
    }
    if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int {
        zend_ssa_unlink_use_chain(
            ssa,
            ssa_op.offset_from((*ssa).ops) as ::core::ffi::c_long as ::core::ffi::c_int,
            (*ssa_op).op2_use,
        );
        (*ssa_op).op2_use = -(1 as ::core::ffi::c_int);
        (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
    }
    (*opline).opcode = ZEND_NOP as uint8_t;
    (*opline).op1_type = IS_UNUSED as uint8_t;
    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
    (*opline).op2_type = IS_UNUSED as uint8_t;
    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
    (*opline).result_type = IS_UNUSED as uint8_t;
    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_ssa_next_use_phi_ptr(
    mut ssa: *mut zend_ssa,
    mut var: ::core::ffi::c_int,
    mut p: *mut zend_ssa_phi,
) -> *mut *mut zend_ssa_phi {
    if (*p).pi >= 0 as ::core::ffi::c_int {
        return (*p).use_chains.offset(0 as ::core::ffi::c_int as isize) as *mut *mut zend_ssa_phi;
    } else {
        let mut j: ::core::ffi::c_int = 0;
        j = 0 as ::core::ffi::c_int;
        while j < (*(*ssa).cfg.blocks.offset((*p).block as isize)).predecessors_count {
            if *(*p).sources.offset(j as isize) == var {
                return (*p).use_chains.offset(j as isize) as *mut *mut zend_ssa_phi;
            }
            j += 1;
        }
    }
    unreachable!();
}
#[inline]
unsafe extern "C" fn zend_ssa_remove_use_of_phi_source(
    mut ssa: *mut zend_ssa,
    mut phi: *mut zend_ssa_phi,
    mut source: ::core::ffi::c_int,
    mut next_use_phi: *mut zend_ssa_phi,
) {
    let mut cur: *mut *mut zend_ssa_phi =
        &raw mut (*(*ssa).vars.offset(source as isize)).phi_use_chain;
    while crate::zend_type_core::ptr_is_present((*cur).is_null()) && *cur != phi {
        cur = zend_ssa_next_use_phi_ptr(ssa, source, *cur);
    }
    if crate::zend_type_core::ptr_is_present((*cur).is_null()) {
        *cur = next_use_phi;
    }
}
unsafe extern "C" fn zend_ssa_remove_uses_of_phi_sources(
    mut ssa: *mut zend_ssa,
    mut phi: *mut zend_ssa_phi,
) {
    let mut source: ::core::ffi::c_int = 0;
    let mut _phi: *mut zend_ssa_phi = phi;
    let mut _i: ::core::ffi::c_int = 0;
    let mut _end: ::core::ffi::c_int = if (*phi).pi >= 0 as ::core::ffi::c_int {
        1 as ::core::ffi::c_int
    } else {
        (*(*ssa).cfg.blocks.offset((*phi).block as isize)).predecessors_count
    };
    _i = 0 as ::core::ffi::c_int;
    while _i < _end {
        source = *(*_phi).sources.offset(_i as isize);
        zend_ssa_remove_use_of_phi_source(
            ssa,
            phi,
            source,
            zend_ssa_next_use_phi(ssa, source, phi),
        );
        _i += 1;
    }
}
unsafe extern "C" fn zend_ssa_remove_phi_from_block(
    mut ssa: *mut zend_ssa,
    mut phi: *mut zend_ssa_phi,
) {
    let mut block: *mut zend_ssa_block =
        (*ssa).blocks.offset((*phi).block as isize) as *mut zend_ssa_block;
    let mut cur: *mut *mut zend_ssa_phi = &raw mut (*block).phis;
    while *cur != phi {
        cur = &raw mut (**cur).next;
    }
    *cur = (**cur).next;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_defs_of_instr(
    mut ssa: *mut zend_ssa,
    mut ssa_op: *mut zend_ssa_op,
) {
    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
        zend_ssa_remove_uses_of_var(ssa, (*ssa_op).op1_def);
        zend_ssa_remove_op1_def(ssa, ssa_op);
    }
    if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int {
        zend_ssa_remove_uses_of_var(ssa, (*ssa_op).op2_def);
        zend_ssa_remove_op2_def(ssa, ssa_op);
    }
    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
        zend_ssa_remove_uses_of_var(ssa, (*ssa_op).result_def);
        zend_ssa_remove_result_def(ssa, ssa_op);
    }
}
#[inline]
unsafe extern "C" fn zend_ssa_remove_phi_source(
    mut ssa: *mut zend_ssa,
    mut phi: *mut zend_ssa_phi,
    mut pred_offset: ::core::ffi::c_int,
    mut predecessors_count: ::core::ffi::c_int,
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut var_num: ::core::ffi::c_int = *(*phi).sources.offset(pred_offset as isize);
    let mut next_phi: *mut zend_ssa_phi = *(*phi).use_chains.offset(pred_offset as isize);
    predecessors_count -= 1;
    if pred_offset < predecessors_count {
        memmove(
            (*phi).sources.offset(pred_offset as isize) as *mut ::core::ffi::c_void,
            (*phi)
                .sources
                .offset(pred_offset as isize)
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            ((predecessors_count - pred_offset) as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
        );
        memmove(
            (*phi).use_chains.offset(pred_offset as isize) as *mut ::core::ffi::c_void,
            (*phi)
                .use_chains
                .offset(pred_offset as isize)
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            ((predecessors_count - pred_offset) as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut zend_ssa_phi>() as size_t),
        );
    }
    j = 0 as ::core::ffi::c_int;
    while j < predecessors_count {
        if *(*phi).sources.offset(j as isize) == var_num {
            if !(j < pred_offset) {
                if j >= pred_offset {
                    let ref mut fresh22 = *(*phi).use_chains.offset(j as isize);
                    *fresh22 = next_phi;
                }
            }
            return;
        }
        j += 1;
    }
    zend_ssa_remove_use_of_phi_source(ssa, phi, var_num, next_phi);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_phi(mut ssa: *mut zend_ssa, mut phi: *mut zend_ssa_phi) {
    zend_ssa_remove_uses_of_phi_sources(ssa, phi);
    zend_ssa_remove_phi_from_block(ssa, phi);
    let ref mut fresh23 = (*(*ssa).vars.offset((*phi).ssa_var as isize)).definition_phi;
    *fresh23 = ::core::ptr::null_mut::<zend_ssa_phi>();
    (*phi).ssa_var = -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_uses_of_var(
    mut ssa: *mut zend_ssa,
    mut var_num: ::core::ffi::c_int,
) {
    let mut var: *mut zend_ssa_var = (*ssa).vars.offset(var_num as isize) as *mut zend_ssa_var;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut use_0: ::core::ffi::c_int = 0;
    let mut _var_num: ::core::ffi::c_int =
        var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next_phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    phi = (*var).phi_use_chain;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        next_phi = zend_ssa_next_use_phi(ssa, _var_num, phi);
        let mut i: ::core::ffi::c_int = 0;
        let mut end: ::core::ffi::c_int = if (*phi).pi >= 0 as ::core::ffi::c_int {
            1 as ::core::ffi::c_int
        } else {
            (*(*ssa).cfg.blocks.offset((*phi).block as isize)).predecessors_count
        };
        i = 0 as ::core::ffi::c_int;
        while i < end {
            if *(*phi).sources.offset(i as isize) == var_num {
                let ref mut fresh27 = *(*phi).use_chains.offset(i as isize);
                *fresh27 = ::core::ptr::null_mut::<zend_ssa_phi>();
            }
            i += 1;
        }
        phi = next_phi;
    }
    (*var).phi_use_chain = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut _var_num_0: ::core::ffi::c_int =
        var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next: ::core::ffi::c_int = 0;
    use_0 = (*var).use_chain;
    while use_0 >= 0 as ::core::ffi::c_int {
        next = zend_ssa_next_use((*ssa).ops, _var_num_0, use_0);
        let mut ssa_op: *mut zend_ssa_op = (*ssa).ops.offset(use_0 as isize) as *mut zend_ssa_op;
        if (*ssa_op).op1_use == var_num {
            (*ssa_op).op1_use = -(1 as ::core::ffi::c_int);
            (*ssa_op).op1_use_chain = -(1 as ::core::ffi::c_int);
        }
        if (*ssa_op).op2_use == var_num {
            (*ssa_op).op2_use = -(1 as ::core::ffi::c_int);
            (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
        }
        if (*ssa_op).result_use == var_num {
            (*ssa_op).result_use = -(1 as ::core::ffi::c_int);
            (*ssa_op).res_use_chain = -(1 as ::core::ffi::c_int);
        }
        use_0 = next;
    }
    (*var).use_chain = -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_predecessor(
    mut ssa: *mut zend_ssa,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
) {
    let mut next_block: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(to as isize) as *mut zend_basic_block;
    let mut next_ssa_block: *mut zend_ssa_block =
        (*ssa).blocks.offset(to as isize) as *mut zend_ssa_block;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut j: ::core::ffi::c_int = 0;
    let mut pred_offset: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut predecessors: *mut ::core::ffi::c_int = (*ssa)
        .cfg
        .predecessors
        .offset((*next_block).predecessor_offset as isize)
        as *mut ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    while j < (*next_block).predecessors_count {
        if *predecessors.offset(j as isize) == from {
            pred_offset = j;
            break;
        } else {
            j += 1;
        }
    }
    if pred_offset == -(1 as ::core::ffi::c_int) {
        return;
    }
    phi = (*next_ssa_block).phis;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        if (*phi).pi >= 0 as ::core::ffi::c_int {
            if (*phi).pi == from {
                zend_ssa_rename_var_uses(
                    ssa,
                    (*phi).ssa_var,
                    *(*phi).sources.offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int != 0,
                );
                zend_ssa_remove_phi(ssa, phi);
            }
        } else {
            zend_ssa_remove_phi_source(ssa, phi, pred_offset, (*next_block).predecessors_count);
        }
        phi = (*phi).next;
    }
    (*next_block).predecessors_count -= 1;
    if pred_offset < (*next_block).predecessors_count {
        predecessors = (*ssa)
            .cfg
            .predecessors
            .offset(((*next_block).predecessor_offset + pred_offset) as isize)
            as *mut ::core::ffi::c_int;
        memmove(
            predecessors as *mut ::core::ffi::c_void,
            predecessors.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            (((*next_block).predecessors_count - pred_offset) as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_block(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut i: ::core::ffi::c_int,
) {
    let mut block: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(i as isize) as *mut zend_basic_block;
    let mut ssa_block: *mut zend_ssa_block =
        (*ssa).blocks.offset(i as isize) as *mut zend_ssa_block;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut j: ::core::ffi::c_int = 0;
    (*block).flags = ((*block).flags as ::core::ffi::c_uint & !ZEND_BB_REACHABLE) as uint32_t;
    phi = (*ssa_block).phis;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        zend_ssa_remove_uses_of_var(ssa, (*phi).ssa_var);
        zend_ssa_remove_phi(ssa, phi);
        phi = (*phi).next;
    }
    j = (*block).start as ::core::ffi::c_int;
    while (j as uint32_t) < (*block).start.wrapping_add((*block).len) {
        if !((*(*op_array).opcodes.offset(j as isize)).opcode as ::core::ffi::c_int == ZEND_NOP) {
            zend_ssa_remove_defs_of_instr(ssa, (*ssa).ops.offset(j as isize) as *mut zend_ssa_op);
            zend_ssa_remove_instr(
                ssa,
                (*op_array).opcodes.offset(j as isize) as *mut zend_op,
                (*ssa).ops.offset(j as isize) as *mut zend_ssa_op,
            );
        }
        j += 1;
    }
    zend_ssa_remove_block_from_cfg(ssa, i);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_remove_block_from_cfg(
    mut ssa: *mut zend_ssa,
    mut i: ::core::ffi::c_int,
) {
    let mut block: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(i as isize) as *mut zend_basic_block;
    let mut predecessors: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut j: ::core::ffi::c_int = 0;
    let mut s: ::core::ffi::c_int = 0;
    s = 0 as ::core::ffi::c_int;
    while s < (*block).successors_count {
        zend_ssa_remove_predecessor(ssa, i, *(*block).successors.offset(s as isize));
        s += 1;
    }
    predecessors = (*ssa)
        .cfg
        .predecessors
        .offset((*block).predecessor_offset as isize) as *mut ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    while j < (*block).predecessors_count {
        if *predecessors.offset(j as isize) >= 0 as ::core::ffi::c_int {
            let mut prev_block: *mut zend_basic_block = (*ssa)
                .cfg
                .blocks
                .offset(*predecessors.offset(j as isize) as isize)
                as *mut zend_basic_block;
            s = 0 as ::core::ffi::c_int;
            while s < (*prev_block).successors_count {
                if *(*prev_block).successors.offset(s as isize) == i {
                    memmove(
                        (*prev_block).successors.offset(s as isize) as *mut ::core::ffi::c_void,
                        (*prev_block)
                            .successors
                            .offset(s as isize)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            ((*prev_block).successors_count - s - 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                    );
                    (*prev_block).successors_count -= 1;
                    s -= 1;
                }
                s += 1;
            }
        }
        j += 1;
    }
    (*block).successors_count = 0 as ::core::ffi::c_int;
    (*block).predecessors_count = 0 as ::core::ffi::c_int;
    if (*block).idom >= 0 as ::core::ffi::c_int {
        j = (*(*ssa).cfg.blocks.offset((*block).idom as isize)).children;
        if j == i {
            (*(*ssa).cfg.blocks.offset((*block).idom as isize)).children = (*block).next_child;
        } else if j >= 0 as ::core::ffi::c_int {
            while (*(*ssa).cfg.blocks.offset(j as isize)).next_child >= 0 as ::core::ffi::c_int {
                if (*(*ssa).cfg.blocks.offset(j as isize)).next_child == i {
                    (*(*ssa).cfg.blocks.offset(j as isize)).next_child = (*block).next_child;
                    break;
                } else {
                    j = (*(*ssa).cfg.blocks.offset(j as isize)).next_child;
                }
            }
        }
    }
    (*block).idom = -(1 as ::core::ffi::c_int);
    (*block).level = -(1 as ::core::ffi::c_int);
    (*block).children = -(1 as ::core::ffi::c_int);
    (*block).next_child = -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn propagate_phi_type_widening(
    mut ssa: *mut zend_ssa,
    mut var: ::core::ffi::c_int,
) {
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut _var_num: ::core::ffi::c_int = ((*ssa).vars.offset(var as isize) as *mut zend_ssa_var)
        .offset_from((*ssa).vars) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    let mut next_phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    phi = (*(*ssa).vars.offset(var as isize)).phi_use_chain;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        next_phi = zend_ssa_next_use_phi(ssa, _var_num, phi);
        if (*(*ssa).var_info.offset(var as isize)).type_0
            & !(*(*ssa).var_info.offset((*phi).ssa_var as isize)).type_0
            != 0
        {
            (*(*ssa).var_info.offset((*phi).ssa_var as isize)).type_0 |=
                (*(*ssa).var_info.offset(var as isize)).type_0;
            propagate_phi_type_widening(ssa, (*phi).ssa_var);
        }
        phi = next_phi;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_rename_var_uses(
    mut ssa: *mut zend_ssa,
    mut old: ::core::ffi::c_int,
    mut new: ::core::ffi::c_int,
    mut update_types: bool,
) {
    let mut old_var: *mut zend_ssa_var = (*ssa).vars.offset(old as isize) as *mut zend_ssa_var;
    let mut new_var: *mut zend_ssa_var = (*ssa).vars.offset(new as isize) as *mut zend_ssa_var;
    let mut use_0: ::core::ffi::c_int = 0;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    (*new_var).set_no_val((*new_var).no_val() && (*old_var).no_val());
    let mut _var_num: ::core::ffi::c_int =
        old_var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next: ::core::ffi::c_int = 0;
    use_0 = (*old_var).use_chain;
    while use_0 >= 0 as ::core::ffi::c_int {
        next = zend_ssa_next_use((*ssa).ops, _var_num, use_0);
        let mut ssa_op: *mut zend_ssa_op = (*ssa).ops.offset(use_0 as isize) as *mut zend_ssa_op;
        let mut add_to_use_chain: bool = 1 as ::core::ffi::c_int != 0;
        if (*ssa_op).result_use == new {
            add_to_use_chain = 0 as ::core::ffi::c_int != 0;
        } else if (*ssa_op).op1_use == new {
            if (*ssa_op).result_use == old {
                (*ssa_op).res_use_chain = (*ssa_op).op1_use_chain;
                (*ssa_op).op1_use_chain = -(1 as ::core::ffi::c_int);
            }
            add_to_use_chain = 0 as ::core::ffi::c_int != 0;
        } else if (*ssa_op).op2_use == new {
            if (*ssa_op).result_use == old {
                (*ssa_op).res_use_chain = (*ssa_op).op2_use_chain;
                (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
            } else if (*ssa_op).op1_use == old {
                (*ssa_op).op1_use_chain = (*ssa_op).op2_use_chain;
                (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
            }
            add_to_use_chain = 0 as ::core::ffi::c_int != 0;
        }
        if (*ssa_op).result_use == old {
            (*ssa_op).result_use = new;
        }
        if (*ssa_op).op1_use == old {
            (*ssa_op).op1_use = new;
        }
        if (*ssa_op).op2_use == old {
            (*ssa_op).op2_use = new;
        }
        if add_to_use_chain {
            if (*ssa_op).result_use == new {
                (*ssa_op).res_use_chain = (*new_var).use_chain;
                (*new_var).use_chain = use_0;
            } else if (*ssa_op).op1_use == new {
                (*ssa_op).op1_use_chain = (*new_var).use_chain;
                (*new_var).use_chain = use_0;
            } else {
                (*ssa_op).op2_use_chain = (*new_var).use_chain;
                (*new_var).use_chain = use_0;
            }
        }
        use_0 = next;
    }
    (*old_var).use_chain = -(1 as ::core::ffi::c_int);
    let mut _var_num_0: ::core::ffi::c_int =
        old_var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next_phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    phi = (*old_var).phi_use_chain;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        next_phi = zend_ssa_next_use_phi(ssa, _var_num_0, phi);
        let mut j: ::core::ffi::c_int = 0;
        let mut after_first_new_source: bool = 0 as ::core::ffi::c_int != 0;
        let mut existing_use_chain_ptr: *mut *mut zend_ssa_phi =
            ::core::ptr::null_mut::<*mut zend_ssa_phi>();
        j = 0 as ::core::ffi::c_int;
        while j < (*(*ssa).cfg.blocks.offset((*phi).block as isize)).predecessors_count {
            if *(*phi).sources.offset(j as isize) == new {
                existing_use_chain_ptr =
                    (*phi).use_chains.offset(j as isize) as *mut *mut zend_ssa_phi;
                break;
            } else {
                j += 1;
            }
        }
        j = 0 as ::core::ffi::c_int;
        while j < (*(*ssa).cfg.blocks.offset((*phi).block as isize)).predecessors_count {
            if *(*phi).sources.offset(j as isize) == new {
                after_first_new_source = 1 as ::core::ffi::c_int != 0;
            } else if *(*phi).sources.offset(j as isize) == old {
                *(*phi).sources.offset(j as isize) = new;
                if !after_first_new_source {
                    if crate::zend_type_core::ptr_is_present(existing_use_chain_ptr.is_null()) {
                        let ref mut fresh24 = *(*phi).use_chains.offset(j as isize);
                        *fresh24 = *existing_use_chain_ptr;
                        *existing_use_chain_ptr = ::core::ptr::null_mut::<zend_ssa_phi>();
                    } else {
                        let ref mut fresh25 = *(*phi).use_chains.offset(j as isize);
                        *fresh25 = (*new_var).phi_use_chain;
                        (*new_var).phi_use_chain = phi;
                    }
                    after_first_new_source = 1 as ::core::ffi::c_int != 0;
                } else {
                    let ref mut fresh26 = *(*phi).use_chains.offset(j as isize);
                    *fresh26 = ::core::ptr::null_mut::<zend_ssa_phi>();
                }
            }
            j += 1;
        }
        if update_types as ::core::ffi::c_int != 0
            && (*(*ssa).var_info.offset(new as isize)).type_0
                & !(*(*ssa).var_info.offset((*phi).ssa_var as isize)).type_0
                != 0
        {
            (*(*ssa).var_info.offset((*phi).ssa_var as isize)).type_0 |=
                (*(*ssa).var_info.offset(new as isize)).type_0;
            propagate_phi_type_widening(ssa, (*phi).ssa_var);
        }
        phi = next_phi;
    }
    (*old_var).phi_use_chain = ::core::ptr::null_mut::<zend_ssa_phi>();
}
#[inline(always)]
unsafe extern "C" fn _const_op_type(mut zv: *const zval) -> uint32_t {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
        return MAY_BE_RC1 as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return zend_array_type_info(zv);
    } else {
        let mut tmp: uint32_t =
            ((1 as ::core::ffi::c_int) << zval_get_type(zv) as ::core::ffi::c_int) as uint32_t;
        if (*zv).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_add_will_overflow(mut a: zend_long, mut b: zend_long) -> bool {
    return crate::zend_type_core::value_is_positive(b) && a > ZEND_LONG_MAX as zend_long - b
        || crate::zend_type_core::value_is_negative(b) && a < ZEND_LONG_MIN as zend_long - b;
}
#[inline(always)]
unsafe extern "C" fn zend_sub_will_overflow(mut a: zend_long, mut b: zend_long) -> bool {
    return crate::zend_type_core::value_is_positive(b) && a < ZEND_LONG_MIN as zend_long + b
        || crate::zend_type_core::value_is_negative(b) && a > ZEND_LONG_MAX as zend_long + b;
}
#[inline]
unsafe extern "C" fn zend_worklist_stack_push(
    mut stack: *mut zend_worklist_stack,
    mut i: ::core::ffi::c_int,
) {
    let fresh10 = (*stack).len;
    (*stack).len = (*stack).len + 1;
    *(*stack).buf.offset(fresh10 as isize) = i;
}
#[inline]
unsafe extern "C" fn zend_worklist_stack_pop(
    mut stack: *mut zend_worklist_stack,
) -> ::core::ffi::c_int {
    (*stack).len -= 1;
    return *(*stack).buf.offset((*stack).len as isize);
}
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn zend_bitset_len(mut n: uint32_t) -> uint32_t {
    return (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh6 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh6 = (*fresh6 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_empty(mut set: zend_bitset, mut len: uint32_t) -> bool {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set.offset(i as isize) != 0 {
            return 0 as ::core::ffi::c_int != 0;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_union(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) |= *set2.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_union_with_intersection(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut set3: zend_bitset,
    mut set4: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) =
            *set2.offset(i as isize) | *set3.offset(i as isize) & *set4.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_subset(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) -> bool {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set1.offset(i as isize) & !*set2.offset(i as isize) != 0 {
            return 0 as ::core::ffi::c_int != 0;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const ZEND_FUNC_INDIRECT_VAR_ACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if 0 != 0 {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_calloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut count: size_t,
    mut unit_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut overflow: bool = false;
    let mut size: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    size = zend_safe_address(unit_size, count, 0 as size_t, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in zend_arena_calloc() (%zu * %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            unit_size,
            count,
        );
    }
    ret = zend_arena_alloc(arena_ptr, size);
    memset(ret, 0 as ::core::ffi::c_int, size);
    return ret;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const MAY_BE_UNDEF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_UNDEF;
pub const MAY_BE_NULL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NULL;
pub const MAY_BE_FALSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_FALSE;
pub const MAY_BE_TRUE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_TRUE;
pub const MAY_BE_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_LONG;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_DOUBLE;
pub const MAY_BE_STRING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STRING;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_ARRAY;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_OBJECT;
pub const MAY_BE_RESOURCE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_RESOURCE;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | MAY_BE_RESOURCE;
pub const MAY_BE_REF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_REFERENCE;
pub const MAY_BE_ARRAY_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_OF_ANY: ::core::ffi::c_int = MAY_BE_ANY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_REF: ::core::ffi::c_int = MAY_BE_REF << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_NUMERIC_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_STRING_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_KEY_LONG: ::core::ffi::c_int =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_ARRAY_KEY_STRING: ::core::ffi::c_int = MAY_BE_ARRAY_STRING_HASH;
pub const MAY_BE_ARRAY_KEY_ANY: ::core::ffi::c_int =
    MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING | MAY_BE_ARRAY_EMPTY;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
