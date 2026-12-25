extern "C" {



    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_hash_rehash(ht: *mut HashTable);
    fn zend_extensions_op_array_persist_calc(op_array: *mut zend_op_array) -> size_t;
    static mut accel_shared_globals: *mut zend_accel_shared_globals;
    static mut accel_globals: zend_accel_globals;
    fn accel_new_interned_string(str: *mut zend_string) -> *mut zend_string;
    fn zend_shared_memdup_size(p: *mut ::core::ffi::c_void, size: size_t) -> ::core::ffi::c_int;
    fn zend_accel_in_shm(ptr: *mut ::core::ffi::c_void) -> bool;
    fn zend_shared_alloc_register_xlat_entry(
        key: *const ::core::ffi::c_void,
        value: *const ::core::ffi::c_void,
    );
    fn zend_shared_alloc_get_xlat_entry(
        key: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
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
pub type align_test = _align_test;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _align_test {
    pub ptr: *mut ::core::ffi::c_void,
    pub dbl: ::core::ffi::c_double,
    pub lng: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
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
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_ARENA_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_PTR_OPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_ast_get_op_array(mut ast: *mut zend_ast) -> *mut zend_ast_op_array {
    return ast as *mut zend_ast_op_array;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_num_children(mut ast: *const zend_ast) -> uint32_t {
    return ((*ast).kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
}
pub const ZEND_DECLARE_ATTRIBUTED_CONST: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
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
pub const CONST_OWNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
unsafe extern "C" fn zend_hash_persist_calc(mut ht: *mut HashTable) {
    if (*ht).u.flags & HASH_FLAG_UNINITIALIZED as uint32_t != 0 || php_zend_type_core::value_is_zero((*ht).nNumUsed) {
        return;
    }
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                (((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*ht).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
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
                    .wrapping_sub(1 as size_t)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    } else if (*ht).nNumUsed > HT_MIN_SIZE as uint32_t
        && (*ht).nNumUsed < (-((*ht).nTableMask as int32_t) as uint32_t).wrapping_div(4 as uint32_t)
    {
        let mut hash_size: uint32_t = 0;
        hash_size = -((*ht).nTableMask as int32_t) as uint32_t;
        while hash_size >> 2 as ::core::ffi::c_int > (*ht).nNumUsed {
            hash_size >>= 1 as ::core::ffi::c_int;
        }
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    } else {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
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
                    .wrapping_sub(1 as size_t)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    };
}
unsafe extern "C" fn zend_persist_ast_calc(mut ast: *mut zend_ast) {
    let mut i: uint32_t = 0;
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int
    {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_ast_zval>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        zend_persist_zval_calc(&raw mut (*(ast as *mut zend_ast_zval)).val);
    } else if zend_ast_is_list(ast) {
        let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_ast_list>() as usize)
                    .wrapping_sub(::core::mem::size_of::<*mut zend_ast>() as usize)
                    .wrapping_add(
                        (::core::mem::size_of::<*mut zend_ast>() as usize)
                            .wrapping_mul((*list).children as usize),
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                zend_persist_ast_calc(
                    *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_ast_op_array>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        let mut z: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        z.value.ptr = (*zend_ast_get_op_array(ast)).op_array as *mut ::core::ffi::c_void;
        z.u1.type_info = IS_PTR as uint32_t;
        zend_persist_op_array_calc(&raw mut z);
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_ast_fcc>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                (zend_ast_size(children).wrapping_add(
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
                .wrapping_sub(1 as size_t)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        i = 0 as uint32_t;
        while i < children {
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                zend_persist_ast_calc(
                    *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
    };
}
unsafe extern "C" fn zend_persist_zval_calc(mut z: *mut zval) {
    let mut size: uint32_t = 0;
    match zval_get_type(z) as ::core::ffi::c_int {
        IS_STRING => {
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*z).value.str_0 as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*z).value.str_0).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !((*z).value.str_0 as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*z).value.str_0 as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp: *mut zend_string =
                    accel_new_interned_string((*z).value.str_0 as *mut zend_string);
                if tmp != (*z).value.str_0 {
                    (*z).value.str_0 = tmp as *mut zend_string;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*z).value.str_0 as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*z).value.str_0).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            if php_zend_type_core::flags_any_set(zval_gc_flags((*(*z).value.str_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                (*z).u1.v.type_flags = 0 as uint8_t;
            }
        }
        IS_ARRAY => {
            if !(*accel_globals.current_persistent_script).corrupted
                && zend_accel_in_shm((*z).value.arr as *mut ::core::ffi::c_void)
                    as ::core::ffi::c_int
                    != 0
            {
                return;
            }
            size = zend_shared_memdup_size(
                (*z).value.arr as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<zend_array>() as size_t,
            ) as uint32_t;
            if php_zend_type_core::value_is_nonzero(size) {
                let mut ht: *mut HashTable = (*z).value.arr as *mut HashTable;
                (*accel_globals.current_persistent_script).size =
                    ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((size as usize).wrapping_add(
                                (if ::core::mem::align_of::<align_test>() < 8 as usize {
                                    8 as usize
                                } else {
                                    ::core::mem::align_of::<align_test>()
                                })
                                .wrapping_sub(1 as usize),
                            ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                                8 as usize
                            } else {
                                ::core::mem::align_of::<align_test>()
                            })
                            .wrapping_sub(1 as usize))
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
                zend_hash_persist_calc(ht);
                if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht: *const HashTable = (*z).value.arr;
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
                            zend_persist_zval_calc(zv);
                        }
                        _z = _z.offset(1);
                        _idx = _idx.wrapping_add(1);
                    }
                } else {
                    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
                    let mut __ht_0: *const HashTable = (*z).value.arr;
                    let mut _p: *mut Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_0: *const Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_0).nNumUsed as isize);
                    while _p != _end_0 as *mut Bucket {
                        let mut _z_0: *mut zval = &raw mut (*_p).val;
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
                            p = _p;
                            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                                if (*accel_globals.current_persistent_script).corrupted {
                                    (*accel_globals.current_persistent_script).size =
                                        (*accel_globals.current_persistent_script)
                                            .size
                                            .wrapping_add(zend_shared_memdup_size(
                                                (*p).key as *mut ::core::ffi::c_void,
                                                (24 as size_t)
                                                    .wrapping_add((*(*p).key).len)
                                                    .wrapping_add(1 as size_t),
                                            )
                                                as size_t);
                                } else if !((*p).key as *mut ::core::ffi::c_char
                                    >= (*accel_shared_globals).interned_strings.start
                                        as *mut ::core::ffi::c_char
                                    && ((*p).key as *mut ::core::ffi::c_char)
                                        < (*accel_shared_globals).interned_strings.top
                                            as *mut ::core::ffi::c_char)
                                {
                                    let mut tmp_0: *mut zend_string =
                                        accel_new_interned_string((*p).key as *mut zend_string);
                                    if tmp_0 != (*p).key {
                                        (*p).key = tmp_0 as *mut zend_string;
                                    } else {
                                        (*accel_globals.current_persistent_script).size =
                                            (*accel_globals.current_persistent_script)
                                                .size
                                                .wrapping_add(zend_shared_memdup_size(
                                                    (*p).key as *mut ::core::ffi::c_void,
                                                    (24 as size_t)
                                                        .wrapping_add((*(*p).key).len)
                                                        .wrapping_add(1 as size_t),
                                                )
                                                    as size_t);
                                    }
                                }
                            }
                            zend_persist_zval_calc(&raw mut (*p).val);
                        }
                        _p = _p.offset(1);
                    }
                }
            }
        }
        IS_CONSTANT_AST => {
            if php_zend_type_core::value_is_nonzero((*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int)
                || !zend_accel_in_shm((*z).value.ast as *mut ::core::ffi::c_void)
            {
                size = zend_shared_memdup_size(
                    (*z).value.ast as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_ast_ref>() as size_t,
                ) as uint32_t;
                if php_zend_type_core::value_is_nonzero(size) {
                    (*accel_globals.current_persistent_script).size =
                        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                            .wrapping_add(
                                ((size as usize).wrapping_add(
                                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                                        8 as usize
                                    } else {
                                        ::core::mem::align_of::<align_test>()
                                    })
                                    .wrapping_sub(1 as usize),
                                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                                    8 as usize
                                } else {
                                    ::core::mem::align_of::<align_test>()
                                })
                                .wrapping_sub(1 as usize))
                                    as ::core::ffi::c_ulong,
                            ) as size_t as size_t;
                    zend_persist_ast_calc(
                        ((*z).value.ast as *mut ::core::ffi::c_char).offset(::core::mem::size_of::<
                            zend_ast_ref,
                        >(
                        )
                            as usize
                            as isize) as *mut zend_ast,
                    );
                }
            }
        }
        IS_PTR | _ => {}
    };
}
unsafe extern "C" fn zend_persist_attributes_calc(mut attributes: *mut HashTable) {
    if zend_shared_alloc_get_xlat_entry(attributes as *const ::core::ffi::c_void).is_null()
        && (php_zend_type_core::value_is_nonzero((*accel_globals.current_persistent_script).corrupted as ::core::ffi::c_int)
            || !zend_accel_in_shm(attributes as *mut ::core::ffi::c_void))
    {
        let mut attr: *mut zend_attribute = ::core::ptr::null_mut::<zend_attribute>();
        let mut i: uint32_t = 0;
        zend_shared_alloc_register_xlat_entry(
            attributes as *const ::core::ffi::c_void,
            attributes as *const ::core::ffi::c_void,
        );
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<HashTable>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        zend_hash_persist_calc(attributes);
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
                attr = (*_z).value.ptr as *mut zend_attribute;
                (*accel_globals.current_persistent_script).size =
                    ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((::core::mem::size_of::<zend_attribute>() as usize)
                                .wrapping_add(
                                    (::core::mem::size_of::<zend_attribute_arg>() as usize)
                                        .wrapping_mul((*attr).argc as usize),
                                )
                                .wrapping_sub(::core::mem::size_of::<zend_attribute_arg>() as usize)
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
                                .wrapping_sub(1 as usize))
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*attr).name as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*attr).name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*attr).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*attr).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp: *mut zend_string = accel_new_interned_string((*attr).name);
                    if tmp != (*attr).name {
                        (*attr).name = tmp;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*attr).name as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*attr).name).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*attr).lcname as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*attr).lcname).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*attr).lcname as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*attr).lcname as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_0: *mut zend_string = accel_new_interned_string((*attr).lcname);
                    if tmp_0 != (*attr).lcname {
                        (*attr).lcname = tmp_0;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*attr).lcname as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*attr).lcname).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                if php_zend_type_core::ptr_is_present((*attr).validation_error.is_null()) {
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*attr).validation_error as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*attr).validation_error).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((*attr).validation_error as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*attr).validation_error as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_1: *mut zend_string =
                            accel_new_interned_string((*attr).validation_error);
                        if tmp_1 != (*attr).validation_error {
                            (*attr).validation_error = tmp_1;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (*attr).validation_error as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add((*(*attr).validation_error).len)
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                }
                i = 0 as uint32_t;
                while i < (*attr).argc {
                    if !(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
                        .name
                        .is_null()
                    {
                        if (*accel_globals.current_persistent_script).corrupted {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                                        .offset(i as isize))
                                    .name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(*(&raw mut (*attr).args
                                                as *mut zend_attribute_arg)
                                                .offset(i as isize))
                                            .name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        } else if !((*(&raw mut (*attr).args as *mut zend_attribute_arg)
                            .offset(i as isize))
                        .name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*(&raw mut (*attr).args as *mut zend_attribute_arg)
                                .offset(i as isize))
                            .name as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut tmp_2: *mut zend_string = accel_new_interned_string(
                                (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name,
                            );
                            if tmp_2
                                != (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name
                            {
                                let ref mut fresh2 = (*(&raw mut (*attr).args
                                    as *mut zend_attribute_arg)
                                    .offset(i as isize))
                                .name;
                                *fresh2 = tmp_2;
                            } else {
                                (*accel_globals.current_persistent_script).size = (*accel_globals
                                    .current_persistent_script)
                                    .size
                                    .wrapping_add(zend_shared_memdup_size(
                                        (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                                            .offset(i as isize))
                                        .name
                                            as *mut ::core::ffi::c_void,
                                        (24 as size_t)
                                            .wrapping_add(
                                                (*(*(&raw mut (*attr).args
                                                    as *mut zend_attribute_arg)
                                                    .offset(i as isize))
                                                .name)
                                                    .len,
                                            )
                                            .wrapping_add(1 as size_t),
                                    ) as size_t);
                            }
                        }
                    }
                    zend_persist_zval_calc(
                        &raw mut (*(&raw mut (*attr).args as *mut zend_attribute_arg)
                            .offset(i as isize))
                        .value,
                    );
                    i = i.wrapping_add(1);
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_persist_type_calc(mut type_0: *mut zend_type) {
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_type_list>() as usize)
                    .wrapping_add(
                        ((*((*type_0).ptr as *mut zend_type_list))
                            .num_types
                            .wrapping_sub(1 as uint32_t) as usize)
                            .wrapping_mul(::core::mem::size_of::<zend_type>() as usize),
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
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
            zend_persist_type_calc(single_type);
        } else if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut type_name: *mut zend_string = (*single_type).ptr as *mut zend_string;
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        type_name as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*type_name).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !(type_name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && (type_name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp: *mut zend_string = accel_new_interned_string(type_name);
                if tmp != type_name {
                    type_name = tmp;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            type_name as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*type_name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            (*single_type).ptr = type_name as *mut ::core::ffi::c_void;
        }
        _cur = _cur.offset(1);
        if !(_cur < _end as *mut zend_type) {
            break;
        }
    }
}
unsafe extern "C" fn zend_persist_op_array_calc_ex(mut op_array: *mut zend_op_array) {
    if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        let mut old_name: *mut zend_string = (*op_array).function_name;
        if (*accel_globals.current_persistent_script).corrupted {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*op_array).function_name as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*op_array).function_name).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        } else if !((*op_array).function_name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).function_name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut tmp: *mut zend_string = accel_new_interned_string((*op_array).function_name);
            if tmp != (*op_array).function_name {
                (*op_array).function_name = tmp;
            } else {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*op_array).function_name as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*op_array).function_name).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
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
        if !zend_shared_alloc_get_xlat_entry((*op_array).opcodes as *const ::core::ffi::c_void)
            .is_null()
        {
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((zend_extensions_op_array_persist_calc(op_array).wrapping_add(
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
                        .wrapping_sub(1 as size_t))
                        .wrapping_add(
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
                        .wrapping_sub(1 as size_t)) as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
            return;
        }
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
        if zend_shared_alloc_get_xlat_entry(
            (*op_array).static_variables as *const ::core::ffi::c_void,
        )
        .is_null()
        {
            let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
            zend_shared_alloc_register_xlat_entry(
                (*op_array).static_variables as *const ::core::ffi::c_void,
                (*op_array).static_variables as *const ::core::ffi::c_void,
            );
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<HashTable>() as usize).wrapping_add(
                            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                                8 as usize
                            } else {
                                ::core::mem::align_of::<align_test>()
                            })
                            .wrapping_sub(1 as usize),
                        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                            8 as usize
                        } else {
                            ::core::mem::align_of::<align_test>()
                        })
                        .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
            zend_hash_persist_calc((*op_array).static_variables);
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
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*p).key as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*p).key).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((*p).key as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*p).key as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_0: *mut zend_string =
                            accel_new_interned_string((*p).key as *mut zend_string);
                        if tmp_0 != (*p).key {
                            (*p).key = tmp_0 as *mut zend_string;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (*p).key as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add((*(*p).key).len)
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                    zend_persist_zval_calc(&raw mut (*p).val);
                }
                _p = _p.offset(1);
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut p_0: *mut zval = (*op_array).literals;
        let mut end: *mut zval = p_0.offset((*op_array).last_literal as isize);
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*op_array).last_literal as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        while p_0 < end {
            zend_persist_zval_calc(p_0);
            p_0 = p_0.offset(1);
        }
    }
    zend_shared_alloc_register_xlat_entry(
        (*op_array).opcodes as *const ::core::ffi::c_void,
        (*op_array).opcodes as *const ::core::ffi::c_void,
    );
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((::core::mem::size_of::<zend_op>() as usize)
                .wrapping_mul((*op_array).last as usize)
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
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_PTR_OPS as uint32_t)
        && php_zend_type_core::ptr_is_absent((*op_array).function_name.is_null())
    {
        let mut op: *mut zend_op = (*op_array).opcodes;
        let mut end_0: *mut zend_op = op.offset((*op_array).last as isize);
        while op < end_0 {
            if (*op).opcode as ::core::ffi::c_int == ZEND_DECLARE_ATTRIBUTED_CONST {
                let mut attributes: *mut HashTable = (*((op.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char)
                    .offset(
                        (*op.offset(1 as ::core::ffi::c_int as isize)).op1.constant as int32_t
                            as isize,
                    ) as *mut zval))
                    .value
                    .ptr as *mut HashTable;
                zend_persist_attributes_calc(attributes);
            }
            op = op.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (*op_array).filename as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(*op_array).filename).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
    }
    if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
        let mut arg_info: *mut zend_arg_info = (*op_array).arg_info;
        let mut num_args: uint32_t = (*op_array).num_args;
        let mut i: uint32_t = 0;
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            arg_info = arg_info.offset(-1);
            num_args = num_args.wrapping_add(1);
        }
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_arg_info>() as usize)
                    .wrapping_mul(num_args as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        i = 0 as uint32_t;
        while i < num_args {
            if !(*arg_info.offset(i as isize)).name.is_null() {
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*arg_info.offset(i as isize)).name as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*arg_info.offset(i as isize)).name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*arg_info.offset(i as isize)).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*arg_info.offset(i as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_1: *mut zend_string =
                        accel_new_interned_string((*arg_info.offset(i as isize)).name);
                    if tmp_1 != (*arg_info.offset(i as isize)).name {
                        let ref mut fresh0 = (*arg_info.offset(i as isize)).name;
                        *fresh0 = tmp_1;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*arg_info.offset(i as isize)).name as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*arg_info.offset(i as isize)).name).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
            }
            zend_persist_type_calc(&raw mut (*arg_info.offset(i as isize)).type_0);
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_live_range>() as usize)
                    .wrapping_mul((*op_array).last_live_range as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.save_comments as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null())
    {
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (*op_array).doc_comment as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(*op_array).doc_comment).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
    }
    if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
        zend_persist_attributes_calc((*op_array).attributes);
    }
    if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_try_catch_element>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    }
    if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
        let mut i_0: ::core::ffi::c_int = 0;
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<*mut zend_string>() as usize)
                    .wrapping_mul((*op_array).last_var as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < (*op_array).last_var {
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        *(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((**(*op_array).vars.offset(i_0 as isize)).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !(*(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && (*(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp_2: *mut zend_string =
                    accel_new_interned_string(*(*op_array).vars.offset(i_0 as isize));
                if tmp_2 != *(*op_array).vars.offset(i_0 as isize) {
                    let ref mut fresh1 = *(*op_array).vars.offset(i_0 as isize);
                    *fresh1 = tmp_2;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            *(*op_array).vars.offset(i_0 as isize) as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((**(*op_array).vars.offset(i_0 as isize)).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            i_0 += 1;
        }
    }
    if php_zend_type_core::value_is_nonzero((*op_array).num_dynamic_func_defs) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        let mut i_1: uint32_t = 0 as uint32_t;
        while i_1 < (*op_array).num_dynamic_func_defs {
            let mut tmp_3: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            tmp_3.value.ptr =
                *(*op_array).dynamic_func_defs.offset(i_1 as isize) as *mut ::core::ffi::c_void;
            tmp_3.u1.type_info = IS_PTR as uint32_t;
            zend_persist_op_array_calc(&raw mut tmp_3);
            i_1 = i_1.wrapping_add(1);
        }
    }
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((zend_extensions_op_array_persist_calc(op_array).wrapping_add(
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
            .wrapping_sub(1 as size_t))
            .wrapping_add(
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
            .wrapping_sub(1 as size_t)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
}
unsafe extern "C" fn zend_persist_op_array_calc(mut zv: *mut zval) {
    let mut op_array: *mut zend_op_array = (*zv).value.ptr as *mut zend_op_array;
    if zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void).is_null() {
        zend_shared_alloc_register_xlat_entry(
            op_array as *const ::core::ffi::c_void,
            op_array as *const ::core::ffi::c_void,
        );
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_op_array>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        zend_persist_op_array_calc_ex(op_array);
    }
}
unsafe extern "C" fn zend_persist_class_method_calc(mut op_array: *mut zend_op_array) {
    let mut old_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    if (*op_array).type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_ARENA_ALLOCATED as uint32_t) {
            old_op_array = zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void)
                as *mut zend_op_array;
            if php_zend_type_core::ptr_is_absent(old_op_array.is_null()) {
                (*accel_globals.current_persistent_script).size = ((*accel_globals
                    .current_persistent_script)
                    .size
                    as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<zend_internal_function>() as usize).wrapping_add(
                            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                                8 as usize
                            } else {
                                ::core::mem::align_of::<align_test>()
                            })
                            .wrapping_sub(1 as usize),
                        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                            8 as usize
                        } else {
                            ::core::mem::align_of::<align_test>()
                        })
                        .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
                    ) as size_t
                    as size_t;
                zend_shared_alloc_register_xlat_entry(
                    op_array as *const ::core::ffi::c_void,
                    op_array as *const ::core::ffi::c_void,
                );
            }
        }
        return;
    }
    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_IMMUTABLE as uint32_t)
        && !(*accel_globals.current_persistent_script).corrupted
        && php_zend_type_core::value_is_nonzero(zend_accel_in_shm(op_array as *mut ::core::ffi::c_void) as ::core::ffi::c_int)
    {
        zend_shared_alloc_register_xlat_entry(
            op_array as *const ::core::ffi::c_void,
            op_array as *const ::core::ffi::c_void,
        );
        return;
    }
    old_op_array = zend_shared_alloc_get_xlat_entry(op_array as *const ::core::ffi::c_void)
        as *mut zend_op_array;
    if php_zend_type_core::ptr_is_absent(old_op_array.is_null()) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_op_array>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        zend_persist_op_array_calc_ex(op_array);
        zend_shared_alloc_register_xlat_entry(
            op_array as *const ::core::ffi::c_void,
            op_array as *const ::core::ffi::c_void,
        );
    } else {
        let mut old_function_name: *mut zend_string = zend_shared_alloc_get_xlat_entry(
            &raw mut (*old_op_array).function_name as *const ::core::ffi::c_void,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_present(old_function_name.is_null()) {
            zend_string_release_ex(
                old_function_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
    };
}
unsafe extern "C" fn zend_persist_property_info_calc(mut prop: *mut zend_property_info) {
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((::core::mem::size_of::<zend_property_info>() as usize).wrapping_add(
                (if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize),
            ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as usize
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if (*accel_globals.current_persistent_script).corrupted {
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (*prop).name as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(*prop).name).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
    } else if !((*prop).name as *mut ::core::ffi::c_char
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && ((*prop).name as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut tmp: *mut zend_string = accel_new_interned_string((*prop).name);
        if tmp != (*prop).name {
            (*prop).name = tmp;
        } else {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*prop).name as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*prop).name).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        }
    }
    zend_persist_type_calc(&raw mut (*prop).type_0);
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.save_comments as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null())
    {
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (*prop).doc_comment as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(*prop).doc_comment).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
    }
    if php_zend_type_core::ptr_is_present((*prop).attributes.is_null()) {
        zend_persist_attributes_calc((*prop).attributes);
    }
    if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<*mut zend_function>() as usize)
                    .wrapping_mul(2 as usize)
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
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        let mut i: uint32_t = 0 as uint32_t;
        while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
            if !(*(*prop).hooks.offset(i as isize)).is_null() {
                zend_persist_class_method_calc(
                    &raw mut (**(*prop).hooks.offset(i as isize)).op_array,
                );
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_persist_class_constant_calc(mut zv: *mut zval) {
    let mut c: *mut zend_class_constant = (*zv).value.ptr as *mut zend_class_constant;
    if zend_shared_alloc_get_xlat_entry(c as *const ::core::ffi::c_void).is_null() {
        if php_zend_type_core::flags_any_set((*(*c).ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
            && php_zend_type_core::flags_are_clear((*c).value.u2.constant_flags, CONST_OWNED as uint32_t)
            || (*(*c).ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
        {
            return;
        }
        if !(*accel_globals.current_persistent_script).corrupted
            && php_zend_type_core::value_is_nonzero(zend_accel_in_shm((*zv).value.ptr) as ::core::ffi::c_int)
        {
            return;
        }
        zend_shared_alloc_register_xlat_entry(
            c as *const ::core::ffi::c_void,
            c as *const ::core::ffi::c_void,
        );
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_class_constant>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        zend_persist_zval_calc(&raw mut (*c).value);
        if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.save_comments as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*c).doc_comment.is_null())
        {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*c).doc_comment as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*c).doc_comment).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        }
        if php_zend_type_core::ptr_is_present((*c).attributes.is_null()) {
            zend_persist_attributes_calc((*c).attributes);
        }
        zend_persist_type_calc(&raw mut (*c).type_0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_persist_class_entry_calc(mut ce: *mut zend_class_entry) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        if !zend_shared_alloc_get_xlat_entry(ce as *const ::core::ffi::c_void).is_null() {
            return;
        }
        zend_shared_alloc_register_xlat_entry(
            ce as *const ::core::ffi::c_void,
            ce as *const ::core::ffi::c_void,
        );
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_class_entry>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*ce).name as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*ce).name).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !((*ce).name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*ce).name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp: *mut zend_string = accel_new_interned_string((*ce).name);
                if tmp != (*ce).name {
                    (*ce).name = tmp;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*ce).name as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*ce).name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null())
                && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
            {
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*ce).c2rust_unnamed.parent_name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_0: *mut zend_string =
                        accel_new_interned_string((*ce).c2rust_unnamed.parent_name);
                    if tmp_0 != (*ce).c2rust_unnamed.parent_name {
                        (*ce).c2rust_unnamed.parent_name = tmp_0;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*ce).c2rust_unnamed.parent_name).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
            }
        }
        zend_hash_persist_calc(&raw mut (*ce).function_table);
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
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*p).key as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_1: *mut zend_string =
                        accel_new_interned_string((*p).key as *mut zend_string);
                    if tmp_1 != (*p).key {
                        (*p).key = tmp_1 as *mut zend_string;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*p).key as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*p).key).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                zend_persist_class_method_calc((*p).val.value.ptr as *mut zend_op_array);
            }
            _p = _p.offset(1);
        }
        if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
            let mut i: ::core::ffi::c_int = 0;
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*ce).default_properties_count as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
            i = 0 as ::core::ffi::c_int;
            while i < (*ce).default_properties_count {
                zend_persist_zval_calc(
                    (*ce).default_properties_table.offset(i as isize) as *mut zval
                );
                i += 1;
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
            let mut i_0: ::core::ffi::c_int = 0;
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*ce).default_static_members_count as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
            i_0 = 0 as ::core::ffi::c_int;
            while i_0 < (*ce).default_static_members_count {
                if zval_get_type(
                    (*ce).default_static_members_table.offset(i_0 as isize) as *mut zval
                ) as ::core::ffi::c_int
                    != IS_INDIRECT
                {
                    zend_persist_zval_calc(
                        (*ce).default_static_members_table.offset(i_0 as isize) as *mut zval
                    );
                }
                i_0 += 1;
            }
        }
        zend_hash_persist_calc(&raw mut (*ce).constants_table);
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
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*p).key as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_2: *mut zend_string =
                        accel_new_interned_string((*p).key as *mut zend_string);
                    if tmp_2 != (*p).key {
                        (*p).key = tmp_2 as *mut zend_string;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*p).key as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*p).key).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                zend_persist_class_constant_calc(&raw mut (*p).val);
            }
            _p_0 = _p_0.offset(1);
        }
        zend_hash_persist_calc(&raw mut (*ce).properties_info);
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
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*p).key as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*p).key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p).key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_3: *mut zend_string =
                        accel_new_interned_string((*p).key as *mut zend_string);
                    if tmp_3 != (*p).key {
                        (*p).key = tmp_3 as *mut zend_string;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*p).key as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add((*(*p).key).len)
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                if (*prop).ce == ce {
                    zend_persist_property_info_calc(prop);
                }
            }
            _p_1 = _p_1.offset(1);
        }
        if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<*mut zend_property_info>() as usize)
                            .wrapping_mul((*ce).default_properties_count as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) && php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<*mut zend_class_entry>() as usize)
                            .wrapping_mul((*ce).num_interfaces as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
        }
        if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
            (*accel_globals.current_persistent_script).size = ((*accel_globals
                .current_persistent_script)
                .size
                as ::core::ffi::c_ulong)
                .wrapping_add(
                    ((::core::mem::size_of::<zend_class_iterator_funcs>() as usize).wrapping_add(
                        (if ::core::mem::align_of::<align_test>() < 8 as usize {
                            8 as usize
                        } else {
                            ::core::mem::align_of::<align_test>()
                        })
                        .wrapping_sub(1 as usize),
                    ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
                ) as size_t as size_t;
        }
        if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<zend_class_arrayaccess_funcs>() as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
        }
        if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
            return;
        }
        if php_zend_type_core::ptr_is_present((*ce).info.user.filename.is_null()) {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*ce).info.user.filename as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*ce).info.user.filename).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        }
        if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.save_comments as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*ce).doc_comment.is_null())
        {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*ce).doc_comment as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*ce).doc_comment).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        }
        if php_zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
            zend_persist_attributes_calc((*ce).attributes);
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) {
            let mut i_1: uint32_t = 0;
            if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                i_1 = 0 as uint32_t;
                while i_1 < (*ce).num_interfaces {
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(*(*ce)
                                            .c2rust_unnamed_1
                                            .interface_names
                                            .offset(i_1 as isize))
                                        .name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name
                        as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name
                            as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_4: *mut zend_string = accel_new_interned_string(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name,
                        );
                        if tmp_4
                            != (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name
                        {
                            let ref mut fresh3 =
                                (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).name;
                            *fresh3 = tmp_4;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                                        .name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(*(*ce)
                                                .c2rust_unnamed_1
                                                .interface_names
                                                .offset(i_1 as isize))
                                            .name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                                    .lc_name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(*(*ce)
                                            .c2rust_unnamed_1
                                            .interface_names
                                            .offset(i_1 as isize))
                                        .lc_name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                        .lc_name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).lc_name
                            as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_5: *mut zend_string = accel_new_interned_string(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize)).lc_name,
                        );
                        if tmp_5
                            != (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                                .lc_name
                        {
                            let ref mut fresh4 =
                                (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                                    .lc_name;
                            *fresh4 = tmp_5;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (*(*ce).c2rust_unnamed_1.interface_names.offset(i_1 as isize))
                                        .lc_name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(*(*ce)
                                                .c2rust_unnamed_1
                                                .interface_names
                                                .offset(i_1 as isize))
                                            .lc_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                    i_1 = i_1.wrapping_add(1);
                }
                (*accel_globals.current_persistent_script).size =
                    ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((::core::mem::size_of::<zend_class_name>() as usize)
                                .wrapping_mul((*ce).num_interfaces as usize)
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
                                .wrapping_sub(1 as usize))
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
            }
        }
        if php_zend_type_core::value_is_nonzero((*ce).num_traits) {
            let mut i_2: uint32_t = 0;
            i_2 = 0 as uint32_t;
            while i_2 < (*ce).num_traits {
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*(*ce).trait_names.offset(i_2 as isize)).name
                                as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*(*ce).trait_names.offset(i_2 as isize)).name).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*(*ce).trait_names.offset(i_2 as isize)).name
                    as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).trait_names.offset(i_2 as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_6: *mut zend_string =
                        accel_new_interned_string((*(*ce).trait_names.offset(i_2 as isize)).name);
                    if tmp_6 != (*(*ce).trait_names.offset(i_2 as isize)).name {
                        let ref mut fresh5 = (*(*ce).trait_names.offset(i_2 as isize)).name;
                        *fresh5 = tmp_6;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*(*ce).trait_names.offset(i_2 as isize)).name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(*(*ce).trait_names.offset(i_2 as isize)).name).len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                if (*accel_globals.current_persistent_script).corrupted {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*(*ce).trait_names.offset(i_2 as isize)).lc_name
                                as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add(
                                    (*(*(*ce).trait_names.offset(i_2 as isize)).lc_name).len,
                                )
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                } else if !((*(*ce).trait_names.offset(i_2 as isize)).lc_name
                    as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*(*ce).trait_names.offset(i_2 as isize)).lc_name
                        as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                {
                    let mut tmp_7: *mut zend_string = accel_new_interned_string(
                        (*(*ce).trait_names.offset(i_2 as isize)).lc_name,
                    );
                    if tmp_7 != (*(*ce).trait_names.offset(i_2 as isize)).lc_name {
                        let ref mut fresh6 = (*(*ce).trait_names.offset(i_2 as isize)).lc_name;
                        *fresh6 = tmp_7;
                    } else {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (*(*ce).trait_names.offset(i_2 as isize)).lc_name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(*(*ce).trait_names.offset(i_2 as isize)).lc_name).len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            (*accel_globals.current_persistent_script).size =
                ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                    .wrapping_add(
                        ((::core::mem::size_of::<zend_class_name>() as usize)
                            .wrapping_mul((*ce).num_traits as usize)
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
                            .wrapping_sub(1 as usize))
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
            if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
                i_2 = 0 as uint32_t;
                while !(*(*ce).trait_aliases.offset(i_2 as isize)).is_null() {
                    if !(**(*ce).trait_aliases.offset(i_2 as isize))
                        .trait_method
                        .method_name
                        .is_null()
                    {
                        if (*accel_globals.current_persistent_script).corrupted {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (**(*ce).trait_aliases.offset(i_2 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_2 as isize))
                                                .trait_method
                                                .method_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        } else if !((**(*ce).trait_aliases.offset(i_2 as isize))
                            .trait_method
                            .method_name
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_2 as isize))
                                .trait_method
                                .method_name
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut tmp_8: *mut zend_string = accel_new_interned_string(
                                (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .method_name,
                            );
                            if tmp_8
                                != (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .method_name
                            {
                                let ref mut fresh7 = (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .method_name;
                                *fresh7 = tmp_8;
                            } else {
                                (*accel_globals.current_persistent_script).size = (*accel_globals
                                    .current_persistent_script)
                                    .size
                                    .wrapping_add(zend_shared_memdup_size(
                                        (**(*ce).trait_aliases.offset(i_2 as isize))
                                            .trait_method
                                            .method_name
                                            as *mut ::core::ffi::c_void,
                                        (24 as size_t)
                                            .wrapping_add(
                                                (*(**(*ce).trait_aliases.offset(i_2 as isize))
                                                    .trait_method
                                                    .method_name)
                                                    .len,
                                            )
                                            .wrapping_add(1 as size_t),
                                    ) as size_t);
                            }
                        }
                    }
                    if !(**(*ce).trait_aliases.offset(i_2 as isize))
                        .trait_method
                        .class_name
                        .is_null()
                    {
                        if (*accel_globals.current_persistent_script).corrupted {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (**(*ce).trait_aliases.offset(i_2 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_2 as isize))
                                                .trait_method
                                                .class_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        } else if !((**(*ce).trait_aliases.offset(i_2 as isize))
                            .trait_method
                            .class_name
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_2 as isize))
                                .trait_method
                                .class_name
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut tmp_9: *mut zend_string = accel_new_interned_string(
                                (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .class_name,
                            );
                            if tmp_9
                                != (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .class_name
                            {
                                let ref mut fresh8 = (**(*ce).trait_aliases.offset(i_2 as isize))
                                    .trait_method
                                    .class_name;
                                *fresh8 = tmp_9;
                            } else {
                                (*accel_globals.current_persistent_script).size = (*accel_globals
                                    .current_persistent_script)
                                    .size
                                    .wrapping_add(zend_shared_memdup_size(
                                        (**(*ce).trait_aliases.offset(i_2 as isize))
                                            .trait_method
                                            .class_name
                                            as *mut ::core::ffi::c_void,
                                        (24 as size_t)
                                            .wrapping_add(
                                                (*(**(*ce).trait_aliases.offset(i_2 as isize))
                                                    .trait_method
                                                    .class_name)
                                                    .len,
                                            )
                                            .wrapping_add(1 as size_t),
                                    ) as size_t);
                            }
                        }
                    }
                    if !(**(*ce).trait_aliases.offset(i_2 as isize)).alias.is_null() {
                        if (*accel_globals.current_persistent_script).corrupted {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (**(*ce).trait_aliases.offset(i_2 as isize)).alias
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_aliases.offset(i_2 as isize)).alias)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        } else if !((**(*ce).trait_aliases.offset(i_2 as isize)).alias
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((**(*ce).trait_aliases.offset(i_2 as isize)).alias
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut tmp_10: *mut zend_string = accel_new_interned_string(
                                (**(*ce).trait_aliases.offset(i_2 as isize)).alias,
                            );
                            if tmp_10 != (**(*ce).trait_aliases.offset(i_2 as isize)).alias {
                                let ref mut fresh9 =
                                    (**(*ce).trait_aliases.offset(i_2 as isize)).alias;
                                *fresh9 = tmp_10;
                            } else {
                                (*accel_globals.current_persistent_script).size = (*accel_globals
                                    .current_persistent_script)
                                    .size
                                    .wrapping_add(zend_shared_memdup_size(
                                        (**(*ce).trait_aliases.offset(i_2 as isize)).alias
                                            as *mut ::core::ffi::c_void,
                                        (24 as size_t)
                                            .wrapping_add(
                                                (*(**(*ce).trait_aliases.offset(i_2 as isize))
                                                    .alias)
                                                    .len,
                                            )
                                            .wrapping_add(1 as size_t),
                                    ) as size_t);
                            }
                        }
                    }
                    (*accel_globals.current_persistent_script).size =
                        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                            .wrapping_add(
                                ((::core::mem::size_of::<zend_trait_alias>() as usize)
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
                                    .wrapping_sub(1 as usize))
                                    as ::core::ffi::c_ulong,
                            ) as size_t as size_t;
                    i_2 = i_2.wrapping_add(1);
                }
                (*accel_globals.current_persistent_script).size =
                    ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((::core::mem::size_of::<*mut zend_trait_alias>() as usize)
                                .wrapping_mul(i_2.wrapping_add(1 as uint32_t) as usize)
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
                                .wrapping_sub(1 as usize))
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
            }
            if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
                let mut j: ::core::ffi::c_int = 0;
                i_2 = 0 as uint32_t;
                while !(*(*ce).trait_precedences.offset(i_2 as isize)).is_null() {
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (**(*ce).trait_precedences.offset(i_2 as isize))
                                    .trait_method
                                    .method_name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(**(*ce).trait_precedences.offset(i_2 as isize))
                                            .trait_method
                                            .method_name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((**(*ce).trait_precedences.offset(i_2 as isize))
                        .trait_method
                        .method_name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((**(*ce).trait_precedences.offset(i_2 as isize))
                            .trait_method
                            .method_name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_11: *mut zend_string = accel_new_interned_string(
                            (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .method_name,
                        );
                        if tmp_11
                            != (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .method_name
                        {
                            let ref mut fresh10 = (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .method_name;
                            *fresh10 = tmp_11;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (**(*ce).trait_precedences.offset(i_2 as isize))
                                        .trait_method
                                        .method_name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_precedences.offset(i_2 as isize))
                                                .trait_method
                                                .method_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                    if (*accel_globals.current_persistent_script).corrupted {
                        (*accel_globals.current_persistent_script).size = (*accel_globals
                            .current_persistent_script)
                            .size
                            .wrapping_add(zend_shared_memdup_size(
                                (**(*ce).trait_precedences.offset(i_2 as isize))
                                    .trait_method
                                    .class_name
                                    as *mut ::core::ffi::c_void,
                                (24 as size_t)
                                    .wrapping_add(
                                        (*(**(*ce).trait_precedences.offset(i_2 as isize))
                                            .trait_method
                                            .class_name)
                                            .len,
                                    )
                                    .wrapping_add(1 as size_t),
                            ) as size_t);
                    } else if !((**(*ce).trait_precedences.offset(i_2 as isize))
                        .trait_method
                        .class_name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((**(*ce).trait_precedences.offset(i_2 as isize))
                            .trait_method
                            .class_name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
                    {
                        let mut tmp_12: *mut zend_string = accel_new_interned_string(
                            (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .class_name,
                        );
                        if tmp_12
                            != (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .class_name
                        {
                            let ref mut fresh11 = (**(*ce).trait_precedences.offset(i_2 as isize))
                                .trait_method
                                .class_name;
                            *fresh11 = tmp_12;
                        } else {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    (**(*ce).trait_precedences.offset(i_2 as isize))
                                        .trait_method
                                        .class_name
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (*(**(*ce).trait_precedences.offset(i_2 as isize))
                                                .trait_method
                                                .class_name)
                                                .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        }
                    }
                    j = 0 as ::core::ffi::c_int;
                    while (j as uint32_t)
                        < (**(*ce).trait_precedences.offset(i_2 as isize)).num_excludes
                    {
                        if (*accel_globals.current_persistent_script).corrupted {
                            (*accel_globals.current_persistent_script).size = (*accel_globals
                                .current_persistent_script)
                                .size
                                .wrapping_add(zend_shared_memdup_size(
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_void,
                                    (24 as size_t)
                                        .wrapping_add(
                                            (**(&raw mut (**(*ce)
                                                .trait_precedences
                                                .offset(i_2 as isize))
                                            .exclude_class_names
                                                as *mut *mut zend_string)
                                                .offset(j as isize))
                                            .len,
                                        )
                                        .wrapping_add(1 as size_t),
                                ) as size_t);
                        } else if !(*(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                            .exclude_class_names
                            as *mut *mut zend_string)
                            .offset(j as isize)
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && (*(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                .exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char)
                        {
                            let mut tmp_13: *mut zend_string = accel_new_interned_string(
                                *(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                    .exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize),
                            );
                            if tmp_13
                                != *(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                    .exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize)
                            {
                                let ref mut fresh12 =
                                    *(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                        .exclude_class_names
                                        as *mut *mut zend_string)
                                        .offset(j as isize);
                                *fresh12 = tmp_13;
                            } else {
                                (*accel_globals.current_persistent_script).size = (*accel_globals
                                    .current_persistent_script)
                                    .size
                                    .wrapping_add(zend_shared_memdup_size(
                                        *(&raw mut (**(*ce).trait_precedences.offset(i_2 as isize))
                                            .exclude_class_names
                                            as *mut *mut zend_string)
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                        (24 as size_t)
                                            .wrapping_add(
                                                (**(&raw mut (**(*ce)
                                                    .trait_precedences
                                                    .offset(i_2 as isize))
                                                .exclude_class_names
                                                    as *mut *mut zend_string)
                                                    .offset(j as isize))
                                                .len,
                                            )
                                            .wrapping_add(1 as size_t),
                                    ) as size_t);
                            }
                        }
                        j += 1;
                    }
                    (*accel_globals.current_persistent_script).size =
                        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                            .wrapping_add(
                                ((::core::mem::size_of::<zend_trait_precedence>() as usize)
                                    .wrapping_add(
                                        ((**(*ce).trait_precedences.offset(i_2 as isize))
                                            .num_excludes
                                            .wrapping_sub(1 as uint32_t)
                                            as usize)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<*mut zend_string>() as usize,
                                            ),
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
                                    .wrapping_sub(1 as usize))
                                    as ::core::ffi::c_ulong,
                            ) as size_t as size_t;
                    i_2 = i_2.wrapping_add(1);
                }
                (*accel_globals.current_persistent_script).size =
                    ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((::core::mem::size_of::<*mut zend_trait_precedence>() as usize)
                                .wrapping_mul(i_2.wrapping_add(1 as uint32_t) as usize)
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
                                .wrapping_sub(1 as usize))
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
            }
        }
    }
}
unsafe extern "C" fn zend_accel_persist_class_table_calc(mut class_table: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    zend_hash_persist_calc(class_table);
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
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*p).key as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*p).key).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !((*p).key as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*p).key as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp: *mut zend_string =
                    accel_new_interned_string((*p).key as *mut zend_string);
                if tmp != (*p).key {
                    (*p).key = tmp as *mut zend_string;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*p).key as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            zend_persist_class_entry_calc((*p).val.value.ce as *mut zend_class_entry);
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_persist_warnings_calc(
    mut num_warnings: uint32_t,
    mut warnings: *mut *mut zend_error_info,
) {
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((num_warnings as usize)
                .wrapping_mul(::core::mem::size_of::<*mut zend_error_info>() as usize)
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
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_warnings {
        (*accel_globals.current_persistent_script).size =
            ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
                ((::core::mem::size_of::<zend_error_info>() as usize).wrapping_add(
                    (if ::core::mem::align_of::<align_test>() < 8 as usize {
                        8 as usize
                    } else {
                        ::core::mem::align_of::<align_test>()
                    })
                    .wrapping_sub(1 as usize),
                ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (**warnings.offset(i as isize)).filename as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(**warnings.offset(i as isize)).filename).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (**warnings.offset(i as isize)).message as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(**warnings.offset(i as isize)).message).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_persist_early_bindings_calc(
    mut num_early_bindings: uint32_t,
    mut early_bindings: *mut zend_early_binding,
) {
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((::core::mem::size_of::<zend_early_binding>() as usize)
                .wrapping_mul(num_early_bindings as usize)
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
                .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_early_bindings {
        let mut early_binding: *mut zend_early_binding =
            early_bindings.offset(i as isize) as *mut zend_early_binding;
        if (*accel_globals.current_persistent_script).corrupted {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*early_binding).lcname as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*early_binding).lcname).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        } else if !((*early_binding).lcname as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*early_binding).lcname as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut tmp: *mut zend_string = accel_new_interned_string((*early_binding).lcname);
            if tmp != (*early_binding).lcname {
                (*early_binding).lcname = tmp;
            } else {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*early_binding).lcname as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*early_binding).lcname).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            }
        }
        if (*accel_globals.current_persistent_script).corrupted {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*early_binding).rtd_key as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*early_binding).rtd_key).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        } else if !((*early_binding).rtd_key as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*early_binding).rtd_key as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut tmp_0: *mut zend_string = accel_new_interned_string((*early_binding).rtd_key);
            if tmp_0 != (*early_binding).rtd_key {
                (*early_binding).rtd_key = tmp_0;
            } else {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*early_binding).rtd_key as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*early_binding).rtd_key).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            }
        }
        if (*accel_globals.current_persistent_script).corrupted {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*early_binding).lc_parent_name as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*early_binding).lc_parent_name).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        } else if !((*early_binding).lc_parent_name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*early_binding).lc_parent_name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut tmp_1: *mut zend_string =
                accel_new_interned_string((*early_binding).lc_parent_name);
            if tmp_1 != (*early_binding).lc_parent_name {
                (*early_binding).lc_parent_name = tmp_1;
            } else {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*early_binding).lc_parent_name as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*early_binding).lc_parent_name).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            }
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_script_persist_calc(
    mut new_persistent_script: *mut zend_persistent_script,
    mut for_shm: ::core::ffi::c_int,
) -> uint32_t {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    (*new_persistent_script).mem = NULL;
    (*new_persistent_script).size = 0 as size_t;
    (*new_persistent_script).corrupted = false_0 != 0;
    accel_globals.current_persistent_script = new_persistent_script;
    if php_zend_type_core::value_is_zero(for_shm) {
        (*new_persistent_script).corrupted = true_0 != 0;
    }
    (*accel_globals.current_persistent_script).size =
        ((*accel_globals.current_persistent_script).size as ::core::ffi::c_ulong).wrapping_add(
            ((::core::mem::size_of::<zend_persistent_script>() as usize).wrapping_add(
                (if ::core::mem::align_of::<align_test>() < 8 as usize {
                    8 as usize
                } else {
                    ::core::mem::align_of::<align_test>()
                })
                .wrapping_sub(1 as usize),
            ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as usize
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as usize)) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if (*accel_globals.current_persistent_script).corrupted {
        (*accel_globals.current_persistent_script).size = (*accel_globals
            .current_persistent_script)
            .size
            .wrapping_add(zend_shared_memdup_size(
                (*new_persistent_script).script.filename as *mut ::core::ffi::c_void,
                (24 as size_t)
                    .wrapping_add((*(*new_persistent_script).script.filename).len)
                    .wrapping_add(1 as size_t),
            ) as size_t);
    } else if !((*new_persistent_script).script.filename as *mut ::core::ffi::c_char
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && ((*new_persistent_script).script.filename as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut tmp: *mut zend_string =
            accel_new_interned_string((*new_persistent_script).script.filename);
        if tmp != (*new_persistent_script).script.filename {
            (*new_persistent_script).script.filename = tmp;
        } else {
            (*accel_globals.current_persistent_script).size = (*accel_globals
                .current_persistent_script)
                .size
                .wrapping_add(zend_shared_memdup_size(
                    (*new_persistent_script).script.filename as *mut ::core::ffi::c_void,
                    (24 as size_t)
                        .wrapping_add((*(*new_persistent_script).script.filename).len)
                        .wrapping_add(1 as size_t),
                ) as size_t);
        }
    }
    (*new_persistent_script).size = (*new_persistent_script).size.wrapping_add(63 as size_t)
        & !(63 as ::core::ffi::c_int) as size_t;
    if (*new_persistent_script).script.class_table.nNumUsed
        != (*new_persistent_script).script.class_table.nNumOfElements
    {
        zend_hash_rehash(&raw mut (*new_persistent_script).script.class_table);
    }
    zend_accel_persist_class_table_calc(&raw mut (*new_persistent_script).script.class_table);
    if (*new_persistent_script).script.function_table.nNumUsed
        != (*new_persistent_script)
            .script
            .function_table
            .nNumOfElements
    {
        zend_hash_rehash(&raw mut (*new_persistent_script).script.function_table);
    }
    zend_hash_persist_calc(&raw mut (*new_persistent_script).script.function_table);
    let mut __ht: *const HashTable = &raw mut (*new_persistent_script).script.function_table;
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
            if (*accel_globals.current_persistent_script).corrupted {
                (*accel_globals.current_persistent_script).size = (*accel_globals
                    .current_persistent_script)
                    .size
                    .wrapping_add(zend_shared_memdup_size(
                        (*p).key as *mut ::core::ffi::c_void,
                        (24 as size_t)
                            .wrapping_add((*(*p).key).len)
                            .wrapping_add(1 as size_t),
                    ) as size_t);
            } else if !((*p).key as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*p).key as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut tmp_0: *mut zend_string =
                    accel_new_interned_string((*p).key as *mut zend_string);
                if tmp_0 != (*p).key {
                    (*p).key = tmp_0 as *mut zend_string;
                } else {
                    (*accel_globals.current_persistent_script).size = (*accel_globals
                        .current_persistent_script)
                        .size
                        .wrapping_add(zend_shared_memdup_size(
                            (*p).key as *mut ::core::ffi::c_void,
                            (24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t),
                        ) as size_t);
                }
            }
            zend_persist_op_array_calc(&raw mut (*p).val);
        }
        _p = _p.offset(1);
    }
    zend_persist_op_array_calc_ex(&raw mut (*new_persistent_script).script.main_op_array);
    zend_persist_warnings_calc(
        (*new_persistent_script).num_warnings,
        (*new_persistent_script).warnings,
    );
    zend_persist_early_bindings_calc(
        (*new_persistent_script).num_early_bindings,
        (*new_persistent_script).early_bindings,
    );
    (*new_persistent_script).corrupted = false_0 != 0;
    accel_globals.current_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    return (*new_persistent_script).size as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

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
