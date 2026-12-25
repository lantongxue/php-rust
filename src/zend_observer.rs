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
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_vm_set_opcode_handler(opcode: *mut zend_op);
    fn zend_get_op_array_extension_handles(
        module_name: *const ::core::ffi::c_char,
        handles: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_get_internal_function_extension_handles(
        module_name: *const ::core::ffi::c_char,
        handles: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
pub type zend_observer_fcall_begin_handler =
    Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type zend_observer_fcall_end_handler =
    Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_observer_fcall_handlers {
    pub begin: zend_observer_fcall_begin_handler,
    pub end: zend_observer_fcall_end_handler,
}
pub type zend_observer_fcall_handlers = _zend_observer_fcall_handlers;
pub type zend_observer_fcall_init =
    Option<unsafe extern "C" fn(*mut zend_execute_data) -> zend_observer_fcall_handlers>;
pub type zend_observer_fiber_destroy_handler =
    Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_observer_fiber_switch_handler =
    Option<unsafe extern "C" fn(*mut zend_fiber_context, *mut zend_fiber_context) -> ()>;
pub type zend_observer_fiber_init_handler =
    Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_observer_error_cb = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut zend_string, uint32_t, *mut zend_string) -> (),
>;
pub type zend_observer_class_linked_cb =
    Option<unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> ()>;
pub type zend_observer_function_declared_cb =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut zend_string) -> ()>;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_GENERATOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_OBSERVER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_OBSERVER_NOT_OBSERVED: *mut ::core::ffi::c_void =
    2 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
