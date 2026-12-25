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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_ssa_remove_instr(ssa: *mut zend_ssa, opline: *mut zend_op, ssa_op: *mut zend_ssa_op);
    fn zend_ssa_remove_phi(ssa: *mut zend_ssa, phi: *mut zend_ssa_phi);
    fn zend_ssa_remove_uses_of_var(ssa: *mut zend_ssa, var_num: ::core::ffi::c_int);
    fn zend_ssa_rename_var_uses(
        ssa: *mut zend_ssa,
        old_var: ::core::ffi::c_int,
        new_var: ::core::ffi::c_int,
        update_types: bool,
    );
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
    fn zend_may_throw(
        opline: *const zend_op,
        ssa_op: *const zend_ssa_op,
        op_array: *const zend_op_array,
        ssa: *const zend_ssa,
    ) -> bool;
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
pub type _zend_ssa_escape_state = ::core::ffi::c_uint;
pub const ESCAPE_STATE_GLOBAL_ESCAPE: _zend_ssa_escape_state = 3;
pub const ESCAPE_STATE_FUNCTION_ESCAPE: _zend_ssa_escape_state = 2;
pub const ESCAPE_STATE_NO_ESCAPE: _zend_ssa_escape_state = 1;
pub const ESCAPE_STATE_UNKNOWN: _zend_ssa_escape_state = 0;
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

// Hand-written bitfield accessor (round 10): escape_state is bits
// 4..=5 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_optimizer_ctx {
    pub arena: *mut zend_arena,
    pub script: *mut zend_script,
    pub constants: *mut HashTable,
    pub optimization_level: zend_long,
    pub debug_level: zend_long,
}
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct context {
    pub ssa: *mut zend_ssa,
    pub op_array: *mut zend_op_array,
    pub instr_dead: zend_bitset,
    pub phi_dead: zend_bitset,
    pub instr_worklist: zend_bitset,
    pub phi_worklist: zend_bitset,
    pub phi_worklist_no_val: zend_bitset,
    pub instr_worklist_len: uint32_t,
    pub phi_worklist_len: uint32_t,
    pub reorder_dtor_effects: [u8; 1],
    pub c2rust_padding: [u8; 7],
}

