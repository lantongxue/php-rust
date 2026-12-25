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
    static mut zend_flf_functions: *mut *mut zend_function;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_foreach_op_array(
        script: *mut zend_script,
        func: zend_op_array_func_t,
        context: *mut ::core::ffi::c_void,
    );
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn zend_optimizer_get_called_func(
        script: *mut zend_script,
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        is_prototype: *mut bool,
    ) -> *mut zend_function;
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
pub type zend_op_array_func_t =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> ()>;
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
pub struct _zend_func_info {
    pub num: ::core::ffi::c_int,
    pub flags: uint32_t,
    pub ssa: zend_ssa,
    pub caller_info: *mut zend_call_info,
    pub callee_info: *mut zend_call_info,
    pub call_map: *mut *mut zend_call_info,
    pub return_info: zend_ssa_var_info,
}
pub type zend_call_info = _zend_call_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_info {
    pub caller_op_array: *mut zend_op_array,
    pub caller_init_opline: *mut zend_op,
    pub caller_call_opline: *mut zend_op,
    pub callee_func: *mut zend_function,
    pub next_caller: *mut zend_call_info,
    pub next_callee: *mut zend_call_info,
    pub recursive: bool,
    pub send_unpack: bool,
    pub named_args: bool,
    pub is_prototype: bool,
    pub is_frameless: bool,
    pub num_args: ::core::ffi::c_int,
    pub arg_info: [zend_send_arg_info; 1],
}
pub type zend_send_arg_info = _zend_send_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_send_arg_info {
    pub opline: *mut zend_op,
}
pub type zend_func_info = _zend_func_info;
pub type zend_bitset = *mut zend_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_graph {
    pub op_arrays_count: ::core::ffi::c_int,
    pub op_arrays: *mut *mut zend_op_array,
    pub func_infos: *mut zend_func_info,
}
pub type zend_call_graph = _zend_call_graph;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_INIT_FCALL_BY_NAME: ::core::ffi::c_int = 59;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106;
pub const ZEND_INIT_METHOD_CALL: ::core::ffi::c_int = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: ::core::ffi::c_int = 113;
pub const ZEND_SEND_VAL_EX: ::core::ffi::c_int = 116;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_INIT_USER_CALL: ::core::ffi::c_int = 118;
pub const ZEND_SEND_ARRAY: ::core::ffi::c_int = 119;
pub const ZEND_SEND_USER: ::core::ffi::c_int = 120;
pub const ZEND_INIT_DYNAMIC_CALL: ::core::ffi::c_int = 128;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_CALLABLE_CONVERT: ::core::ffi::c_int = 202;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: ::core::ffi::c_int = 209;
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
pub const ZEND_CALL_TREE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_CALLS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE_DIRECTLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE_INDIRECTLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_op_array_calc(
    mut op_array: *mut zend_op_array,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut call_graph: *mut zend_call_graph = context as *mut zend_call_graph;
    (*call_graph).op_arrays_count += 1;
}
unsafe extern "C" fn zend_op_array_collect(
    mut op_array: *mut zend_op_array,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut call_graph: *mut zend_call_graph = context as *mut zend_call_graph;
    let mut func_info: *mut zend_func_info = (*call_graph)
        .func_infos
        .offset((*call_graph).op_arrays_count as isize);
    let mut pinfo: *mut *mut zend_func_info =
        (&raw mut (*op_array).reserved as *mut *mut ::core::ffi::c_void)
            .offset(zend_func_info_rid as isize) as *mut *mut ::core::ffi::c_void
            as *mut *mut zend_func_info;
    *pinfo = func_info;
    let ref mut fresh7 = *(*call_graph)
        .op_arrays
        .offset((*call_graph).op_arrays_count as isize);
    *fresh7 = op_array;
    (*func_info).num = (*call_graph).op_arrays_count;
    (*call_graph).op_arrays_count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn zend_analyze_calls(
    mut arena: *mut *mut zend_arena,
    mut script: *mut zend_script,
    mut build_flags: uint32_t,
    mut op_array: *mut zend_op_array,
    mut func_info: *mut zend_func_info,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut opline: *mut zend_op = (*op_array).opcodes;
    let mut end: *mut zend_op = opline.offset((*op_array).last as isize);
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
    let mut call: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut call_stack: *mut *mut zend_call_info = ::core::ptr::null_mut::<*mut zend_call_info>();
    let mut use_heap: bool = false;
    let mut is_prototype: bool = false;
    use_heap = (((*op_array).last as usize)
        .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    call_stack = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*op_array).last as size_t)
                        .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as size_t),
                )
            } else {
                _emalloc_huge(
                    ((*op_array).last as size_t)
                        .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as size_t),
                )
            }
        } else {
            _emalloc(
                ((*op_array).last as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((*op_array).last as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_call_info>() as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut *mut zend_call_info;
    call_info = ::core::ptr::null_mut::<zend_call_info>();
    while opline != end {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_INIT_FCALL
            | ZEND_INIT_METHOD_CALL
            | ZEND_INIT_STATIC_METHOD_CALL
            | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL => {
                let ref mut fresh8 = *call_stack.offset(call as isize);
                *fresh8 = call_info;
                func =
                    zend_optimizer_get_called_func(script, op_array, opline, &raw mut is_prototype);
                if crate::zend_type_core::ptr_is_present(func.is_null()) {
                    call_info = zend_arena_calloc(
                        arena,
                        1 as size_t,
                        (::core::mem::size_of::<zend_call_info>() as size_t).wrapping_add(
                            (::core::mem::size_of::<zend_send_arg_info>() as size_t).wrapping_mul(
                                ((*opline).extended_value as ::core::ffi::c_int
                                    - 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        ),
                    ) as *mut zend_call_info;
                    (*call_info).caller_op_array = op_array;
                    (*call_info).caller_init_opline = opline;
                    (*call_info).caller_call_opline = ::core::ptr::null_mut::<zend_op>();
                    (*call_info).callee_func = func;
                    (*call_info).num_args = (*opline).extended_value as ::core::ffi::c_int;
                    (*call_info).next_callee = (*func_info).callee_info;
                    (*call_info).is_prototype = is_prototype;
                    (*call_info).is_frameless = false_0 != 0;
                    (*func_info).callee_info = call_info;
                    if crate::zend_type_core::flags_any_set(build_flags, ZEND_CALL_TREE as uint32_t) {
                        (*call_info).next_caller = ::core::ptr::null_mut::<zend_call_info>();
                    } else if (*func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION
                        || (*func).op_array.filename != (*script).filename
                    {
                        (*call_info).next_caller = ::core::ptr::null_mut::<zend_call_info>();
                    } else {
                        let mut callee_func_info: *mut zend_func_info = (*func).op_array.reserved
                            [zend_func_info_rid as usize]
                            as *mut zend_func_info;
                        if crate::zend_type_core::ptr_is_present(callee_func_info.is_null()) {
                            (*call_info).next_caller = (*callee_func_info).caller_info;
                            (*callee_func_info).caller_info = call_info;
                        } else {
                            (*call_info).next_caller = ::core::ptr::null_mut::<zend_call_info>();
                        }
                    }
                } else {
                    call_info = ::core::ptr::null_mut::<zend_call_info>();
                }
                call += 1;
            }
            ZEND_INIT_FCALL_BY_NAME
            | ZEND_INIT_NS_FCALL_BY_NAME
            | ZEND_INIT_DYNAMIC_CALL
            | ZEND_NEW
            | ZEND_INIT_USER_CALL => {
                let ref mut fresh9 = *call_stack.offset(call as isize);
                *fresh9 = call_info;
                call_info = ::core::ptr::null_mut::<zend_call_info>();
                call += 1;
            }
            ZEND_FRAMELESS_ICALL_0
            | ZEND_FRAMELESS_ICALL_1
            | ZEND_FRAMELESS_ICALL_2
            | ZEND_FRAMELESS_ICALL_3 => {
                func = *zend_flf_functions.offset((*opline).extended_value as isize);
                let mut call_info_0: *mut zend_call_info = zend_arena_calloc(
                    arena,
                    1 as size_t,
                    ::core::mem::size_of::<zend_call_info>() as size_t,
                ) as *mut zend_call_info;
                (*call_info_0).caller_op_array = op_array;
                (*call_info_0).caller_init_opline = opline;
                (*call_info_0).caller_call_opline = ::core::ptr::null_mut::<zend_op>();
                (*call_info_0).callee_func = func;
                (*call_info_0).num_args =
                    (*opline).opcode as ::core::ffi::c_int - ZEND_FRAMELESS_ICALL_0;
                (*call_info_0).next_callee = (*func_info).callee_info;
                (*call_info_0).is_prototype = false_0 != 0;
                (*call_info_0).is_frameless = true_0 != 0;
                (*call_info_0).next_caller = ::core::ptr::null_mut::<zend_call_info>();
                (*func_info).callee_info = call_info_0;
            }
            ZEND_DO_FCALL
            | ZEND_DO_ICALL
            | ZEND_DO_UCALL
            | ZEND_DO_FCALL_BY_NAME
            | ZEND_CALLABLE_CONVERT => {
                (*func_info).flags |= ZEND_FUNC_HAS_CALLS as uint32_t;
                if crate::zend_type_core::ptr_is_present(call_info.is_null()) {
                    (*call_info).caller_call_opline = opline;
                }
                call -= 1;
                call_info = *call_stack.offset(call as isize);
            }
            ZEND_SEND_VAL
            | ZEND_SEND_VAR
            | ZEND_SEND_VAL_EX
            | ZEND_SEND_VAR_EX
            | ZEND_SEND_FUNC_ARG
            | ZEND_SEND_REF
            | ZEND_SEND_VAR_NO_REF
            | ZEND_SEND_VAR_NO_REF_EX
            | ZEND_SEND_USER => {
                if crate::zend_type_core::ptr_is_present(call_info.is_null()) {
                    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                        (*call_info).named_args = 1 as ::core::ffi::c_int != 0;
                    } else {
                        let mut num: uint32_t = (*opline).op2.num;
                        if crate::zend_type_core::value_is_positive(num) {
                            num = num.wrapping_sub(1);
                        }
                        let ref mut fresh10 = (*(&raw mut (*call_info).arg_info
                            as *mut zend_send_arg_info)
                            .offset(num as isize))
                        .opline;
                        *fresh10 = opline;
                    }
                }
            }
            ZEND_SEND_ARRAY | ZEND_SEND_UNPACK => {
                if crate::zend_type_core::ptr_is_present(call_info.is_null()) {
                    (*call_info).send_unpack = 1 as ::core::ffi::c_int != 0;
                }
            }
            _ => {}
        }
        opline = opline.offset(1);
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(call_stack as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn zend_is_indirectly_recursive(
    mut root: *mut zend_op_array,
    mut op_array: *mut zend_op_array,
    mut visited: zend_bitset,
) -> bool {
    let mut func_info: *mut zend_func_info = ::core::ptr::null_mut::<zend_func_info>();
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
    let mut ret: bool = 0 as ::core::ffi::c_int != 0;
    if op_array == root {
        return 1 as ::core::ffi::c_int != 0;
    }
    func_info = (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    if zend_bitset_in(visited, (*func_info).num as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    zend_bitset_incl(visited, (*func_info).num as uint32_t);
    call_info = (*func_info).caller_info;
    while crate::zend_type_core::ptr_is_present(call_info.is_null()) {
        if zend_is_indirectly_recursive(root, (*call_info).caller_op_array, visited) {
            (*call_info).recursive = 1 as ::core::ffi::c_int != 0;
            ret = 1 as ::core::ffi::c_int != 0;
        }
        call_info = (*call_info).next_caller;
    }
    return ret;
}
unsafe extern "C" fn zend_analyze_recursion(mut call_graph: *mut zend_call_graph) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut func_info: *mut zend_func_info = ::core::ptr::null_mut::<zend_func_info>();
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
    let mut i: ::core::ffi::c_int = 0;
    let mut set_len: ::core::ffi::c_int =
        zend_bitset_len((*call_graph).op_arrays_count as uint32_t) as ::core::ffi::c_int;
    let mut visited: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut use_heap: bool = false;
    use_heap = ((set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    visited = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (set_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            } else {
                _emalloc_huge(
                    (set_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            }
        } else {
            _emalloc(
                (set_len as size_t).wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (set_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as zend_bitset;
    i = 0 as ::core::ffi::c_int;
    while i < (*call_graph).op_arrays_count {
        op_array = *(*call_graph).op_arrays.offset(i as isize);
        func_info = (*call_graph).func_infos.offset(i as isize);
        call_info = (*func_info).caller_info;
        while crate::zend_type_core::ptr_is_present(call_info.is_null()) {
            if !(*call_info).is_prototype {
                if (*call_info).caller_op_array == op_array {
                    (*call_info).recursive = 1 as ::core::ffi::c_int != 0;
                    (*func_info).flags |=
                        (ZEND_FUNC_RECURSIVE | ZEND_FUNC_RECURSIVE_DIRECTLY) as uint32_t;
                } else {
                    memset(
                        visited as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        (::core::mem::size_of::<zend_ulong>() as size_t)
                            .wrapping_mul(set_len as size_t),
                    );
                    if zend_is_indirectly_recursive(op_array, (*call_info).caller_op_array, visited)
                    {
                        (*call_info).recursive = 1 as ::core::ffi::c_int != 0;
                        (*func_info).flags |=
                            (ZEND_FUNC_RECURSIVE | ZEND_FUNC_RECURSIVE_INDIRECTLY) as uint32_t;
                    }
                }
            }
            call_info = (*call_info).next_caller;
        }
        i += 1;
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(visited as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn zend_sort_op_arrays(mut call_graph: *mut zend_call_graph) {}
#[no_mangle]
pub unsafe extern "C" fn zend_build_call_graph(
    mut arena: *mut *mut zend_arena,
    mut script: *mut zend_script,
    mut call_graph: *mut zend_call_graph,
) {
    (*call_graph).op_arrays_count = 0 as ::core::ffi::c_int;
    zend_foreach_op_array(
        script,
        Some(
            zend_op_array_calc
                as unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> (),
        ),
        call_graph as *mut ::core::ffi::c_void,
    );
    (*call_graph).op_arrays = zend_arena_calloc(
        arena,
        (*call_graph).op_arrays_count as size_t,
        ::core::mem::size_of::<*mut zend_op_array>() as size_t,
    ) as *mut *mut zend_op_array;
    (*call_graph).func_infos = zend_arena_calloc(
        arena,
        (*call_graph).op_arrays_count as size_t,
        ::core::mem::size_of::<zend_func_info>() as size_t,
    ) as *mut zend_func_info;
    (*call_graph).op_arrays_count = 0 as ::core::ffi::c_int;
    zend_foreach_op_array(
        script,
        Some(
            zend_op_array_collect
                as unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> (),
        ),
        call_graph as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_analyze_call_graph(
    mut arena: *mut *mut zend_arena,
    mut script: *mut zend_script,
    mut call_graph: *mut zend_call_graph,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*call_graph).op_arrays_count {
        zend_analyze_calls(
            arena,
            script,
            0 as uint32_t,
            *(*call_graph).op_arrays.offset(i as isize),
            (*call_graph).func_infos.offset(i as isize),
        );
        i += 1;
    }
    zend_analyze_recursion(call_graph);
    zend_sort_op_arrays(call_graph);
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_call_map(
    mut arena: *mut *mut zend_arena,
    mut info: *mut zend_func_info,
    mut op_array: *const zend_op_array,
) -> *mut *mut zend_call_info {
    let mut map: *mut *mut zend_call_info = ::core::ptr::null_mut::<*mut zend_call_info>();
    let mut call: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
    if crate::zend_type_core::ptr_is_absent((*info).callee_info.is_null()) {
        return ::core::ptr::null_mut::<*mut zend_call_info>();
    }
    map = zend_arena_calloc(
        arena,
        ::core::mem::size_of::<*mut zend_call_info>() as size_t,
        (*op_array).last as size_t,
    ) as *mut *mut zend_call_info;
    call = (*info).callee_info;
    while crate::zend_type_core::ptr_is_present(call.is_null()) {
        let mut i: ::core::ffi::c_int = 0;
        let ref mut fresh11 = *map
            .offset((*call).caller_init_opline.offset_from((*op_array).opcodes)
                as ::core::ffi::c_long as isize);
        *fresh11 = call;
        if crate::zend_type_core::ptr_is_present((*call).caller_call_opline.is_null()) {
            let ref mut fresh12 = *map
                .offset((*call).caller_call_opline.offset_from((*op_array).opcodes)
                    as ::core::ffi::c_long as isize);
            *fresh12 = call;
        }
        if !(*call).is_frameless {
            i = 0 as ::core::ffi::c_int;
            while i < (*call).num_args {
                if !(*(&raw mut (*call).arg_info as *mut zend_send_arg_info).offset(i as isize))
                    .opline
                    .is_null()
                {
                    let ref mut fresh13 = *map.offset(
                        (*(&raw mut (*call).arg_info as *mut zend_send_arg_info).offset(i as isize))
                            .opline
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    );
                    *fresh13 = call;
                }
                i += 1;
            }
        }
        call = (*call).next_callee;
    }
    return map;
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
