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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_hash_serialize(
        context: *const php_hashcontext_object,
        magic: *mut zend_long,
        zv: *mut zval,
    ) -> hash_spec_result;
    fn php_hash_unserialize(
        context: *mut php_hashcontext_object,
        magic: zend_long,
        zv: *const zval,
    ) -> hash_spec_result;
    fn PMurHash128x64_Process(
        ph: *mut uint64_t,
        pcarry: *mut uint64_t,
        key: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    );
    fn PMurHash128x64_Result(
        ph: *const uint64_t,
        pcarry: *const uint64_t,
        total_length: uint32_t,
        out: *mut uint64_t,
    );
    fn PMurHash128x86_Process(
        ph: *mut uint32_t,
        pcarry: *mut uint32_t,
        key: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    );
    fn PMurHash128x86_Result(
        ph: *const uint32_t,
        pcarry: *const uint32_t,
        total_length: uint32_t,
        out: *mut uint32_t,
    );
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
pub type hash_spec_result = ::core::ffi::c_int;
pub const CONTEXT_VALIDATION_FAILURE: hash_spec_result = -2000;
pub const BYTE_OFFSET_POS_ERROR: hash_spec_result = -1000;
pub const WRONG_CONTEXT_SIZE: hash_spec_result = -999;
pub const HASH_SPEC_FAILURE: hash_spec_result = -1;
pub const HASH_SPEC_SUCCESS: hash_spec_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hashcontext_object {
    pub ops: *const php_hash_ops,
    pub context: *mut ::core::ffi::c_void,
    pub options: zend_long,
    pub key: *mut ::core::ffi::c_uchar,
    pub std: zend_object,
}
pub type php_hash_ops = _php_hash_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hash_ops {
    pub algo: *const ::core::ffi::c_char,
    pub hash_init: php_hash_init_func_t,
    pub hash_update: php_hash_update_func_t,
    pub hash_final: php_hash_final_func_t,
    pub hash_copy: php_hash_copy_func_t,
    pub hash_serialize: php_hash_serialize_func_t,
    pub hash_unserialize: php_hash_unserialize_func_t,
    pub serialize_spec: *const ::core::ffi::c_char,
    pub digest_size: size_t,
    pub block_size: size_t,
    pub context_size: size_t,
    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}

impl _php_hash_ops {
    /// Bitfield accessors (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int is_crypto:1`, bit 0 of this byte.
    /// The reader is unused in most algo TUs, but the setter IS used:
    /// c2rust builds the ops tables in `run_static_initializers`
    /// (.init_array) and calls `init.set_is_crypto(...)` there.
    pub fn is_crypto(&self) -> ::core::ffi::c_uint {
        (self.is_crypto[0] & 1) as ::core::ffi::c_uint
    }
    pub fn set_is_crypto(&mut self, v: ::core::ffi::c_uint) {
        self.is_crypto[0] = (self.is_crypto[0] & !1) | (v as u8 & 1);
    }
}
pub type php_hash_unserialize_func_t = Option<
    unsafe extern "C" fn(*mut php_hashcontext_object, zend_long, *const zval) -> hash_spec_result,
>;
pub type php_hashcontext_object = _php_hashcontext_object;
pub type php_hash_serialize_func_t = Option<
    unsafe extern "C" fn(
        *const php_hashcontext_object,
        *mut zend_long,
        *mut zval,
    ) -> hash_spec_result,
