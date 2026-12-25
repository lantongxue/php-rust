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

extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_std_write_property(
        object: *mut zend_object,
        member: *mut zend_string,
        value: *mut zval,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn object_finit(arg: *mut zval) -> bool;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static zend_empty_array: HashTable;
    fn zend_hash_fupdate(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_finsert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_fnew_array_0() -> *mut HashTable;
    fn _zend_fnew_array(size: uint32_t) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    static mut executor_globals: zend_executor_globals;
    fn php_json_scanner_init(
        scanner: *mut php_json_scanner,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
        options: ::core::ffi::c_int,
    );
    fn php_json_scan(s: *mut php_json_scanner) -> ::core::ffi::c_int;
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type php_json_error_code = ::core::ffi::c_uint;
pub const PHP_JSON_ERROR_NON_BACKED_ENUM: php_json_error_code = 11;
pub const PHP_JSON_ERROR_UTF16: php_json_error_code = 10;
pub const PHP_JSON_ERROR_INVALID_PROPERTY_NAME: php_json_error_code = 9;
pub const PHP_JSON_ERROR_UNSUPPORTED_TYPE: php_json_error_code = 8;
pub const PHP_JSON_ERROR_INF_OR_NAN: php_json_error_code = 7;
pub const PHP_JSON_ERROR_RECURSION: php_json_error_code = 6;
pub const PHP_JSON_ERROR_UTF8: php_json_error_code = 5;
pub const PHP_JSON_ERROR_SYNTAX: php_json_error_code = 4;
pub const PHP_JSON_ERROR_CTRL_CHAR: php_json_error_code = 3;
pub const PHP_JSON_ERROR_STATE_MISMATCH: php_json_error_code = 2;
pub const PHP_JSON_ERROR_DEPTH: php_json_error_code = 1;
pub const PHP_JSON_ERROR_NONE: php_json_error_code = 0;
pub type php_json_ctype = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_json_scanner {
    pub cursor: *mut php_json_ctype,
    pub token: *mut php_json_ctype,
    pub limit: *mut php_json_ctype,
    pub marker: *mut php_json_ctype,
    pub ctxmarker: *mut php_json_ctype,
    pub str_start: *mut php_json_ctype,
    pub pstr: *mut php_json_ctype,
    pub value: zval,
    pub str_esc: ::core::ffi::c_int,
    pub state: ::core::ffi::c_int,
    pub options: ::core::ffi::c_int,
    pub errcode: php_json_error_code,
    pub utf8_invalid: ::core::ffi::c_int,
    pub utf8_invalid_count: ::core::ffi::c_int,
}
pub type php_json_scanner = _php_json_scanner;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_json_parser {
    pub scanner: php_json_scanner,
    pub return_value: *mut zval,
    pub depth: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub methods: php_json_parser_methods,
}
pub type php_json_parser_methods = _php_json_parser_methods;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_json_parser_methods {
    pub array_create: php_json_parser_func_array_create_t,
    pub array_append: php_json_parser_func_array_append_t,
    pub array_start: php_json_parser_func_array_start_t,
    pub array_end: php_json_parser_func_array_end_t,
    pub object_create: php_json_parser_func_object_create_t,
    pub object_update: php_json_parser_func_object_update_t,
    pub object_start: php_json_parser_func_object_start_t,
    pub object_end: php_json_parser_func_object_end_t,
}
pub type php_json_parser_func_object_end_t =
    Option<unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int>;
pub type php_json_parser = _php_json_parser;
pub type php_json_parser_func_object_start_t =
    Option<unsafe extern "C" fn(*mut php_json_parser) -> ::core::ffi::c_int>;
pub type php_json_parser_func_object_update_t = Option<
    unsafe extern "C" fn(
        *mut php_json_parser,
        *mut zval,
        *mut zend_string,
        *mut zval,
    ) -> ::core::ffi::c_int,
>;
pub type php_json_parser_func_object_create_t =
    Option<unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int>;
pub type php_json_parser_func_array_end_t =
    Option<unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int>;
pub type php_json_parser_func_array_start_t =
    Option<unsafe extern "C" fn(*mut php_json_parser) -> ::core::ffi::c_int>;
pub type php_json_parser_func_array_append_t =
    Option<unsafe extern "C" fn(*mut php_json_parser, *mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type php_json_parser_func_array_create_t =
    Option<unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int>;
pub type yy_state_t = yytype_int8;
pub type yytype_int8 = ::core::ffi::c_schar;
#[derive(Copy, Clone)]
#[repr(C)]
pub union PHP_JSON_YYSTYPE {
    pub value: zval,
}
pub type yysymbol_kind_t = ::core::ffi::c_int;
pub const YYSYMBOL_value: yysymbol_kind_t = 31;
pub const YYSYMBOL_key: yysymbol_kind_t = 30;
pub const YYSYMBOL_element: yysymbol_kind_t = 29;
pub const YYSYMBOL_elements: yysymbol_kind_t = 28;
pub const YYSYMBOL_array_end: yysymbol_kind_t = 27;
pub const YYSYMBOL_26_2: yysymbol_kind_t = 26;
pub const YYSYMBOL_array: yysymbol_kind_t = 25;
pub const YYSYMBOL_member: yysymbol_kind_t = 24;
pub const YYSYMBOL_members: yysymbol_kind_t = 23;
pub const YYSYMBOL_object_end: yysymbol_kind_t = 22;
pub const YYSYMBOL_21_1: yysymbol_kind_t = 21;
pub const YYSYMBOL_object: yysymbol_kind_t = 20;
pub const YYSYMBOL_start: yysymbol_kind_t = 19;
pub const YYSYMBOL_YYACCEPT: yysymbol_kind_t = 18;
pub const YYSYMBOL_17_: yysymbol_kind_t = 17;
pub const YYSYMBOL_16_: yysymbol_kind_t = 16;
pub const YYSYMBOL_15_: yysymbol_kind_t = 15;
pub const YYSYMBOL_14_: yysymbol_kind_t = 14;
pub const YYSYMBOL_13_: yysymbol_kind_t = 13;
pub const YYSYMBOL_12_: yysymbol_kind_t = 12;
pub const YYSYMBOL_PHP_JSON_T_ERROR: yysymbol_kind_t = 11;
pub const YYSYMBOL_PHP_JSON_T_EOI: yysymbol_kind_t = 10;
pub const YYSYMBOL_PHP_JSON_T_ESTRING: yysymbol_kind_t = 9;
pub const YYSYMBOL_PHP_JSON_T_STRING: yysymbol_kind_t = 8;
pub const YYSYMBOL_PHP_JSON_T_DOUBLE: yysymbol_kind_t = 7;
pub const YYSYMBOL_PHP_JSON_T_INT: yysymbol_kind_t = 6;
pub const YYSYMBOL_PHP_JSON_T_FALSE: yysymbol_kind_t = 5;
pub const YYSYMBOL_PHP_JSON_T_TRUE: yysymbol_kind_t = 4;
pub const YYSYMBOL_PHP_JSON_T_NUL: yysymbol_kind_t = 3;
pub const YYSYMBOL_YYUNDEF: yysymbol_kind_t = 2;
pub const YYSYMBOL_YYerror: yysymbol_kind_t = 1;
pub const YYSYMBOL_YYEOF: yysymbol_kind_t = 0;
pub const YYSYMBOL_YYEMPTY: yysymbol_kind_t = -2;
pub const PHP_JSON_YYEMPTY: php_json_yytokentype = -2;
pub type yy_state_fast_t = ::core::ffi::c_int;
pub const PHP_JSON_YYEOF: php_json_yytokentype = 0;
pub const PHP_JSON_YYUNDEF: php_json_yytokentype = 257;
pub const PHP_JSON_YYerror: php_json_yytokentype = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub union yyalloc {
    pub yyss_alloc: yy_state_t,
    pub yyvs_alloc: PHP_JSON_YYSTYPE,
}
pub type php_json_yytokentype = ::core::ffi::c_int;
pub const PHP_JSON_T_ERROR: php_json_yytokentype = 266;
pub const PHP_JSON_T_EOI: php_json_yytokentype = 265;
pub const PHP_JSON_T_ESTRING: php_json_yytokentype = 264;
pub const PHP_JSON_T_STRING: php_json_yytokentype = 263;
pub const PHP_JSON_T_DOUBLE: php_json_yytokentype = 262;
pub const PHP_JSON_T_INT: php_json_yytokentype = 261;
pub const PHP_JSON_T_FALSE: php_json_yytokentype = 260;
pub const PHP_JSON_T_TRUE: php_json_yytokentype = 259;
pub const PHP_JSON_T_NUL: php_json_yytokentype = 258;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn _array_finit(mut arg: *mut zval, mut size: size_t) -> bool {
    let mut ht: *mut zend_array = if 0 != 0 {
        if size as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_fnew_array_0() as *mut zend_array
        } else {
            _zend_fnew_array(size as uint32_t) as *mut zend_array
        }
    } else {
        _zend_fnew_array(size as uint32_t) as *mut zend_array
    };
    if php_zend_type_core::ptr_is_absent(ht.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return false_0 != 0;
    }
    let mut __arr: *mut zend_array = ht;
    let mut __z: *mut zval = arg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return true_0 != 0;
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
unsafe extern "C" fn _zend_handle_numeric_str(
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
unsafe extern "C" fn zend_symtable_fupdate(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_fupdate(ht, idx, pData);
    } else {
        return zend_hash_fupdate(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
pub const PHP_JSON_OBJECT_AS_ARRAY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const YYSTACK_GAP_MAXIMUM: ::core::ffi::c_long =
    ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long - 1 as ::core::ffi::c_long;
pub const YYFINAL: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const YYLAST: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const YYNTOKENS: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const YYMAXUTOK: ::core::ffi::c_int = 266 as ::core::ffi::c_int;
static mut yytranslate: [yytype_int8; 267] = [
    0 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
];
pub const YYPACT_NINF: ::core::ffi::c_int = -(16 as ::core::ffi::c_int);
static mut yypact: [yytype_int8; 40] = [
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(9 as ::core::ffi::c_int) as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
];
static mut yydefact: [yytype_int8; 40] = [
    0 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
];
static mut yypgoto: [yytype_int8; 14] = [
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(16 as ::core::ffi::c_int) as yytype_int8,
    -(3 as ::core::ffi::c_int) as yytype_int8,
    -(15 as ::core::ffi::c_int) as yytype_int8,
];
static mut yydefgoto: [yytype_int8; 14] = [
    0 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    33 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
];
static mut yytable: [yytype_int8; 27] = [
    25 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    36 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    37 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    34 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    35 as ::core::ffi::c_int as yytype_int8,
];
static mut yycheck: [yytype_int8; 27] = [
    15 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    34 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
];
static mut yystos: [yytype_int8; 40] = [
    0 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
];
static mut yyr1: [yytype_int8; 30] = [
    0 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
];
static mut yyr2: [yytype_int8; 30] = [
    0 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
];
pub const YYINITDEPTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const YYMAXDEPTH: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
unsafe extern "C" fn yydestruct(
    mut yymsg: *const ::core::ffi::c_char,
    mut yykind: yysymbol_kind_t,
    mut yyvaluep: *mut PHP_JSON_YYSTYPE,
    mut parser: *mut php_json_parser,
) {
    if php_zend_type_core::ptr_is_absent(yymsg.is_null()) {
        yymsg = b"Deleting\0" as *const u8 as *const ::core::ffi::c_char;
    }
    match yykind as ::core::ffi::c_int {
        3 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        4 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        5 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        6 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        7 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        8 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        9 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        19 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        20 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        23 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        24 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        25 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        28 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        29 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        30 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        31 => {
            zval_ptr_dtor_nogc(&raw mut (*yyvaluep).value);
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_json_yyparse(mut parser: *mut php_json_parser) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut yychar: ::core::ffi::c_int = 0;
    static mut yyval_default: PHP_JSON_YYSTYPE = PHP_JSON_YYSTYPE {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    let mut yylval: PHP_JSON_YYSTYPE = yyval_default;
    let mut php_json_yynerrs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystate: yy_state_fast_t = 0 as yy_state_fast_t;
    let mut yyerrstatus: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystacksize: ::core::ffi::c_long = YYINITDEPTH as ::core::ffi::c_long;
    let mut yyssa: [yy_state_t; 200] = [0; 200];
    let mut yyss: *mut yy_state_t = &raw mut yyssa as *mut yy_state_t;
    let mut yyssp: *mut yy_state_t = yyss;
    let mut yyvsa: [PHP_JSON_YYSTYPE; 200] = [PHP_JSON_YYSTYPE {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    }; 200];
    let mut yyvs: *mut PHP_JSON_YYSTYPE = &raw mut yyvsa as *mut PHP_JSON_YYSTYPE;
    let mut yyvsp: *mut PHP_JSON_YYSTYPE = yyvs;
    let mut yyn: ::core::ffi::c_int = 0;
    let mut yyresult: ::core::ffi::c_int = 0;
    let mut yytoken: yysymbol_kind_t = YYSYMBOL_YYEMPTY;
    let mut yyval: PHP_JSON_YYSTYPE = PHP_JSON_YYSTYPE {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    let mut yylen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    yychar = PHP_JSON_YYEMPTY as ::core::ffi::c_int;
    's_54: loop {
        (0 as ::core::ffi::c_int != 0
            && (0 as ::core::ffi::c_int <= yystate && yystate < 40 as ::core::ffi::c_int))
            as ::core::ffi::c_int;
        *yyssp = yystate as yy_state_t;
        if yyss
            .offset(yystacksize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            <= yyssp
        {
            let mut yysize: ::core::ffi::c_long =
                yyssp.offset_from(yyss) as ::core::ffi::c_long + 1 as ::core::ffi::c_long;
            if YYMAXDEPTH as ::core::ffi::c_long <= yystacksize {
                current_block = 1326330791909148776;
                break;
            }
            yystacksize *= 2 as ::core::ffi::c_long;
            if (YYMAXDEPTH as ::core::ffi::c_long) < yystacksize {
                yystacksize = YYMAXDEPTH as ::core::ffi::c_long;
            }
            let mut yyss1: *mut yy_state_t = yyss;
            let mut yyptr: *mut yyalloc = malloc(
                (yystacksize
                    * (::core::mem::size_of::<yy_state_t>() as ::core::ffi::c_long
                        + ::core::mem::size_of::<PHP_JSON_YYSTYPE>() as ::core::ffi::c_long)
                    + (::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long
                        - 1 as ::core::ffi::c_long)) as size_t,
            ) as *mut yyalloc;
            if php_zend_type_core::ptr_is_absent(yyptr.is_null()) {
                current_block = 1326330791909148776;
                break;
            }
            let mut yynewbytes: ::core::ffi::c_long = 0;
            ::libc::memcpy(
                &raw mut (*yyptr).yyss_alloc as *mut ::core::ffi::c_void,
                yyss as *const ::core::ffi::c_void,
                (yysize as usize).wrapping_mul(::core::mem::size_of::<yy_state_t>() as usize)
                    as ::libc::size_t,
            );
            yyss = &raw mut (*yyptr).yyss_alloc;
            yynewbytes = yystacksize * ::core::mem::size_of::<yy_state_t>() as ::core::ffi::c_long
                + YYSTACK_GAP_MAXIMUM;
            yyptr = yyptr.offset(
                (yynewbytes / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long) as isize,
            );
            let mut yynewbytes_0: ::core::ffi::c_long = 0;
            ::libc::memcpy(
                &raw mut (*yyptr).yyvs_alloc as *mut ::core::ffi::c_void,
                yyvs as *const ::core::ffi::c_void,
                (yysize as usize).wrapping_mul(::core::mem::size_of::<PHP_JSON_YYSTYPE>() as usize)
                    as ::libc::size_t,
            );
            yyvs = &raw mut (*yyptr).yyvs_alloc;
            yynewbytes_0 = yystacksize
                * ::core::mem::size_of::<PHP_JSON_YYSTYPE>() as ::core::ffi::c_long
                + YYSTACK_GAP_MAXIMUM;
            yyptr = yyptr.offset(
                (yynewbytes_0 / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long) as isize,
            );
            if yyss1 != &raw mut yyssa as *mut yy_state_t {
                free(yyss1 as *mut ::core::ffi::c_void);
            }
            yyssp = yyss
                .offset(yysize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            yyvsp = yyvs
                .offset(yysize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            if yyss
                .offset(yystacksize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize))
                <= yyssp
            {
                current_block = 13200210066623960424;
                break;
            }
        }
        if yystate == YYFINAL {
            current_block = 15121401062047465135;
            break;
        }
        yyn = yypact[yystate as usize] as ::core::ffi::c_int;
        if yyn == YYPACT_NINF {
            current_block = 18166389760993348450;
        } else {
            if yychar == PHP_JSON_YYEMPTY as ::core::ffi::c_int {
                yychar = php_json_yylex(&raw mut yylval, parser);
            }
            if yychar <= PHP_JSON_YYEOF as ::core::ffi::c_int {
                yychar = PHP_JSON_YYEOF as ::core::ffi::c_int;
                yytoken = YYSYMBOL_YYEOF;
                current_block = 1924505913685386279;
            } else if yychar == PHP_JSON_YYerror as ::core::ffi::c_int {
                yychar = PHP_JSON_YYUNDEF as ::core::ffi::c_int;
                yytoken = YYSYMBOL_YYerror;
                current_block = 1856496261076573937;
            } else {
                yytoken = (if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
                    yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
                } else {
                    YYSYMBOL_YYUNDEF as ::core::ffi::c_int
                }) as yysymbol_kind_t;
                current_block = 1924505913685386279;
            }
            match current_block {
                1856496261076573937 => {}
                _ => {
                    yyn += yytoken as ::core::ffi::c_int;
                    if yyn < 0 as ::core::ffi::c_int
                        || YYLAST < yyn
                        || yycheck[yyn as usize] as ::core::ffi::c_int
                            != yytoken as ::core::ffi::c_int
                    {
                        current_block = 18166389760993348450;
                    } else {
                        yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                        if yyn <= 0 as ::core::ffi::c_int {
                            yyn = -yyn;
                            current_block = 16083501052737990637;
                        } else {
                            if php_zend_type_core::value_is_nonzero(yyerrstatus) {
                                yyerrstatus -= 1;
                            }
                            yystate = yyn as yy_state_fast_t;
                            yyvsp = yyvsp.offset(1);
                            *yyvsp = yylval;
                            yychar = PHP_JSON_YYEMPTY as ::core::ffi::c_int;
                            current_block = 11612968397452656917;
                        }
                    }
                }
            }
        }
        match current_block {
            18166389760993348450 => {
                yyn = yydefact[yystate as usize] as ::core::ffi::c_int;
                if yyn == 0 as ::core::ffi::c_int {
                    yytoken = (if yychar == PHP_JSON_YYEMPTY as ::core::ffi::c_int {
                        YYSYMBOL_YYEMPTY as ::core::ffi::c_int
                    } else if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
                        yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
                    } else {
                        YYSYMBOL_YYUNDEF as ::core::ffi::c_int
                    }) as yysymbol_kind_t;
                    if php_zend_type_core::value_is_zero(yyerrstatus) {
                        php_json_yynerrs += 1;
                        php_json_yyerror(
                            parser,
                            b"syntax error\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if yyerrstatus == 3 as ::core::ffi::c_int {
                        if yychar <= PHP_JSON_YYEOF as ::core::ffi::c_int {
                            if yychar == PHP_JSON_YYEOF as ::core::ffi::c_int {
                                current_block = 13200210066623960424;
                                break;
                            }
                        } else {
                            yydestruct(
                                b"Error: discarding\0" as *const u8 as *const ::core::ffi::c_char,
                                yytoken,
                                &raw mut yylval,
                                parser,
                            );
                            yychar = PHP_JSON_YYEMPTY as ::core::ffi::c_int;
                        }
                        current_block = 1856496261076573937;
                    } else {
                        current_block = 1856496261076573937;
                    }
                } else {
                    current_block = 16083501052737990637;
                }
            }
            _ => {}
        }
        match current_block {
            16083501052737990637 => {
                yylen = yyr2[yyn as usize] as ::core::ffi::c_int;
                yyval = *yyvsp.offset((1 as ::core::ffi::c_int - yylen) as isize);
                match yyn {
                    2 => {
                        let mut _z1: *mut zval = &raw mut yyval.value;
                        let mut _z2: *const zval =
                            &raw mut (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize)).value;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        let mut _z1_0: *mut zval = (*parser).return_value;
                        let mut _z2_0: *const zval =
                            &raw mut (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize)).value;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        current_block = 15121401062047465135;
                        break;
                    }
                    3 => {
                        if php_zend_type_core::value_is_nonzero((*parser).max_depth) && (*parser).depth >= (*parser).max_depth {
                            (*parser).scanner.errcode = PHP_JSON_ERROR_DEPTH;
                            current_block = 16098508315428432339;
                        } else {
                            (*parser).depth += 1;
                            if (*parser).methods.object_start.is_some()
                                && FAILURE as ::core::ffi::c_int
                                    == (*parser)
                                        .methods
                                        .object_start
                                        .expect("non-null function pointer")(
                                        parser
                                    )
                            {
                                current_block = 16098508315428432339;
                            } else {
                                current_block = 14874642226861704653;
                            }
                        }
                    }
                    4 => {
                        let mut _z1_1: *mut zval = &raw mut yyval.value;
                        let mut _z2_1: *const zval =
                            &raw mut (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize)).value;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        (*parser).depth -= 1;
                        if (*parser).methods.object_end.is_some()
                            && FAILURE as ::core::ffi::c_int
                                == (*parser)
                                    .methods
                                    .object_end
                                    .expect("non-null function pointer")(
                                    parser,
                                    &raw mut yyval.value,
                                )
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    6 => {
                        (*parser).scanner.errcode = PHP_JSON_ERROR_STATE_MISMATCH;
                        current_block = 16098508315428432339;
                    }
                    7 => {
                        if php_zend_type_core::flags_any_set((*parser).scanner.options, PHP_JSON_OBJECT_AS_ARRAY)
                            && (*parser).methods.object_create
                                == Some(
                                    php_json_parser_object_create
                                        as unsafe extern "C" fn(
                                            *mut php_json_parser,
                                            *mut zval,
                                        )
                                            -> ::core::ffi::c_int,
                                )
                        {
                            let mut __z: *mut zval = &raw mut yyval.value;
                            (*__z).value.arr =
                                &raw const zend_empty_array as *mut zend_array as *mut zend_array;
                            (*__z).u1.type_info = IS_ARRAY as uint32_t;
                            current_block = 14874642226861704653;
                        } else if ((*parser)
                            .methods
                            .object_create
                            .expect("non-null function pointer")(
                            parser, &raw mut yyval.value
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    9 => {
                        if ((*parser)
                            .methods
                            .object_create
                            .expect("non-null function pointer")(
                            parser, &raw mut yyval.value
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else if (*parser)
                            .methods
                            .object_update
                            .expect("non-null function pointer")(
                            parser,
                            &raw mut yyval.value,
                            (*yyvsp.offset(-(2 as ::core::ffi::c_int) as isize))
                                .value
                                .value
                                .str_0 as *mut zend_string,
                            &raw mut (*yyvsp.offset(0 as ::core::ffi::c_int as isize)).value,
                        ) == FAILURE as ::core::ffi::c_int
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    10 => {
                        if (*parser)
                            .methods
                            .object_update
                            .expect("non-null function pointer")(
                            parser,
                            &raw mut (*yyvsp.offset(-(4 as ::core::ffi::c_int) as isize)).value,
                            (*yyvsp.offset(-(2 as ::core::ffi::c_int) as isize))
                                .value
                                .value
                                .str_0 as *mut zend_string,
                            &raw mut (*yyvsp.offset(0 as ::core::ffi::c_int as isize)).value,
                        ) == FAILURE as ::core::ffi::c_int
                        {
                            current_block = 16098508315428432339;
                        } else {
                            let mut _z1_2: *mut zval = &raw mut yyval.value;
                            let mut _z2_2: *const zval =
                                &raw mut (*yyvsp.offset(-(4 as ::core::ffi::c_int) as isize)).value;
                            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                            (*_z1_2).value.counted = _gc_2;
                            (*_z1_2).u1.type_info = _t_2;
                            current_block = 14874642226861704653;
                        }
                    }
                    11 => {
                        if php_zend_type_core::value_is_nonzero((*parser).max_depth) && (*parser).depth >= (*parser).max_depth {
                            (*parser).scanner.errcode = PHP_JSON_ERROR_DEPTH;
                            current_block = 16098508315428432339;
                        } else {
                            (*parser).depth += 1;
                            if (*parser).methods.array_start.is_some()
                                && FAILURE as ::core::ffi::c_int
                                    == (*parser)
                                        .methods
                                        .array_start
                                        .expect("non-null function pointer")(
                                        parser
                                    )
                            {
                                current_block = 16098508315428432339;
                            } else {
                                current_block = 14874642226861704653;
                            }
                        }
                    }
                    12 => {
                        let mut _z1_3: *mut zval = &raw mut yyval.value;
                        let mut _z2_3: *const zval =
                            &raw mut (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize)).value;
                        let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                        let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                        (*_z1_3).value.counted = _gc_3;
                        (*_z1_3).u1.type_info = _t_3;
                        (*parser).depth -= 1;
                        if (*parser).methods.array_end.is_some()
                            && FAILURE as ::core::ffi::c_int
                                == (*parser)
                                    .methods
                                    .array_end
                                    .expect("non-null function pointer")(
                                    parser,
                                    &raw mut yyval.value,
                                )
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    14 => {
                        (*parser).scanner.errcode = PHP_JSON_ERROR_STATE_MISMATCH;
                        current_block = 16098508315428432339;
                    }
                    15 => {
                        if (*parser).methods.array_create
                            == Some(
                                php_json_parser_array_create
                                    as unsafe extern "C" fn(
                                        *mut php_json_parser,
                                        *mut zval,
                                    )
                                        -> ::core::ffi::c_int,
                            )
                        {
                            let mut __z_0: *mut zval = &raw mut yyval.value;
                            (*__z_0).value.arr =
                                &raw const zend_empty_array as *mut zend_array as *mut zend_array;
                            (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
                            current_block = 14874642226861704653;
                        } else if ((*parser)
                            .methods
                            .array_create
                            .expect("non-null function pointer")(
                            parser, &raw mut yyval.value
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    17 => {
                        if ((*parser)
                            .methods
                            .array_create
                            .expect("non-null function pointer")(
                            parser, &raw mut yyval.value
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else if ((*parser)
                            .methods
                            .array_append
                            .expect("non-null function pointer")(
                            parser,
                            &raw mut yyval.value,
                            &raw mut (*yyvsp.offset(0 as ::core::ffi::c_int as isize)).value,
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else {
                            current_block = 14874642226861704653;
                        }
                    }
                    18 => {
                        if ((*parser)
                            .methods
                            .array_append
                            .expect("non-null function pointer")(
                            parser,
                            &raw mut (*yyvsp.offset(-(2 as ::core::ffi::c_int) as isize)).value,
                            &raw mut (*yyvsp.offset(0 as ::core::ffi::c_int as isize)).value,
                        ) == FAILURE as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 16098508315428432339;
                        } else {
                            let mut _z1_4: *mut zval = &raw mut yyval.value;
                            let mut _z2_4: *const zval =
                                &raw mut (*yyvsp.offset(-(2 as ::core::ffi::c_int) as isize)).value;
                            let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                            let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                            (*_z1_4).value.counted = _gc_4;
                            (*_z1_4).u1.type_info = _t_4;
                            current_block = 14874642226861704653;
                        }
                    }
                    _ => {
                        current_block = 14874642226861704653;
                    }
                }
                match current_block {
                    16098508315428432339 => {
                        php_json_yynerrs += 1;
                        yyvsp = yyvsp.offset(-(yylen as isize));
                        yyssp = yyssp.offset(-(yylen as isize));
                        yylen = 0 as ::core::ffi::c_int;
                        yystate = *yyssp as yy_state_fast_t;
                        current_block = 1856496261076573937;
                    }
                    _ => {
                        yyvsp = yyvsp.offset(-(yylen as isize));
                        yyssp = yyssp.offset(-(yylen as isize));
                        yylen = 0 as ::core::ffi::c_int;
                        yyvsp = yyvsp.offset(1);
                        *yyvsp = yyval;
                        let yylhs: ::core::ffi::c_int =
                            yyr1[yyn as usize] as ::core::ffi::c_int - YYNTOKENS;
                        let yyi: ::core::ffi::c_int = yypgoto[yylhs as usize] as ::core::ffi::c_int
                            + *yyssp as ::core::ffi::c_int;
                        yystate = (if 0 as ::core::ffi::c_int <= yyi
                            && yyi <= YYLAST
                            && yycheck[yyi as usize] as ::core::ffi::c_int
                                == *yyssp as ::core::ffi::c_int
                        {
                            yytable[yyi as usize] as ::core::ffi::c_int
                        } else {
                            yydefgoto[yylhs as usize] as ::core::ffi::c_int
                        }) as yy_state_fast_t;
                        current_block = 11612968397452656917;
                    }
                }
            }
            _ => {}
        }
        match current_block {
            1856496261076573937 => {
                yyerrstatus = 3 as ::core::ffi::c_int;
                loop {
                    yyn = yypact[yystate as usize] as ::core::ffi::c_int;
                    if !(yyn == YYPACT_NINF) {
                        yyn += YYSYMBOL_YYerror as ::core::ffi::c_int;
                        if 0 as ::core::ffi::c_int <= yyn
                            && yyn <= YYLAST
                            && yycheck[yyn as usize] as ::core::ffi::c_int
                                == YYSYMBOL_YYerror as ::core::ffi::c_int
                        {
                            yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                            if (0 as ::core::ffi::c_int) < yyn {
                                break;
                            }
                        }
                    }
                    if yyssp == yyss {
                        current_block = 13200210066623960424;
                        break 's_54;
                    }
                    yydestruct(
                        b"Error: popping\0" as *const u8 as *const ::core::ffi::c_char,
                        yystos[yystate as usize] as yysymbol_kind_t,
                        yyvsp,
                        parser,
                    );
                    yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
                    yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
                    yystate = *yyssp as yy_state_fast_t;
                }
                yyvsp = yyvsp.offset(1);
                *yyvsp = yylval;
                yystate = yyn as yy_state_fast_t;
            }
            _ => {}
        }
        yyssp = yyssp.offset(1);
    }
    match current_block {
        15121401062047465135 => {
            yyresult = 0 as ::core::ffi::c_int;
        }
        13200210066623960424 => {
            yyresult = 1 as ::core::ffi::c_int;
        }
        _ => {
            php_json_yyerror(
                parser,
                b"memory exhausted\0" as *const u8 as *const ::core::ffi::c_char,
            );
            yyresult = 2 as ::core::ffi::c_int;
        }
    }
    if yychar != PHP_JSON_YYEMPTY as ::core::ffi::c_int {
        yytoken = (if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
            yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
        } else {
            YYSYMBOL_YYUNDEF as ::core::ffi::c_int
        }) as yysymbol_kind_t;
        yydestruct(
            b"Cleanup: discarding lookahead\0" as *const u8 as *const ::core::ffi::c_char,
            yytoken,
            &raw mut yylval,
            parser,
        );
    }
    yyvsp = yyvsp.offset(-(yylen as isize));
    yyssp = yyssp.offset(-(yylen as isize));
    while yyssp != yyss {
        yydestruct(
            b"Cleanup: popping\0" as *const u8 as *const ::core::ffi::c_char,
            yystos[*yyssp as ::core::ffi::c_int as usize] as yysymbol_kind_t,
            yyvsp,
            parser,
        );
        yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
        yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
    }
    if yyss != &raw mut yyssa as *mut yy_state_t {
        free(yyss as *mut ::core::ffi::c_void);
    }
    return yyresult;
}
unsafe extern "C" fn php_json_parser_array_create(
    mut parser: *mut php_json_parser,
    mut array: *mut zval,
) -> ::core::ffi::c_int {
    if !_array_finit(array, 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_array_append(
    mut parser: *mut php_json_parser,
    mut array: *mut zval,
    mut zvalue: *mut zval,
) -> ::core::ffi::c_int {
    if (zend_hash_next_index_finsert((*array).value.arr as *mut HashTable, zvalue as *mut zval)
        == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_object_create(
    mut parser: *mut php_json_parser,
    mut object: *mut zval,
) -> ::core::ffi::c_int {
    let mut created: bool = false;
    if php_zend_type_core::flags_any_set((*parser).scanner.options, PHP_JSON_OBJECT_AS_ARRAY) {
        created = _array_finit(object, 0 as size_t);
    } else {
        created = object_finit(object);
    }
    if !created as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_object_update(
    mut parser: *mut php_json_parser,
    mut object: *mut zval,
    mut key: *mut zend_string,
    mut zvalue: *mut zval,
) -> ::core::ffi::c_int {
    if zval_get_type(object) as ::core::ffi::c_int == IS_ARRAY {
        if (zend_symtable_fupdate(
            (*object).value.arr as *mut HashTable,
            key as *mut zend_string,
            zvalue as *mut zval,
        ) == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return FAILURE as ::core::ffi::c_int;
        }
    } else {
        if php_zend_type_core::value_is_positive((*key).len)
            && *(&raw mut (*key).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\0' as i32
        {
            (*parser).scanner.errcode = PHP_JSON_ERROR_INVALID_PROPERTY_NAME;
            zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            zval_ptr_dtor_nogc(zvalue as *mut zval);
            zval_ptr_dtor_nogc(object as *mut zval);
            return FAILURE as ::core::ffi::c_int;
        }
        zend_std_write_property(
            (*object).value.obj as *mut zend_object,
            key,
            zvalue as *mut zval,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
        let mut _pz: *mut zval = zvalue;
        if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_delref_p(_pz as *mut zval);
        }
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_array_create_validate(
    mut parser: *mut php_json_parser,
    mut array: *mut zval,
) -> ::core::ffi::c_int {
    (*array).u1.type_info = IS_NULL as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_array_append_validate(
    mut parser: *mut php_json_parser,
    mut array: *mut zval,
    mut zvalue: *mut zval,
) -> ::core::ffi::c_int {
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_object_create_validate(
    mut parser: *mut php_json_parser,
    mut object: *mut zval,
) -> ::core::ffi::c_int {
    (*object).u1.type_info = IS_NULL as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_parser_object_update_validate(
    mut parser: *mut php_json_parser,
    mut object: *mut zval,
    mut key: *mut zend_string,
    mut zvalue: *mut zval,
) -> ::core::ffi::c_int {
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_json_yylex(
    mut value: *mut PHP_JSON_YYSTYPE,
    mut parser: *mut php_json_parser,
) -> ::core::ffi::c_int {
    let mut token: ::core::ffi::c_int = php_json_scan(&raw mut (*parser).scanner);
    let mut validate: bool = (*parser).methods.array_create
        == Some(
            php_json_parser_array_create_validate
                as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
        )
        && (*parser).methods.array_append
            == Some(
                php_json_parser_array_append_validate
                    as unsafe extern "C" fn(
                        *mut php_json_parser,
                        *mut zval,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            )
        && (*parser).methods.object_create
            == Some(
                php_json_parser_object_create_validate
                    as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
            )
        && (*parser).methods.object_update
            == Some(
                php_json_parser_object_update_validate
                    as unsafe extern "C" fn(
                        *mut php_json_parser,
                        *mut zval,
                        *mut zend_string,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            );
    if validate {
        zval_ptr_dtor_str(&raw mut (*parser).scanner.value);
        (*value).value.u1.type_info = IS_UNDEF as uint32_t;
    } else {
        (*value).value = (*parser).scanner.value;
    }
    return token;
}
unsafe extern "C" fn php_json_yyerror(
    mut parser: *mut php_json_parser,
    mut msg: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::value_is_zero((*parser).scanner.errcode as u64) {
        (*parser).scanner.errcode = PHP_JSON_ERROR_SYNTAX;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_json_parser_error_code(
    mut parser: *const php_json_parser,
) -> php_json_error_code {
    return (*parser).scanner.errcode;
}
static mut default_parser_methods: php_json_parser_methods = unsafe {
    _php_json_parser_methods {
        array_create: Some(
            php_json_parser_array_create
                as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
        ),
        array_append: Some(
            php_json_parser_array_append
                as unsafe extern "C" fn(
                    *mut php_json_parser,
                    *mut zval,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        array_start: None,
        array_end: None,
        object_create: Some(
            php_json_parser_object_create
                as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
        ),
        object_update: Some(
            php_json_parser_object_update
                as unsafe extern "C" fn(
                    *mut php_json_parser,
                    *mut zval,
                    *mut zend_string,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        object_start: None,
        object_end: None,
    }
};
static mut validate_parser_methods: php_json_parser_methods = unsafe {
    _php_json_parser_methods {
        array_create: Some(
            php_json_parser_array_create_validate
                as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
        ),
        array_append: Some(
            php_json_parser_array_append_validate
                as unsafe extern "C" fn(
                    *mut php_json_parser,
                    *mut zval,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        array_start: None,
        array_end: None,
        object_create: Some(
            php_json_parser_object_create_validate
                as unsafe extern "C" fn(*mut php_json_parser, *mut zval) -> ::core::ffi::c_int,
        ),
        object_update: Some(
            php_json_parser_object_update_validate
                as unsafe extern "C" fn(
                    *mut php_json_parser,
                    *mut zval,
                    *mut zend_string,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        object_start: None,
        object_end: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn php_json_parser_init_ex(
    mut parser: *mut php_json_parser,
    mut return_value: *mut zval,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut options: ::core::ffi::c_int,
    mut max_depth: ::core::ffi::c_int,
    mut parser_methods: *const php_json_parser_methods,
) {
    memset(
        parser as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_json_parser>() as size_t,
    );
    php_json_scanner_init(&raw mut (*parser).scanner, str, str_len, options);
    (*parser).depth = 1 as ::core::ffi::c_int;
    (*parser).max_depth = max_depth;
    (*parser).return_value = return_value;
    memcpy(
        &raw mut (*parser).methods as *mut ::core::ffi::c_void,
        parser_methods as *const ::core::ffi::c_void,
        ::core::mem::size_of::<php_json_parser_methods>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_json_parser_init(
    mut parser: *mut php_json_parser,
    mut return_value: *mut zval,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut options: ::core::ffi::c_int,
    mut max_depth: ::core::ffi::c_int,
) {
    php_json_parser_init_ex(
        parser,
        return_value,
        str,
        str_len,
        options,
        max_depth,
        &raw const default_parser_methods,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_json_parse(mut parser: *mut php_json_parser) -> ::core::ffi::c_int {
    return php_json_yyparse(parser);
}
#[no_mangle]
pub unsafe extern "C" fn php_json_get_validate_methods() -> *const php_json_parser_methods {
    return &raw const validate_parser_methods;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