static mut zend_observers_fcall_list: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_function_declared_callbacks: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_class_linked_callbacks: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_error_callbacks: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_fiber_init: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_fiber_switch: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
static mut zend_observer_fiber_destroy: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
#[no_mangle]
pub static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut zend_observer_fcall_internal_function_extension: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut zend_observer_errors_observed: bool = false;
#[no_mangle]
pub static mut zend_observer_function_declared_observed: bool = false;
#[no_mangle]
pub static mut zend_observer_class_linked_observed: bool = false;
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fcall_register(mut init: zend_observer_fcall_init) {
    zend_llist_add_element(
        &raw mut zend_observers_fcall_list,
        &raw mut init as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_startup() {
    zend_llist_init(
        &raw mut zend_observers_fcall_list,
        ::core::mem::size_of::<zend_observer_fcall_init>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_function_declared_callbacks,
        ::core::mem::size_of::<zend_observer_function_declared_cb>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_class_linked_callbacks,
        ::core::mem::size_of::<zend_observer_class_linked_cb>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_error_callbacks,
        ::core::mem::size_of::<zend_observer_error_cb>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_fiber_init,
        ::core::mem::size_of::<zend_observer_fiber_init_handler>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_fiber_switch,
        ::core::mem::size_of::<zend_observer_fiber_switch_handler>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut zend_observer_fiber_destroy,
        ::core::mem::size_of::<zend_observer_fiber_destroy_handler>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_observer_fcall_op_array_extension = -(1 as ::core::ffi::c_int);
    zend_observer_fcall_internal_function_extension = -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_post_startup() {
    if crate::zend_type_core::value_is_nonzero(zend_observers_fcall_list.count) {
        zend_observer_fcall_op_array_extension = zend_get_op_array_extension_handles(
            b"Zend Observer\0" as *const u8 as *const ::core::ffi::c_char,
            zend_observers_fcall_list.count as ::core::ffi::c_int * 2 as ::core::ffi::c_int,
        );
        zend_observer_fcall_internal_function_extension =
            zend_get_internal_function_extension_handles(
                b"Zend Observer\0" as *const u8 as *const ::core::ffi::c_char,
                zend_observers_fcall_list.count as ::core::ffi::c_int * 2 as ::core::ffi::c_int,
            );
        zend_vm_set_opcode_handler(&raw mut executor_globals.call_trampoline_op);
        zend_vm_set_opcode_handler(&raw mut executor_globals.exception_op as *mut zend_op);
        zend_vm_set_opcode_handler(
            (&raw mut executor_globals.exception_op as *mut zend_op)
                .offset(1 as ::core::ffi::c_int as isize),
        );
        zend_vm_set_opcode_handler(
            (&raw mut executor_globals.exception_op as *mut zend_op)
                .offset(2 as ::core::ffi::c_int as isize),
        );
        let mut zif: *mut zend_internal_function =
            ::core::ptr::null_mut::<zend_internal_function>();
        let mut __ht: *const HashTable = compiler_globals.function_table;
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
                zif = (*_z).value.ptr as *mut zend_internal_function;
                (*zif).T = (*zif).T.wrapping_add(1);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut __ht_0: *const HashTable = compiler_globals.class_table;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                ce = (*_z_0).value.ptr as *mut zend_class_entry;
                let mut __ht_1: *const HashTable = &raw mut (*ce).function_table;
                let mut _p_0: *mut Bucket = (*__ht_1)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_0: *const Bucket = (*__ht_1)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_1).nNumUsed as isize);
                while _p_0 != _end_0 as *mut Bucket {
                    let mut _z_1: *mut zval = &raw mut (*_p_0).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_1 = (*_z_1).value.zv as *mut zval;
                    }
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        zif = (*_z_1).value.ptr as *mut zend_internal_function;
                        (*zif).T = (*zif).T.wrapping_add(1);
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
            _p = _p.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_activate() {
    executor_globals.current_observed_frame = ::core::ptr::null_mut::<zend_execute_data>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_shutdown() {
    zend_llist_destroy(&raw mut zend_observers_fcall_list);
    zend_llist_destroy(&raw mut zend_observer_function_declared_callbacks);
    zend_llist_destroy(&raw mut zend_observer_class_linked_callbacks);
    zend_llist_destroy(&raw mut zend_observer_error_callbacks);
    zend_llist_destroy(&raw mut zend_observer_fiber_init);
    zend_llist_destroy(&raw mut zend_observer_fiber_switch);
    zend_llist_destroy(&raw mut zend_observer_fiber_destroy);
}
unsafe extern "C" fn zend_observer_fcall_install(mut execute_data: *mut zend_execute_data) {
    let mut list: *mut zend_llist = &raw mut zend_observers_fcall_list;
    let mut function: *mut zend_function = (*execute_data).func;
    let mut begin_handlers: *mut zend_observer_fcall_begin_handler =
        ((if (*function).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*function).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*function).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler;
    let mut begin_handlers_start: *mut zend_observer_fcall_begin_handler = begin_handlers;
    let mut end_handlers: *mut zend_observer_fcall_end_handler =
        (begin_handlers as *mut zend_observer_fcall_end_handler).offset((*list).count as isize);
    let mut end_handlers_start: *mut zend_observer_fcall_end_handler = end_handlers;
    *begin_handlers = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        zend_observer_fcall_begin_handler,
    >(ZEND_OBSERVER_NOT_OBSERVED);
    *end_handlers = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        zend_observer_fcall_end_handler,
    >(ZEND_OBSERVER_NOT_OBSERVED);
    let mut has_handlers: bool = false_0 != 0;
    let mut element: *mut zend_llist_element = (*list).head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        let mut init: zend_observer_fcall_init = None;
        memcpy(
            &raw mut init as *mut ::core::ffi::c_void,
            &raw mut (*element).data as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_observer_fcall_init>() as size_t,
        );
        let mut handlers: zend_observer_fcall_handlers =
            init.expect("non-null function pointer")(execute_data as *mut zend_execute_data);
        if handlers.begin.is_some() {
            let fresh1 = begin_handlers;
            begin_handlers = begin_handlers.offset(1);
            *fresh1 = handlers.begin;
            has_handlers = true_0 != 0;
        }
        if handlers.end.is_some() {
            let fresh2 = end_handlers;
            end_handlers = end_handlers.offset(1);
            *fresh2 = handlers.end;
            has_handlers = true_0 != 0;
        }
        element = (*element).next as *mut zend_llist_element;
    }
    end_handlers = end_handlers.offset(-1);
    while end_handlers_start < end_handlers {
        let mut tmp: zend_observer_fcall_end_handler = *end_handlers;
        *end_handlers = *end_handlers_start;
        *end_handlers_start = tmp;
        end_handlers = end_handlers.offset(-1);
        end_handlers_start = end_handlers_start.offset(1);
    }
    if !has_handlers {
        *begin_handlers_start = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            zend_observer_fcall_begin_handler,
        >(ZEND_OBSERVER_NONE_OBSERVED);
    }
}
unsafe extern "C" fn zend_observer_remove_handler(
    mut first_handler: *mut *mut ::core::ffi::c_void,
    mut old_handler: *mut ::core::ffi::c_void,
    mut next_handler: *mut *mut ::core::ffi::c_void,
) -> bool {
    let mut registered_observers: size_t = zend_observers_fcall_list.count;
    let mut last_handler: *mut *mut ::core::ffi::c_void = first_handler
        .offset(registered_observers as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut cur_handler: *mut *mut ::core::ffi::c_void = first_handler;
    while cur_handler <= last_handler {
        if *cur_handler == old_handler {
            if crate::zend_type_core::value_is_one(registered_observers)
                || cur_handler == first_handler
                    && (*cur_handler.offset(1 as ::core::ffi::c_int as isize)).is_null()
            {
                *cur_handler = ZEND_OBSERVER_NOT_OBSERVED;
                *next_handler = NULL;
            } else {
                if cur_handler != last_handler {
                    memmove(
                        cur_handler as *mut ::core::ffi::c_void,
                        cur_handler.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_void>() as size_t)
                            .wrapping_mul(last_handler.offset_from(cur_handler)
                                as ::core::ffi::c_long
                                as size_t),
                    );
                }
                *last_handler = NULL;
                *next_handler = *cur_handler;
            }
            return true_0 != 0;
        }
        cur_handler = cur_handler.offset(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_add_begin_handler(
    mut function: *mut zend_function,
    mut begin: zend_observer_fcall_begin_handler,
) {
    let mut registered_observers: size_t = zend_observers_fcall_list.count;
    let mut first_handler: *mut zend_observer_fcall_begin_handler =
        ((if (*function).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*function).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*function).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler;
    let mut last_handler: *mut zend_observer_fcall_begin_handler = first_handler
        .offset(registered_observers as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    if *first_handler
        == ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_begin_handler>(
            ZEND_OBSERVER_NOT_OBSERVED,
        )
        || *first_handler
            == ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_begin_handler>(
                ZEND_OBSERVER_NONE_OBSERVED,
            )
    {
        *first_handler = begin;
    } else {
        let mut cur_handler: *mut zend_observer_fcall_begin_handler =
            first_handler.offset(1 as ::core::ffi::c_int as isize);
        while cur_handler <= last_handler {
            if (*cur_handler).is_none() {
                *cur_handler = begin;
                return;
            }
            cur_handler = cur_handler.offset(1);
        }
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_remove_begin_handler(
    mut function: *mut zend_function,
    mut begin: zend_observer_fcall_begin_handler,
    mut next: *mut zend_observer_fcall_begin_handler,
) -> bool {
    let mut begin_handlers: *mut *mut ::core::ffi::c_void =
        ((if (*function).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*function).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*function).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler
            as *mut *mut ::core::ffi::c_void;
    if zend_observer_remove_handler(
        begin_handlers,
        ::core::mem::transmute::<zend_observer_fcall_begin_handler, *mut ::core::ffi::c_void>(
            begin,
        ),
        next as *mut *mut ::core::ffi::c_void,
    ) {
        if *begin_handlers == ZEND_OBSERVER_NOT_OBSERVED {
            let mut registered_observers: size_t = zend_observers_fcall_list.count;
            if *begin_handlers.offset(registered_observers as isize) == ZEND_OBSERVER_NOT_OBSERVED {
                *begin_handlers = ZEND_OBSERVER_NONE_OBSERVED;
            }
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_add_end_handler(
    mut function: *mut zend_function,
    mut end: zend_observer_fcall_end_handler,
) {
    let mut registered_observers: size_t = zend_observers_fcall_list.count;
    let mut begin_handler: *mut *mut ::core::ffi::c_void =
        ((if (*function).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*function).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*function).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler
            as *mut *mut ::core::ffi::c_void;
    let mut end_handler: *mut zend_observer_fcall_end_handler = (begin_handler
        as *mut zend_observer_fcall_end_handler)
        .offset(registered_observers as isize);
    if *end_handler
        != ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_end_handler>(
            ZEND_OBSERVER_NOT_OBSERVED,
        )
    {
        memmove(
            end_handler.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            end_handler as *const ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_observer_fcall_end_handler>() as size_t)
                .wrapping_mul(registered_observers.wrapping_sub(1 as size_t)),
        );
    } else if *begin_handler == ZEND_OBSERVER_NONE_OBSERVED {
        *begin_handler = ZEND_OBSERVER_NOT_OBSERVED;
    }
    *end_handler = end;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_remove_end_handler(
    mut function: *mut zend_function,
    mut end: zend_observer_fcall_end_handler,
    mut next: *mut zend_observer_fcall_end_handler,
) -> bool {
    let mut registered_observers: size_t = zend_observers_fcall_list.count;
    let mut begin_handlers: *mut *mut ::core::ffi::c_void =
        ((if (*function).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*function).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*function).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler
            as *mut *mut ::core::ffi::c_void;
    let mut end_handlers: *mut *mut ::core::ffi::c_void =
        begin_handlers.offset(registered_observers as isize);
    if zend_observer_remove_handler(
        end_handlers,
        ::core::mem::transmute::<zend_observer_fcall_end_handler, *mut ::core::ffi::c_void>(end),
        next as *mut *mut ::core::ffi::c_void,
    ) {
        if *begin_handlers == ZEND_OBSERVER_NOT_OBSERVED
            && *end_handlers == ZEND_OBSERVER_NOT_OBSERVED
        {
            *begin_handlers = ZEND_OBSERVER_NONE_OBSERVED;
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn prev_observed_frame(
    mut execute_data: *mut zend_execute_data,
) -> *mut *mut zend_execute_data {
    let mut func: *mut zend_function = (*execute_data).func;
    return &raw mut (*(execute_data as *mut zval).offset(
        ((::core::mem::size_of::<zend_execute_data>() as usize)
            .wrapping_add(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(1 as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int
            + (if crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int) {
                (*func).op_array.last_var as uint32_t
            } else {
                (*execute_data).This.u2.num_args
            })
            .wrapping_add((*func).common.T)
            .wrapping_sub(1 as uint32_t) as ::core::ffi::c_int) as isize,
    ))
    .value
    .ptr as *mut *mut zend_execute_data;
}
unsafe extern "C" fn _zend_observe_fcall_begin(mut execute_data: *mut zend_execute_data) {
    if !(zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int)) {
        return;
    }
    zend_observer_fcall_begin_specialized(execute_data as *mut zend_execute_data, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fcall_begin_prechecked(
    mut execute_data: *mut zend_execute_data,
    mut handler: *mut zend_observer_fcall_begin_handler,
) {
    let mut possible_handlers_end: *mut zend_observer_fcall_begin_handler =
        handler.offset(zend_observers_fcall_list.count as isize);
    if (*handler).is_none() {
        zend_observer_fcall_install(execute_data);
        if zend_observer_handler_is_unobserved(handler) {
            return;
        }
    }
    let mut end_handler: *mut zend_observer_fcall_end_handler =
        possible_handlers_end as *mut zend_observer_fcall_end_handler;
    if *end_handler
        != ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_end_handler>(
            ZEND_OBSERVER_NOT_OBSERVED,
        )
    {
        let ref mut fresh0 = *prev_observed_frame(execute_data);
        *fresh0 = executor_globals.current_observed_frame as *mut zend_execute_data;
        executor_globals.current_observed_frame = execute_data as *mut zend_execute_data;
        if *handler
            == ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_begin_handler>(
                ZEND_OBSERVER_NOT_OBSERVED,
            )
        {
            return;
        }
    }
    loop {
        (*handler).expect("non-null function pointer")(execute_data as *mut zend_execute_data);
        handler = handler.offset(1);
        if !(handler != possible_handlers_end && (*handler).is_some()) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_generator_resume(mut execute_data: *mut zend_execute_data) {
    _zend_observe_fcall_begin(execute_data);
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fcall_begin(mut execute_data: *mut zend_execute_data) {
    if crate::zend_type_core::flags_are_clear((*(*execute_data).func).common.fn_flags, ZEND_ACC_GENERATOR as uint32_t) {
        _zend_observe_fcall_begin(execute_data);
    }
}
#[inline]
unsafe extern "C" fn call_end_observers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut func: *mut zend_function = (*execute_data).func;
    let mut handler: *mut zend_observer_fcall_end_handler =
        (((if (*func).common.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*func).common.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*func).common.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut *mut ::core::ffi::c_void)
            .offset(
                (if crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int) {
                    zend_observer_fcall_op_array_extension
                } else {
                    zend_observer_fcall_internal_function_extension
                }) as isize,
            ) as *mut *mut ::core::ffi::c_void as *mut zend_observer_fcall_begin_handler
            as *mut zend_observer_fcall_end_handler)
            .offset(zend_observers_fcall_list.count as isize);
    if (*handler).is_none()
        || *handler
            == ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_end_handler>(
                ZEND_OBSERVER_NOT_OBSERVED,
            )
    {
        return;
    }
    let mut possible_handlers_end: *mut zend_observer_fcall_end_handler =
        handler.offset(zend_observers_fcall_list.count as isize);
    loop {
        (*handler).expect("non-null function pointer")(
            execute_data as *mut zend_execute_data,
            return_value,
        );
        handler = handler.offset(1);
        if !(handler != possible_handlers_end && (*handler).is_some()) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fcall_end_prechecked(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    call_end_observers(execute_data, return_value);
    executor_globals.current_observed_frame =
        *prev_observed_frame(execute_data) as *mut zend_execute_data;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fcall_end_all() {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_observed_frame as *mut zend_execute_data;
    let mut original_execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    executor_globals.current_observed_frame = ::core::ptr::null_mut::<zend_execute_data>();
    while crate::zend_type_core::ptr_is_present(execute_data.is_null()) {
        executor_globals.current_execute_data = execute_data as *mut _zend_execute_data;
        call_end_observers(execute_data, ::core::ptr::null_mut::<zval>());
        execute_data = *prev_observed_frame(execute_data);
    }
    executor_globals.current_execute_data = original_execute_data as *mut _zend_execute_data;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_function_declared_register(
    mut cb: zend_observer_function_declared_cb,
) {
    zend_observer_function_declared_observed = true_0 != 0;
    zend_llist_add_element(
        &raw mut zend_observer_function_declared_callbacks,
        &raw mut cb as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _zend_observer_function_declared_notify(
    mut op_array: *mut zend_op_array,
    mut name: *mut zend_string,
) {
    if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_IGNORE_OBSERVER as uint32_t) {
        return;
    }
    let mut element: *mut zend_llist_element = zend_observer_function_declared_callbacks.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        let mut callback: zend_observer_function_declared_cb = *(&raw mut (*element).data
            as *mut ::core::ffi::c_char
            as *mut zend_observer_function_declared_cb);
        callback.expect("non-null function pointer")(op_array, name);
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_class_linked_register(
    mut cb: zend_observer_class_linked_cb,
) {
    zend_observer_class_linked_observed = true_0 != 0;
    zend_llist_add_element(
        &raw mut zend_observer_class_linked_callbacks,
        &raw mut cb as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _zend_observer_class_linked_notify(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
) {
    if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_IGNORE_OBSERVER as uint32_t) {
        return;
    }
    let mut element: *mut zend_llist_element = zend_observer_class_linked_callbacks.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        let mut callback: zend_observer_class_linked_cb = *(&raw mut (*element).data
            as *mut ::core::ffi::c_char
            as *mut zend_observer_class_linked_cb);
        callback.expect("non-null function pointer")(ce, name);
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_error_register(mut cb: zend_observer_error_cb) {
    zend_observer_errors_observed = true_0 != 0;
    zend_llist_add_element(
        &raw mut zend_observer_error_callbacks,
        &raw mut cb as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _zend_observer_error_notify(
    mut type_0: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    mut error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    let mut element: *mut zend_llist_element = zend_observer_error_callbacks.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        let mut callback: zend_observer_error_cb =
            *(&raw mut (*element).data as *mut ::core::ffi::c_char as *mut zend_observer_error_cb);
        callback.expect("non-null function pointer")(type_0, error_filename, error_lineno, message);
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_init_register(
    mut handler: zend_observer_fiber_init_handler,
) {
    zend_llist_add_element(
        &raw mut zend_observer_fiber_init,
        &raw mut handler as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_switch_register(
    mut handler: zend_observer_fiber_switch_handler,
) {
    zend_llist_add_element(
        &raw mut zend_observer_fiber_switch,
        &raw mut handler as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_destroy_register(
    mut handler: zend_observer_fiber_destroy_handler,
) {
    zend_llist_add_element(
        &raw mut zend_observer_fiber_destroy,
        &raw mut handler as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_init_notify(
    mut initializing: *mut zend_fiber_context,
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut callback: zend_observer_fiber_init_handler = None;
    (*initializing).top_observed_frame = ::core::ptr::null_mut::<zend_execute_data>();
    element = zend_observer_fiber_init.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        callback = *(&raw mut (*element).data as *mut ::core::ffi::c_char
            as *mut zend_observer_fiber_init_handler);
        callback.expect("non-null function pointer")(initializing);
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_switch_notify(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut callback: zend_observer_fiber_switch_handler = None;
    if (*from).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_observer_fcall_end_all();
    }
    element = zend_observer_fiber_switch.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        callback = *(&raw mut (*element).data as *mut ::core::ffi::c_char
            as *mut zend_observer_fiber_switch_handler);
        callback.expect("non-null function pointer")(from, to);
        element = (*element).next as *mut zend_llist_element;
    }
    (*from).top_observed_frame = executor_globals.current_observed_frame;
    executor_globals.current_observed_frame = (*to).top_observed_frame;
}
#[no_mangle]
pub unsafe extern "C" fn zend_observer_fiber_destroy_notify(
    mut destroying: *mut zend_fiber_context,
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut callback: zend_observer_fiber_destroy_handler = None;
    element = zend_observer_fiber_destroy.head;
    while crate::zend_type_core::ptr_is_present(element.is_null()) {
        callback = *(&raw mut (*element).data as *mut ::core::ffi::c_char
            as *mut zend_observer_fiber_destroy_handler);
        callback.expect("non-null function pointer")(destroying);
        element = (*element).next as *mut zend_llist_element;
    }
}
pub const ZEND_OBSERVER_NONE_OBSERVED: *mut ::core::ffi::c_void =
    3 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
#[inline(always)]
unsafe extern "C" fn zend_observer_handler_is_unobserved(
    mut handler: *mut zend_observer_fcall_begin_handler,
) -> bool {
    return *handler
        == ::core::mem::transmute::<*mut ::core::ffi::c_void, zend_observer_fcall_begin_handler>(
            ZEND_OBSERVER_NONE_OBSERVED,
        );
}
#[inline(always)]
unsafe extern "C" fn zend_observer_fcall_has_no_observers(
    mut execute_data: *mut zend_execute_data,
    mut allow_generator: bool,
    mut handler: *mut *mut zend_observer_fcall_begin_handler,
) -> bool {
    let mut function: *mut zend_function = (*execute_data).func;
    let mut runtime_cache__ptr: *mut ::core::ffi::c_void =
        (*function).common.run_time_cache__ptr as *mut ::core::ffi::c_void;
    if (*function).common.fn_flags
        & (ZEND_ACC_CALL_VIA_TRAMPOLINE
            | (if crate::zend_type_core::value_is_nonzero(allow_generator as ::core::ffi::c_int) {
                0 as ::core::ffi::c_int
            } else {
                ZEND_ACC_GENERATOR
            })) as uint32_t
        != 0
    {
        return true_0 != 0;
    }
    if crate::zend_type_core::ptr_is_absent(runtime_cache__ptr.is_null()) {
        return true_0 != 0;
    }
    *handler = ((if runtime_cache__ptr as uintptr_t & 1 as ::core::ffi::c_long as uintptr_t != 0 {
        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset(runtime_cache__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void)
    } else {
        runtime_cache__ptr
    }) as *mut zend_observer_fcall_begin_handler)
        .offset(
            (if (*function).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
                zend_observer_fcall_op_array_extension
            } else {
                zend_observer_fcall_internal_function_extension
            }) as isize,
        );
    return zend_observer_handler_is_unobserved(*handler);
}
#[inline(always)]
unsafe extern "C" fn zend_observer_fcall_begin_specialized(
    mut execute_data: *mut zend_execute_data,
    mut allow_generator: bool,
) {
    let mut handler: *mut zend_observer_fcall_begin_handler =
        ::core::ptr::null_mut::<zend_observer_fcall_begin_handler>();
    if !zend_observer_fcall_has_no_observers(execute_data, allow_generator, &raw mut handler) {
        zend_observer_fcall_begin_prechecked(execute_data as *mut zend_execute_data, handler);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