>;
pub type php_hash_copy_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_result,
>;
pub type php_hash_final_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut ::core::ffi::c_void) -> ()>;
pub type php_hash_update_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_uchar, size_t) -> (),
>;
pub type php_hash_init_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3A_CTX {
    pub h: uint32_t,
    pub carry: uint32_t,
    pub len: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3C_CTX {
    pub h: [uint32_t; 4],
    pub carry: [uint32_t; 4],
    pub len: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3F_CTX {
    pub h: [uint64_t; 2],
    pub carry: [uint64_t; 2],
    pub len: uint32_t,
}
pub const IS_LONG: ::core::ffi::c_int = 4;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[no_mangle]
pub static mut php_hash_murmur3a_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AInit(
    mut ctx: *mut PHP_MURMUR3A_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                (*ctx).h = (*seed).value.lval as uint32_t;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                (*ctx).h = 0 as uint32_t;
            }
        } else {
            (*ctx).h = 0 as uint32_t;
        }
    } else {
        (*ctx).h = 0 as uint32_t;
    }
    (*ctx).carry = 0 as uint32_t;
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AUpdate(
    mut ctx: *mut PHP_MURMUR3A_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    let input = if php_zend_type_core::value_is_zero(len) {
        &[]
    } else {
        // Zend provides a readable hash update buffer for the duration of this callback.
        ::core::slice::from_raw_parts(in_0, len)
    };
    ((*ctx).h, (*ctx).carry) =
        php_hash_algorithms::murmur3a::update((*ctx).h, (*ctx).carry, input);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3A_CTX,
) {
    (*ctx).h = php_hash_algorithms::murmur3a::finish((*ctx).h, (*ctx).carry, (*ctx).len);
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        ((*ctx).h & 0xff as uint32_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3ACopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3A_CTX,
    mut copy_context: *mut PHP_MURMUR3A_CTX,
) -> zend_result {
    (*copy_context).h = (*orig_context).h;
    (*copy_context).carry = (*orig_context).carry;
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_murmur3c_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CInit(
    mut ctx: *mut PHP_MURMUR3C_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                let mut _seed: uint32_t = (*seed).value.lval as uint32_t;
                (*ctx).h[0 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[1 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[2 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[3 as ::core::ffi::c_int as usize] = _seed;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                memset(
                    &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
                );
            }
        } else {
            memset(
                &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
            );
        }
    } else {
        memset(
            &raw mut (*ctx).h as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
        );
    }
    memset(
        &raw mut (*ctx).carry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CUpdate(
    mut ctx: *mut PHP_MURMUR3C_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    PMurHash128x86_Process(
        &raw mut (*ctx).h as *mut uint32_t,
        &raw mut (*ctx).carry as *mut uint32_t,
        in_0 as *const ::core::ffi::c_void,
        len as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3C_CTX,
) {
    let mut h: [uint32_t; 4] = [
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
    ];
    PMurHash128x86_Result(
        &raw mut (*ctx).h as *mut uint32_t as *const uint32_t,
        &raw mut (*ctx).carry as *mut uint32_t as *const uint32_t,
        (*ctx).len,
        &raw mut h as *mut uint32_t,
    );
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(4 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(5 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(6 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(7 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(8 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(9 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(10 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(11 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(12 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(13 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(14 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(15 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CCopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3C_CTX,
    mut copy_context: *mut PHP_MURMUR3C_CTX,
) -> zend_result {
    memcpy(
        &raw mut (*copy_context).h as *mut ::core::ffi::c_void,
        &raw const (*orig_context).h as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    memcpy(
        &raw mut (*copy_context).carry as *mut ::core::ffi::c_void,
        &raw const (*orig_context).carry as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_murmur3f_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FInit(
    mut ctx: *mut PHP_MURMUR3F_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                let mut _seed: uint64_t = (*seed).value.lval as uint64_t;
                (*ctx).h[0 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[1 as ::core::ffi::c_int as usize] = _seed;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                memset(
                    &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
                );
            }
        } else {
            memset(
                &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
            );
        }
    } else {
        memset(
            &raw mut (*ctx).h as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
        );
    }
    memset(
        &raw mut (*ctx).carry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FUpdate(
    mut ctx: *mut PHP_MURMUR3F_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    PMurHash128x64_Process(
        &raw mut (*ctx).h as *mut uint64_t,
        &raw mut (*ctx).carry as *mut uint64_t,
        in_0 as *const ::core::ffi::c_void,
        len as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3F_CTX,
) {
    let mut h: [uint64_t; 2] = [
        0 as ::core::ffi::c_int as uint64_t,
        0 as ::core::ffi::c_int as uint64_t,
    ];
    PMurHash128x64_Result(
        &raw mut (*ctx).h as *mut uint64_t as *const uint64_t,
        &raw mut (*ctx).carry as *mut uint64_t as *const uint64_t,
        (*ctx).len,
        &raw mut h as *mut uint64_t,
    );
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 56 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(4 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(5 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(6 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(7 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] & 0xff as uint64_t) as ::core::ffi::c_uchar;
    *digest.offset(8 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 56 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(9 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(10 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(11 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(12 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(13 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(14 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(15 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] & 0xff as uint64_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FCopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3F_CTX,
    mut copy_context: *mut PHP_MURMUR3F_CTX,
) -> zend_result {
    memcpy(
        &raw mut (*copy_context).h as *mut ::core::ffi::c_void,
        &raw const (*orig_context).h as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    memcpy(
        &raw mut (*copy_context).carry as *mut ::core::ffi::c_void,
        &raw const (*orig_context).carry as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
pub const PHP_MURMUR3A_SPEC: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"lll\0") };
pub const PHP_MURMUR3C_SPEC: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"lllllllll\0") };
pub const PHP_MURMUR3F_SPEC: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"qqqql\0") };
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    php_hash_murmur3a_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3a\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3A_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3AInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3A_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3A_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3AUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3A_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3A_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3AFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3A_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3A_CTX,
                        *mut PHP_MURMUR3A_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3ACopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3A_CTX,
                        *mut PHP_MURMUR3A_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3A_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3A_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_murmur3c_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3c\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3C_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3CInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3C_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3C_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3CUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3C_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3C_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3CFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3C_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3C_CTX,
                        *mut PHP_MURMUR3C_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3CCopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3C_CTX,
                        *mut PHP_MURMUR3C_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3C_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3C_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_murmur3f_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3f\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3F_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3FInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3F_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3F_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3FUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3F_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3F_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3FFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3F_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3F_CTX,
                        *mut PHP_MURMUR3F_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3FCopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3F_CTX,
                        *mut PHP_MURMUR3F_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3F_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 8 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3F_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