// Hand-written bitfield accessors (round 10): reorder_dtor_effects
// is bit 0 of the storage byte (dce.c: `unsigned : 1`).
impl context {
    pub fn reorder_dtor_effects(&self) -> u32 {
        (self.reorder_dtor_effects[0] & 1) as u32
    }
    pub fn set_reorder_dtor_effects(&mut self, value: u32) {
        let b = &mut self.reorder_dtor_effects[0];
        *b = (*b & !1) | ((value as u8) & 1);
    }
}
pub type zend_bitset = *mut zend_ulong;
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
pub const ZEND_FREE_VOID_CAST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BIND_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_BIND_IMPLICIT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_BIND_EXPLICIT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1;
pub const ZEND_SUB: ::core::ffi::c_int = 2;
pub const ZEND_MUL: ::core::ffi::c_int = 3;
pub const ZEND_DIV: ::core::ffi::c_int = 4;
pub const ZEND_MOD: ::core::ffi::c_int = 5;
pub const ZEND_SL: ::core::ffi::c_int = 6;
pub const ZEND_SR: ::core::ffi::c_int = 7;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8;
pub const ZEND_BW_OR: ::core::ffi::c_int = 9;
pub const ZEND_BW_AND: ::core::ffi::c_int = 10;
pub const ZEND_BW_XOR: ::core::ffi::c_int = 11;
pub const ZEND_POW: ::core::ffi::c_int = 12;
pub const ZEND_BW_NOT: ::core::ffi::c_int = 13;
pub const ZEND_BOOL_NOT: ::core::ffi::c_int = 14;
pub const ZEND_BOOL_XOR: ::core::ffi::c_int = 15;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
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
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_CASE: ::core::ffi::c_int = 48 as ::core::ffi::c_int;
pub const ZEND_CHECK_VAR: ::core::ffi::c_int = 49;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_BOOL: ::core::ffi::c_int = 52;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56;
pub const ZEND_BEGIN_SILENCE: ::core::ffi::c_int = 57;
pub const ZEND_END_SILENCE: ::core::ffi::c_int = 58;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_RECV: ::core::ffi::c_int = 63;
pub const ZEND_RECV_INIT: ::core::ffi::c_int = 64;
pub const ZEND_NEW: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73;
pub const ZEND_UNSET_VAR: ::core::ffi::c_int = 74;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_IS: ::core::ffi::c_int = 89;
pub const ZEND_FETCH_DIM_IS: ::core::ffi::c_int = 90;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101;
pub const ZEND_EXT_FCALL_BEGIN: ::core::ffi::c_int = 102;
pub const ZEND_EXT_FCALL_END: ::core::ffi::c_int = 103;
pub const ZEND_TICKS: ::core::ffi::c_int = 105;
pub const ZEND_THROW: ::core::ffi::c_int = 108;
pub const ZEND_ISSET_ISEMPTY_VAR: ::core::ffi::c_int = 114;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115;
pub const ZEND_STRLEN: ::core::ffi::c_int = 121;
pub const ZEND_DEFINED: ::core::ffi::c_int = 122;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_ECHO: ::core::ffi::c_int = 136;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147 as ::core::ffi::c_int;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_UNSET_CV: ::core::ffi::c_int = 153 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_CV: ::core::ffi::c_int = 154;
pub const ZEND_YIELD: ::core::ffi::c_int = 160;
pub const ZEND_YIELD_FROM: ::core::ffi::c_int = 166;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_SPACESHIP: ::core::ffi::c_int = 170;
pub const ZEND_FUNC_NUM_ARGS: ::core::ffi::c_int = 171;
pub const ZEND_FUNC_GET_ARGS: ::core::ffi::c_int = 172;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_THIS: ::core::ffi::c_int = 186;
pub const ZEND_IN_ARRAY: ::core::ffi::c_int = 189;
pub const ZEND_COUNT: ::core::ffi::c_int = 190;
pub const ZEND_GET_TYPE: ::core::ffi::c_int = 193;
pub const ZEND_ARRAY_KEY_EXISTS: ::core::ffi::c_int = 194;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196 as ::core::ffi::c_int;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_VERIFY_NEVER_TYPE: ::core::ffi::c_int = 201;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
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
    // (Same replacement as round 3's fixup-zend_API.py.)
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
#[inline(always)]
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ssa_is_no_val_use(
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
    mut var: ::core::ffi::c_int,
) -> bool {
    if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
        || (*opline).opcode as ::core::ffi::c_int == ZEND_UNSET_CV
        || (*opline).opcode as ::core::ffi::c_int == ZEND_BIND_GLOBAL
        || (*opline).opcode as ::core::ffi::c_int == ZEND_BIND_STATIC
    {
        return (*ssa_op).op1_use == var && (*ssa_op).op2_use != var;
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_R
        || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_RW
    {
        return (*ssa_op).op2_use == var && (*ssa_op).op1_use != var;
    }
    if (*ssa_op).result_use == var
        && (*opline).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_ELEMENT
        && (*opline).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_UNPACK
    {
        return (*ssa_op).op1_use != var && (*ssa_op).op2_use != var;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_rename_defs_of_instr(
    mut ssa: *mut zend_ssa,
    mut ssa_op: *mut zend_ssa_op,
) {
    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
        if (*ssa_op).op1_use >= 0 as ::core::ffi::c_int {
            zend_ssa_rename_var_uses(
                ssa,
                (*ssa_op).op1_def,
                (*ssa_op).op1_use,
                1 as ::core::ffi::c_int != 0,
            );
        }
        (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).definition = -(1 as ::core::ffi::c_int);
        (*ssa_op).op1_def = -(1 as ::core::ffi::c_int);
    }
    if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int {
        if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int {
            zend_ssa_rename_var_uses(
                ssa,
                (*ssa_op).op2_def,
                (*ssa_op).op2_use,
                1 as ::core::ffi::c_int != 0,
            );
        }
        (*(*ssa).vars.offset((*ssa_op).op2_def as isize)).definition = -(1 as ::core::ffi::c_int);
        (*ssa_op).op2_def = -(1 as ::core::ffi::c_int);
    }
    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
        if (*ssa_op).result_use >= 0 as ::core::ffi::c_int {
            zend_ssa_rename_var_uses(
                ssa,
                (*ssa_op).result_def,
                (*ssa_op).result_use,
                1 as ::core::ffi::c_int != 0,
            );
        }
        (*(*ssa).vars.offset((*ssa_op).result_def as isize)).definition =
            -(1 as ::core::ffi::c_int);
        (*ssa_op).result_def = -(1 as ::core::ffi::c_int);
    }
}
pub const ZEND_FUNC_VARARG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_ulong_ntz(mut num: zend_ulong) -> ::core::ffi::c_int {
    return num.trailing_zeros() as i32;
}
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
unsafe extern "C" fn zend_bitset_excl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh7 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh7 = (*fresh7 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong)))
        as zend_ulong;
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
unsafe extern "C" fn zend_bitset_first(
    mut set: zend_bitset,
    mut len: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set.offset(i as isize) != 0 {
            return (ZEND_BITSET_ELM_SIZE as usize)
                .wrapping_mul(8 as usize)
                .wrapping_mul(i as usize)
                .wrapping_add(zend_ulong_ntz(*set.offset(i as isize)) as usize)
                as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return -(1 as ::core::ffi::c_int);
}
#[inline]
unsafe extern "C" fn zend_bitset_pop_first(
    mut set: zend_bitset,
    mut len: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = zend_bitset_first(set, len);
    if i >= 0 as ::core::ffi::c_int {
        zend_bitset_excl(set, i as uint32_t);
    }
    return i;
}
pub const MAY_HAVE_DTOR: ::core::ffi::c_int = MAY_BE_OBJECT
    | MAY_BE_RESOURCE
    | MAY_BE_ARRAY_OF_ARRAY
    | MAY_BE_ARRAY_OF_OBJECT
    | MAY_BE_ARRAY_OF_RESOURCE;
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
        if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn get_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
) -> uint32_t {
    if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) && ssa_var_num >= 0 as ::core::ffi::c_int {
        return (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0;
    } else {
        return (MAY_BE_UNDEF | MAY_BE_RC1) as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_REF as uint32_t
            | MAY_BE_INDIRECT as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t
            | MAY_BE_ARRAY_OF_REF as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op1_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op1.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op1_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op2_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op2.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op2_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
#[inline]
unsafe extern "C" fn is_bad_mod(
    mut ssa: *const zend_ssa,
    mut use_0: ::core::ffi::c_int,
    mut def: ::core::ffi::c_int,
) -> bool {
    if def < 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::flags_any_set((*(*ssa).var_info.offset(use_0 as isize)).type_0, MAY_BE_REF as uint32_t) {
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn may_have_side_effects(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
    mut reorder_dtor_effects: bool,
) -> bool {
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_NOP
        | ZEND_IS_IDENTICAL
        | ZEND_IS_NOT_IDENTICAL
        | ZEND_QM_ASSIGN
        | ZEND_FE_FREE
        | ZEND_TYPE_CHECK
        | ZEND_DEFINED
        | ZEND_ADD
        | ZEND_SUB
        | ZEND_MUL
        | ZEND_POW
        | ZEND_BW_OR
        | ZEND_BW_AND
        | ZEND_BW_XOR
        | ZEND_CONCAT
        | ZEND_FAST_CONCAT
        | ZEND_DIV
        | ZEND_MOD
        | ZEND_BOOL_XOR
        | ZEND_BOOL
        | ZEND_BOOL_NOT
        | ZEND_BW_NOT
        | ZEND_SL
        | ZEND_SR
        | ZEND_IS_EQUAL
        | ZEND_IS_NOT_EQUAL
        | ZEND_IS_SMALLER
        | ZEND_IS_SMALLER_OR_EQUAL
        | ZEND_CASE
        | ZEND_CASE_STRICT
        | ZEND_CAST
        | ZEND_ROPE_INIT
        | ZEND_ROPE_ADD
        | ZEND_INIT_ARRAY
        | ZEND_SPACESHIP
        | ZEND_STRLEN
        | ZEND_COUNT
        | ZEND_GET_TYPE
        | ZEND_ISSET_ISEMPTY_THIS
        | ZEND_ISSET_ISEMPTY_DIM_OBJ
        | ZEND_FETCH_DIM_IS
        | ZEND_ISSET_ISEMPTY_CV
        | ZEND_ISSET_ISEMPTY_VAR
        | ZEND_FETCH_IS
        | ZEND_IN_ARRAY
        | ZEND_FUNC_NUM_ARGS
        | ZEND_FUNC_GET_ARGS
        | ZEND_ARRAY_KEY_EXISTS => return 0 as ::core::ffi::c_int != 0,
        ZEND_FREE => return (*opline).extended_value == ZEND_FREE_VOID_CAST as uint32_t,
        ZEND_ADD_ARRAY_ELEMENT => {
            if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
                && (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_ROPE_END => return 1 as ::core::ffi::c_int != 0,
        ZEND_JMP
        | ZEND_JMPZ
        | ZEND_JMPNZ
        | ZEND_JMPZ_EX
        | ZEND_JMPNZ_EX
        | ZEND_JMP_SET
        | ZEND_COALESCE
        | ZEND_ASSERT_CHECK
        | ZEND_JMP_NULL
        | ZEND_BIND_INIT_STATIC_OR_JMP
        | ZEND_JMP_FRAMELESS => return 1 as ::core::ffi::c_int != 0,
        ZEND_BEGIN_SILENCE
        | ZEND_END_SILENCE
        | ZEND_ECHO
        | ZEND_INCLUDE_OR_EVAL
        | ZEND_THROW
        | ZEND_MATCH_ERROR
        | ZEND_EXT_STMT
        | ZEND_EXT_FCALL_BEGIN
        | ZEND_EXT_FCALL_END
        | ZEND_TICKS
        | ZEND_YIELD
        | ZEND_YIELD_FROM
        | ZEND_VERIFY_NEVER_TYPE => return 1 as ::core::ffi::c_int != 0,
        ZEND_DO_FCALL
        | ZEND_DO_FCALL_BY_NAME
        | ZEND_DO_ICALL
        | ZEND_DO_UCALL
        | ZEND_FRAMELESS_ICALL_0
        | ZEND_FRAMELESS_ICALL_1
        | ZEND_FRAMELESS_ICALL_2
        | ZEND_FRAMELESS_ICALL_3 => return 1 as ::core::ffi::c_int != 0,
        ZEND_RECV | ZEND_RECV_INIT => return 1 as ::core::ffi::c_int != 0,
        ZEND_ASSIGN_REF => return 1 as ::core::ffi::c_int != 0,
        ZEND_ASSIGN => {
            if is_bad_mod(ssa, (*ssa_op).op1_use, (*ssa_op).op1_def) {
                return 1 as ::core::ffi::c_int != 0;
            }
            if !reorder_dtor_effects {
                if (*opline).op2_type as ::core::ffi::c_int != IS_CONST
                    && crate::zend_type_core::flags_any_set(_ssa_op2_info(op_array, ssa, opline, ssa_op), MAY_HAVE_DTOR as uint32_t)
                    && (*(*ssa).vars.offset((*ssa_op).op2_use as isize)).escape_state()
                        as ::core::ffi::c_int
                        != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_UNSET_VAR => return 1 as ::core::ffi::c_int != 0,
        ZEND_UNSET_CV => {
            let mut t1: uint32_t = _ssa_op1_info(op_array, ssa, opline, ssa_op);
            if crate::zend_type_core::flags_any_set(t1, MAY_BE_REF as uint32_t) {
                return 1 as ::core::ffi::c_int != 0;
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_PRE_INC | ZEND_POST_INC | ZEND_PRE_DEC | ZEND_POST_DEC => {
            return is_bad_mod(ssa, (*ssa_op).op1_use, (*ssa_op).op1_def);
        }
        ZEND_ASSIGN_OP => {
            return is_bad_mod(ssa, (*ssa_op).op1_use, (*ssa_op).op1_def) as ::core::ffi::c_int
                != 0
                || (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                    as ::core::ffi::c_int
                    != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int;
        }
        ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ => {
            if crate::zend_type_core::value_is_nonzero(is_bad_mod(ssa, (*ssa_op).op1_use, (*ssa_op).op1_def) as ::core::ffi::c_int)
                || (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                    as ::core::ffi::c_int
                    != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            if !reorder_dtor_effects {
                opline = opline.offset(1);
                ssa_op = ssa_op.offset(1);
                if (*opline).op1_type as ::core::ffi::c_int != IS_CONST
                    && crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_HAVE_DTOR as uint32_t)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_PRE_INC_OBJ | ZEND_PRE_DEC_OBJ | ZEND_POST_INC_OBJ | ZEND_POST_DEC_OBJ => {
            if crate::zend_type_core::value_is_nonzero(is_bad_mod(ssa, (*ssa_op).op1_use, (*ssa_op).op1_def) as ::core::ffi::c_int)
                || (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                    as ::core::ffi::c_int
                    != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_BIND_STATIC => {
            if crate::zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
                if (*opline).extended_value & (ZEND_BIND_IMPLICIT | ZEND_BIND_EXPLICIT) as uint32_t
                    != 0
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_BIND_REF as uint32_t)
                    && (*opline).op2_type as ::core::ffi::c_int != IS_UNUSED
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        ZEND_CHECK_VAR => {
            return crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_UNDEF as uint32_t);
        }
        ZEND_FE_RESET_R | ZEND_FE_RESET_RW => {
            return _ssa_op1_info(op_array, ssa, opline, ssa_op) & MAY_BE_ANY as uint32_t
                != MAY_BE_ARRAY as uint32_t;
        }
        _ => return 1 as ::core::ffi::c_int != 0,
    };
}
#[inline(always)]
unsafe extern "C" fn add_to_worklists(
    mut ctx: *mut context,
    mut var_num: ::core::ffi::c_int,
    mut check: ::core::ffi::c_int,
) {
    let mut var: *mut zend_ssa_var =
        (*(*ctx).ssa).vars.offset(var_num as isize) as *mut zend_ssa_var;
    if (*var).definition >= 0 as ::core::ffi::c_int {
        if crate::zend_type_core::value_is_zero(check)
            || zend_bitset_in((*ctx).instr_dead, (*var).definition as uint32_t)
                as ::core::ffi::c_int
                != 0
        {
            zend_bitset_incl((*ctx).instr_worklist, (*var).definition as uint32_t);
        }
    } else if crate::zend_type_core::ptr_is_present((*var).definition_phi.is_null()) {
        if crate::zend_type_core::value_is_zero(check)
            || crate::zend_type_core::value_is_nonzero(zend_bitset_in((*ctx).phi_dead, var_num as uint32_t) as ::core::ffi::c_int)
        {
            zend_bitset_incl((*ctx).phi_worklist, var_num as uint32_t);
        }
    }
}
#[inline]
unsafe extern "C" fn add_to_phi_worklist_no_val(
    mut ctx: *mut context,
    mut var_num: ::core::ffi::c_int,
) {
    let mut var: *mut zend_ssa_var =
        (*(*ctx).ssa).vars.offset(var_num as isize) as *mut zend_ssa_var;
    if crate::zend_type_core::ptr_is_present((*var).definition_phi.is_null())
        && crate::zend_type_core::value_is_nonzero(zend_bitset_in((*ctx).phi_dead, var_num as uint32_t) as ::core::ffi::c_int)
    {
        zend_bitset_incl((*ctx).phi_worklist_no_val, var_num as uint32_t);
    }
}
#[inline(always)]
unsafe extern "C" fn add_operands_to_worklists(
    mut ctx: *mut context,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
    mut ssa: *mut zend_ssa,
    mut check: ::core::ffi::c_int,
) {
    if (*ssa_op).result_use >= 0 as ::core::ffi::c_int {
        add_to_worklists(ctx, (*ssa_op).result_use, check);
    }
    if (*ssa_op).op1_use >= 0 as ::core::ffi::c_int {
        if !zend_ssa_is_no_val_use(opline, ssa_op, (*ssa_op).op1_use)
            || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                && crate::zend_type_core::flags_any_set((*(*ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0, MAY_BE_REF as uint32_t)
        {
            add_to_worklists(ctx, (*ssa_op).op1_use, check);
        } else {
            add_to_phi_worklist_no_val(ctx, (*ssa_op).op1_use);
        }
    }
    if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int {
        if !zend_ssa_is_no_val_use(opline, ssa_op, (*ssa_op).op2_use)
            || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_R
                && crate::zend_type_core::flags_any_set((*(*ssa).var_info.offset((*ssa_op).op2_use as isize)).type_0, MAY_BE_REF as uint32_t)
        {
            add_to_worklists(ctx, (*ssa_op).op2_use, check);
        } else {
            add_to_phi_worklist_no_val(ctx, (*ssa_op).op2_use);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn add_phi_sources_to_worklists(
    mut ctx: *mut context,
    mut phi: *mut zend_ssa_phi,
    mut check: ::core::ffi::c_int,
) {
    let mut ssa: *mut zend_ssa = (*ctx).ssa;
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
        add_to_worklists(ctx, source, check);
        _i += 1;
    }
}
#[inline]
unsafe extern "C" fn is_var_dead(mut ctx: *mut context, mut var_num: ::core::ffi::c_int) -> bool {
    let mut var: *mut zend_ssa_var =
        (*(*ctx).ssa).vars.offset(var_num as isize) as *mut zend_ssa_var;
    if crate::zend_type_core::ptr_is_present((*var).definition_phi.is_null()) {
        return zend_bitset_in((*ctx).phi_dead, var_num as uint32_t);
    } else if (*var).definition >= 0 as ::core::ffi::c_int {
        return zend_bitset_in((*ctx).instr_dead, (*var).definition as uint32_t);
    } else {
        return var_num >= (*(*ctx).op_array).last_var;
    };
}
unsafe extern "C" fn try_remove_var_def(
    mut ctx: *mut context,
    mut free_var: ::core::ffi::c_int,
    mut use_chain: ::core::ffi::c_int,
    mut opline: *mut zend_op,
) -> bool {
    if use_chain >= 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut var: *mut zend_ssa_var =
        (*(*ctx).ssa).vars.offset(free_var as isize) as *mut zend_ssa_var;
    let mut def: ::core::ffi::c_int = (*var).definition;
    if def >= 0 as ::core::ffi::c_int {
        let mut def_op: *mut zend_ssa_op =
            (*(*ctx).ssa).ops.offset(def as isize) as *mut zend_ssa_op;
        if (*def_op).result_def == free_var
            && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
            && (*var).use_chain as ::core::ffi::c_long
                == opline.offset_from((*(*ctx).op_array).opcodes) as ::core::ffi::c_long
        {
            let mut def_opline: *mut zend_op =
                (*(*ctx).op_array).opcodes.offset(def as isize) as *mut zend_op;
            match (*def_opline).opcode as ::core::ffi::c_int {
                ZEND_ASSIGN
                | ZEND_ASSIGN_REF
                | ZEND_ASSIGN_DIM
                | ZEND_ASSIGN_OBJ
                | ZEND_ASSIGN_OBJ_REF
                | ZEND_ASSIGN_STATIC_PROP
                | ZEND_ASSIGN_STATIC_PROP_REF
                | ZEND_ASSIGN_OP
                | ZEND_ASSIGN_DIM_OP
                | ZEND_ASSIGN_OBJ_OP
                | ZEND_ASSIGN_STATIC_PROP_OP
                | ZEND_PRE_INC
                | ZEND_PRE_DEC
                | ZEND_PRE_INC_OBJ
                | ZEND_PRE_DEC_OBJ
                | ZEND_DO_ICALL
                | ZEND_DO_UCALL
                | ZEND_DO_FCALL_BY_NAME
                | ZEND_DO_FCALL
                | ZEND_INCLUDE_OR_EVAL
                | ZEND_YIELD
                | ZEND_YIELD_FROM
                | ZEND_ASSERT_CHECK => {
                    (*def_opline).result_type = IS_UNUSED as uint8_t;
                    (*def_opline).result.var = 0 as uint32_t;
                    (*def_op).result_def = -(1 as ::core::ffi::c_int);
                    (*var).definition = -(1 as ::core::ffi::c_int);
                    return 1 as ::core::ffi::c_int != 0;
                }
                _ => {}
            }
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn may_be_refcounted(mut type_0: uint32_t) -> bool {
    return type_0
        & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
            as uint32_t
        != 0 as uint32_t;
}
#[inline]
unsafe extern "C" fn is_free_of_live_var(
    mut ctx: *mut context,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) -> bool {
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_FREE => {
            if (*(*(*ctx).ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0
                & (MAY_BE_REF | MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t
                != 0 as uint32_t
                && !may_be_refcounted(
                    (*(*(*ctx).ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0,
                )
            {
                return 0 as ::core::ffi::c_int != 0;
            }
        }
        ZEND_FE_FREE => {}
        _ => return 0 as ::core::ffi::c_int != 0,
    }
    return !is_var_dead(ctx, (*ssa_op).op1_use);
}
unsafe extern "C" fn dce_instr(
    mut ctx: *mut context,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) -> bool {
    let mut ssa: *mut zend_ssa = (*ctx).ssa;
    let mut free_var: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut free_var_type: uint8_t = 0;
    if (*opline).opcode as ::core::ffi::c_int == ZEND_NOP {
        return 0 as ::core::ffi::c_int != 0;
    }
    if is_free_of_live_var(ctx, opline, ssa_op) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
        && !is_var_dead(ctx, (*ssa_op).op1_use)
    {
        if !try_remove_var_def(ctx, (*ssa_op).op1_use, (*ssa_op).op1_use_chain, opline) {
            if may_be_refcounted((*(*ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0)
                as ::core::ffi::c_int
                != 0
                && (*opline).opcode as ::core::ffi::c_int != ZEND_CASE
                && (*opline).opcode as ::core::ffi::c_int != ZEND_CASE_STRICT
            {
                free_var = (*ssa_op).op1_use;
                free_var_type = (*opline).op1_type;
            }
        }
    }
    if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
        && !is_var_dead(ctx, (*ssa_op).op2_use)
    {
        if !try_remove_var_def(ctx, (*ssa_op).op2_use, (*ssa_op).op2_use_chain, opline) {
            if may_be_refcounted((*(*ssa).var_info.offset((*ssa_op).op2_use as isize)).type_0) {
                if free_var >= 0 as ::core::ffi::c_int {
                    zend_bitset_excl(
                        (*ctx).instr_dead,
                        opline.offset_from((*(*ctx).op_array).opcodes) as ::core::ffi::c_long
                            as uint32_t,
                    );
                    return 0 as ::core::ffi::c_int != 0;
                }
                free_var = (*ssa_op).op2_use;
                free_var_type = (*opline).op2_type;
            }
        }
    }
    zend_ssa_rename_defs_of_instr((*ctx).ssa, ssa_op);
    zend_ssa_remove_instr((*ctx).ssa, opline, ssa_op);
    if free_var >= 0 as ::core::ffi::c_int {
        (*opline).opcode = ZEND_FREE as uint8_t;
        (*opline).op1.var =
            (((*(*ssa).vars.offset(free_var as isize)).var + ZEND_CALL_FRAME_SLOT) as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
        (*opline).op1_type = free_var_type;
        (*opline).extended_value = 0 as uint32_t;
        (*ssa_op).op1_use = free_var;
        (*ssa_op).op1_use_chain = (*(*ssa).vars.offset(free_var as isize)).use_chain;
        (*(*ssa).vars.offset(free_var as isize)).use_chain =
            ssa_op.offset_from((*ssa).ops) as ::core::ffi::c_long as ::core::ffi::c_int;
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn get_common_phi_source(
    mut ssa: *mut zend_ssa,
    mut phi: *mut zend_ssa_phi,
) -> ::core::ffi::c_int {
    let mut common_source: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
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
        if !(source == (*phi).ssa_var) {
            if common_source == -(1 as ::core::ffi::c_int) {
                common_source = source;
            } else if common_source != source {
                return -(1 as ::core::ffi::c_int);
            }
        }
        _i += 1;
    }
    return common_source;
}
unsafe extern "C" fn try_remove_trivial_phi(mut ctx: *mut context, mut phi: *mut zend_ssa_phi) {
    let mut ssa: *mut zend_ssa = (*ctx).ssa;
    if (*phi).pi < 0 as ::core::ffi::c_int {
        let mut common_source: ::core::ffi::c_int = get_common_phi_source(ssa, phi);
        if common_source >= 0 as ::core::ffi::c_int {
            zend_ssa_rename_var_uses(
                ssa,
                (*phi).ssa_var,
                common_source,
                1 as ::core::ffi::c_int != 0,
            );
            zend_ssa_remove_phi(ssa, phi);
        }
    }
}
#[inline]
unsafe extern "C" fn may_break_varargs(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut ssa_op: *const zend_ssa_op,
) -> bool {
    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
        && ((*(*ssa).vars.offset((*ssa_op).op1_def as isize)).var as uint32_t)
            < (*op_array).num_args
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int
        && ((*(*ssa).vars.offset((*ssa_op).op2_def as isize)).var as uint32_t)
            < (*op_array).num_args
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int
        && ((*(*ssa).vars.offset((*ssa_op).result_def as isize)).var as uint32_t)
            < (*op_array).num_args
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn may_throw_dce_exception(mut opline: *const zend_op) -> bool {
    return (*opline).opcode as ::core::ffi::c_int == ZEND_ADD_ARRAY_ELEMENT
        && (*opline).op2_type as ::core::ffi::c_int == IS_UNUSED;
}
#[no_mangle]
pub unsafe extern "C" fn dce_optimize_op_array(
    mut op_array: *mut zend_op_array,
    mut optimizer_ctx: *mut zend_optimizer_ctx,
    mut ssa: *mut zend_ssa,
    mut reorder_dtor_effects: bool,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut has_varargs: bool = crate::zend_type_core::flags_any_set((*ssa).cfg.flags, ZEND_FUNC_VARARG as uint32_t);
    let mut ctx: context = context {
        ssa: ::core::ptr::null_mut::<zend_ssa>(),
        op_array: ::core::ptr::null_mut::<zend_op_array>(),
        instr_dead: ::core::ptr::null_mut::<zend_ulong>(),
        phi_dead: ::core::ptr::null_mut::<zend_ulong>(),
        instr_worklist: ::core::ptr::null_mut::<zend_ulong>(),
        phi_worklist: ::core::ptr::null_mut::<zend_ulong>(),
        phi_worklist_no_val: ::core::ptr::null_mut::<zend_ulong>(),
        instr_worklist_len: 0,
        phi_worklist_len: 0,
        reorder_dtor_effects: [0; 1],
        c2rust_padding: [0; 7],
    };
    ctx.ssa = ssa;
    ctx.op_array = op_array;
    ctx.set_reorder_dtor_effects(
        reorder_dtor_effects as ::core::ffi::c_uint as ::core::ffi::c_uint,
    );
    let mut checkpoint: *mut ::core::ffi::c_void = zend_arena_checkpoint((*optimizer_ctx).arena);
    ctx.instr_worklist_len = zend_bitset_len((*op_array).last);
    ctx.instr_worklist = zend_arena_calloc(
        &raw mut (*optimizer_ctx).arena,
        ctx.instr_worklist_len as size_t,
        ::core::mem::size_of::<zend_ulong>() as size_t,
    ) as zend_bitset;
    ctx.phi_worklist_len = zend_bitset_len((*ssa).vars_count as uint32_t);
    ctx.phi_worklist = zend_arena_calloc(
        &raw mut (*optimizer_ctx).arena,
        ctx.phi_worklist_len as size_t,
        ::core::mem::size_of::<zend_ulong>() as size_t,
    ) as zend_bitset;
    ctx.phi_worklist_no_val = zend_arena_calloc(
        &raw mut (*optimizer_ctx).arena,
        ctx.phi_worklist_len as size_t,
        ::core::mem::size_of::<zend_ulong>() as size_t,
    ) as zend_bitset;
    ctx.instr_dead = zend_arena_calloc(
        &raw mut (*optimizer_ctx).arena,
        ctx.instr_worklist_len as size_t,
        ::core::mem::size_of::<zend_ulong>() as size_t,
    ) as zend_bitset;
    ctx.phi_dead = zend_arena_alloc(
        &raw mut (*optimizer_ctx).arena,
        (ctx.phi_worklist_len as size_t)
            .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
    ) as zend_bitset;
    memset(
        ctx.phi_dead as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        (::core::mem::size_of::<zend_ulong>() as size_t)
            .wrapping_mul(ctx.phi_worklist_len as size_t),
    );
    let mut _i: ::core::ffi::c_int = 0;
    _i = 0 as ::core::ffi::c_int;
    while _i < (*ssa).cfg.blocks_count {
        phi = (*(*ssa).blocks.offset(_i as isize)).phis;
        while crate::zend_type_core::ptr_is_present(phi.is_null()) {
            if (*phi).var >= (*op_array).last_var
                && may_be_refcounted((*(*ssa).var_info.offset((*phi).ssa_var as isize)).type_0)
                    as ::core::ffi::c_int
                    != 0
            {
                zend_bitset_excl(ctx.phi_dead, (*phi).ssa_var as uint32_t);
                add_phi_sources_to_worklists(&raw mut ctx, phi, 0 as ::core::ffi::c_int);
            }
            phi = (*phi).next;
        }
        _i += 1;
    }
    let mut b: ::core::ffi::c_int = (*ssa).cfg.blocks_count;
    while b > 0 as ::core::ffi::c_int {
        let mut op_data: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        b -= 1;
        let mut block: *mut zend_basic_block =
            (*ssa).cfg.blocks.offset(b as isize) as *mut zend_basic_block;
        if crate::zend_type_core::flags_are_clear((*block).flags, ZEND_BB_REACHABLE as uint32_t) {
            continue;
        }
        i = (*block).start.wrapping_add((*block).len) as ::core::ffi::c_int;
        while i as uint32_t > (*block).start {
            i -= 1;
            if (*(*op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
                == ZEND_OP_DATA
            {
                op_data = i;
            } else {
                if zend_bitset_in(ctx.instr_worklist, i as uint32_t) {
                    zend_bitset_excl(ctx.instr_worklist, i as uint32_t);
                    add_operands_to_worklists(
                        &raw mut ctx,
                        (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                        (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                        ssa,
                        0 as ::core::ffi::c_int,
                    );
                    if op_data >= 0 as ::core::ffi::c_int {
                        add_operands_to_worklists(
                            &raw mut ctx,
                            (*op_array).opcodes.offset(op_data as isize) as *mut zend_op,
                            (*ssa).ops.offset(op_data as isize) as *mut zend_ssa_op,
                            ssa,
                            0 as ::core::ffi::c_int,
                        );
                    }
                } else if may_have_side_effects(
                    op_array,
                    ssa,
                    (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                    (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                    ctx.reorder_dtor_effects() != 0,
                ) as ::core::ffi::c_int
                    != 0
                    || zend_may_throw(
                        (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                        (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                        op_array,
                        ssa,
                    ) as ::core::ffi::c_int
                        != 0
                        && !may_throw_dce_exception(
                            (*op_array).opcodes.offset(i as isize) as *mut zend_op
                        )
                    || crate::zend_type_core::value_is_nonzero(has_varargs as ::core::ffi::c_int)
                        && may_break_varargs(
                            op_array,
                            ssa,
                            (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                        ) as ::core::ffi::c_int
                            != 0
                {
                    if (*(*op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
                        == ZEND_NEW
                        && (*(*op_array)
                            .opcodes
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .opcode as ::core::ffi::c_int
                            == ZEND_DO_FCALL
                        && (*(*ssa).ops.offset(i as isize)).result_def >= 0 as ::core::ffi::c_int
                        && (*(*ssa)
                            .vars
                            .offset((*(*ssa).ops.offset(i as isize)).result_def as isize))
                        .escape_state() as ::core::ffi::c_int
                            == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                    {
                        zend_bitset_incl(ctx.instr_dead, i as uint32_t);
                        zend_bitset_incl(ctx.instr_dead, (i + 1 as ::core::ffi::c_int) as uint32_t);
                    } else {
                        add_operands_to_worklists(
                            &raw mut ctx,
                            (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                            (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                            ssa,
                            0 as ::core::ffi::c_int,
                        );
                        if op_data >= 0 as ::core::ffi::c_int {
                            add_operands_to_worklists(
                                &raw mut ctx,
                                (*op_array).opcodes.offset(op_data as isize) as *mut zend_op,
                                (*ssa).ops.offset(op_data as isize) as *mut zend_ssa_op,
                                ssa,
                                0 as ::core::ffi::c_int,
                            );
                        }
                    }
                } else {
                    zend_bitset_incl(ctx.instr_dead, i as uint32_t);
                    if op_data >= 0 as ::core::ffi::c_int {
                        zend_bitset_incl(ctx.instr_dead, op_data as uint32_t);
                    }
                }
                op_data = -(1 as ::core::ffi::c_int);
            }
        }
    }
    while !zend_bitset_empty(ctx.instr_worklist, ctx.instr_worklist_len)
        || !zend_bitset_empty(ctx.phi_worklist, ctx.phi_worklist_len)
    {
        loop {
            i = zend_bitset_pop_first(ctx.instr_worklist, ctx.instr_worklist_len);
            if !(i >= 0 as ::core::ffi::c_int) {
                break;
            }
            zend_bitset_excl(ctx.instr_dead, i as uint32_t);
            add_operands_to_worklists(
                &raw mut ctx,
                (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                ssa,
                1 as ::core::ffi::c_int,
            );
            if (i as uint32_t) < (*op_array).last
                && ((*(*op_array)
                    .opcodes
                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                .opcode as ::core::ffi::c_int
                    == ZEND_OP_DATA
                    || (*(*op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
                        == ZEND_NEW
                        && (*(*op_array)
                            .opcodes
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .opcode as ::core::ffi::c_int
                            == ZEND_DO_FCALL)
            {
                zend_bitset_excl(ctx.instr_dead, (i + 1 as ::core::ffi::c_int) as uint32_t);
                add_operands_to_worklists(
                    &raw mut ctx,
                    (*op_array)
                        .opcodes
                        .offset((i + 1 as ::core::ffi::c_int) as isize)
                        as *mut zend_op,
                    (*ssa).ops.offset((i + 1 as ::core::ffi::c_int) as isize) as *mut zend_ssa_op,
                    ssa,
                    1 as ::core::ffi::c_int,
                );
            }
        }
        loop {
            i = zend_bitset_pop_first(ctx.phi_worklist, ctx.phi_worklist_len);
            if !(i >= 0 as ::core::ffi::c_int) {
                break;
            }
            zend_bitset_excl(ctx.phi_dead, i as uint32_t);
            zend_bitset_excl(ctx.phi_worklist_no_val, i as uint32_t);
            add_phi_sources_to_worklists(
                &raw mut ctx,
                (*(*ssa).vars.offset(i as isize)).definition_phi,
                1 as ::core::ffi::c_int,
            );
        }
    }
    let mut _set: zend_bitset = ctx.instr_dead;
    let mut _i_0: uint32_t = 0;
    let mut _len: uint32_t = ctx.instr_worklist_len;
    _i_0 = 0 as uint32_t;
    while _i_0 < _len {
        let mut _x: zend_ulong = *_set.offset(_i_0 as isize);
        if crate::zend_type_core::value_is_nonzero(_x) {
            i = (ZEND_BITSET_ELM_SIZE as usize)
                .wrapping_mul(8 as usize)
                .wrapping_mul(_i_0 as usize) as ::core::ffi::c_int;
            while crate::zend_type_core::value_is_nonzero(_x) {
                if !(_x & 1 as zend_ulong == 0) {
                    removed_ops += dce_instr(
                        &raw mut ctx,
                        (*op_array).opcodes.offset(i as isize) as *mut zend_op,
                        (*ssa).ops.offset(i as isize) as *mut zend_ssa_op,
                    ) as ::core::ffi::c_int;
                }
                _x >>= 1 as ::core::ffi::c_ulong;
                i += 1;
            }
        }
        _i_0 = _i_0.wrapping_add(1);
    }
    loop {
        i = zend_bitset_pop_first(ctx.phi_worklist_no_val, ctx.phi_worklist_len);
        if !(i >= 0 as ::core::ffi::c_int) {
            break;
        }
        let mut phi_0: *mut zend_ssa_phi = (*(*ssa).vars.offset(i as isize)).definition_phi;
        let mut source: ::core::ffi::c_int = 0;
        zend_bitset_excl(ctx.phi_dead, i as uint32_t);
        let mut _phi: *mut zend_ssa_phi = phi_0;
        let mut _i_1: ::core::ffi::c_int = 0;
        let mut _end: ::core::ffi::c_int = if (*phi_0).pi >= 0 as ::core::ffi::c_int {
            1 as ::core::ffi::c_int
        } else {
            (*(*ssa).cfg.blocks.offset((*phi_0).block as isize)).predecessors_count
        };
        _i_1 = 0 as ::core::ffi::c_int;
        while _i_1 < _end {
            source = *(*_phi).sources.offset(_i_1 as isize);
            add_to_phi_worklist_no_val(&raw mut ctx, source);
            _i_1 += 1;
        }
    }
    let mut _i_2: ::core::ffi::c_int = 0;
    _i_2 = 0 as ::core::ffi::c_int;
    while _i_2 < (*ssa).cfg.blocks_count {
        phi = (*(*ssa).blocks.offset(_i_2 as isize)).phis;
        while crate::zend_type_core::ptr_is_present(phi.is_null()) {
            if zend_bitset_in(ctx.phi_dead, (*phi).ssa_var as uint32_t) {
                zend_ssa_remove_uses_of_var(ssa, (*phi).ssa_var);
                zend_ssa_remove_phi(ssa, phi);
            } else {
                try_remove_trivial_phi(&raw mut ctx, phi);
            }
            phi = (*phi).next;
        }
        _i_2 += 1;
    }
    zend_arena_release(&raw mut (*optimizer_ctx).arena, checkpoint);
    return removed_ops;
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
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
pub const MAY_BE_ARRAY_OF_ARRAY: ::core::ffi::c_int = MAY_BE_ARRAY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_OBJECT: ::core::ffi::c_int = MAY_BE_OBJECT << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_RESOURCE: ::core::ffi::c_int = MAY_BE_RESOURCE << MAY_BE_ARRAY_SHIFT;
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
pub const MAY_BE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
