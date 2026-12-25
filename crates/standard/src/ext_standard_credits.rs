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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_print_info_htmlhead();
    fn php_info_print_table_colspan_header(
        num_cols: ::core::ffi::c_int,
        header: *const ::core::ffi::c_char,
    );
    fn php_info_print_table_header(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut sapi_module: sapi_module_struct;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type int64_t = __int64_t;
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
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
pub type zend_function_entry = _zend_function_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
pub const PHP_CREDITS_GROUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_CREDITS_GENERAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_CREDITS_SAPI: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_CREDITS_MODULES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const PHP_CREDITS_DOCS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const PHP_CREDITS_FULLPAGE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const PHP_CREDITS_QA: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const PHP_CREDITS_WEB: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_print_credits(mut flag: ::core::ffi::c_int) {
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) && php_zend_type_core::flags_any_set(flag, PHP_CREDITS_FULLPAGE) {
        php_print_info_htmlhead();
    }
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char =
            b"<h1>PHP Credits</h1>\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
    } else {
        let mut __str_0: *const ::core::ffi::c_char =
            b"PHP Credits\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_0, strlen(__str_0));
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_GROUP) {
        php_info_print_table_start();
        php_info_print_table_header(
            1 as ::core::ffi::c_int,
            b"PHP Group\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Thies C. Arntzen, Stig Bakken, Shane Caraveo, Andi Gutmans, Rasmus Lerdorf, Sam Ruby, Sascha Schumann, Zeev Suraski, Jim Winstead, Andrei Zmievski\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_GENERAL) {
        php_info_print_table_start();
        if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
            php_info_print_table_header(
                1 as ::core::ffi::c_int,
                b"Language Design &amp; Concept\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            php_info_print_table_header(
                1 as ::core::ffi::c_int,
                b"Language Design & Concept\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Andi Gutmans, Rasmus Lerdorf, Zeev Suraski, Marcus Boerger\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"PHP Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Contribution\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zend Scripting Language Engine\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Stanislav Malyshev, Marcus Boerger, Dmitry Stogov, Xinchen Hui, Nikita Popov\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Extension Module API\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Andrei Zmievski\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"UNIX Build and Modularization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Sascha Schumann, Jani Taskinen, Peter Kokot\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Windows Support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shane Caraveo, Zeev Suraski, Wez Furlong, Pierre-Alain Joye, Anatol Belski, Kalle Sommer Nielsen\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Server API (SAPI) Abstraction Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Shane Caraveo, Zeev Suraski\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Streams Abstraction Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Sara Golemon\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Data Objects Layer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Marcus Boerger, Sterling Hughes, George Schlossnagle, Ilia Alshanetsky\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Output Handler\0" as *const u8 as *const ::core::ffi::c_char,
            b"Zeev Suraski, Thies C. Arntzen, Marcus Boerger, Michael Wallner\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Consistent 64 bit support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Anthony Ferrara, Anatol Belski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_SAPI) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"SAPI Modules\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Contribution\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Apache 2 Handler\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ian Holsman, Justin Erenkrantz (based on Apache 2 Filter code)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"CGI / FastCGI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stig Bakken, Shane Caraveo, Dmitry Stogov\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"CLI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic, Marcus Boerger, Johannes Schlueter, Moriyoshi Koizumi, Xinchen Hui\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Embed\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FastCGI Process Manager\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Nigmatulin, dreamcat4, Antony Dovgal, Jerome Loyet\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"litespeed\0" as *const u8 as *const ::core::ffi::c_char,
            b"George Wang\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
            b"Felipe Pena, Joe Watkins, Bob Weinand\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_MODULES) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Module Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Module\0" as *const u8 as *const ::core::ffi::c_char,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"BC Math\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Bzip2\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Calendar\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shane Caraveo, Colin Viebrock, Hartmut Holzgraefe, Wez Furlong\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"COM and .Net\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ctype\0" as *const u8 as *const ::core::ffi::c_char,
            b"Hartmut Holzgraefe\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"cURL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Date/Time Support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Derick Rethans\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DB-LIB (MS SQL, Sybase)\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Frank M. Kromann, Adam Baratz\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DBA\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sascha Schumann, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"DOM\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards, Marcus Boerger, Nora Dossche\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"enchant\0" as *const u8 as *const ::core::ffi::c_char,
            b"Pierre-Alain Joye, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"EXIF\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FFI\0" as *const u8 as *const ::core::ffi::c_char,
            b"Dmitry Stogov\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"fileinfo\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ilia Alshanetsky, Pierre Alain Joye, Scott MacVicar, Derick Rethans, Anatol Belski\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Firebird driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ard Biesheuvel\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"FTP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stefan Esser, Andrew Skalski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GD imaging\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stig Bakken, Jim Winstead, Jouni Ahto, Ilia Alshanetsky, Pierre-Alain Joye, Marcus Boerger, Mark Randall\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GetText\0" as *const u8 as *const ::core::ffi::c_char,
            b"Alex Plotnick\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"GNU GMP support\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stanislav Malyshev\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Iconv\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rui Hirokawa, Stig Bakken, Moriyoshi Koizumi\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Input Filter\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Derick Rethans, Pierre-Alain Joye, Ilia Alshanetsky\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Internationalization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Ed Batutis, Vladimir Iordanov, Dmitry Lakhtyuk, Stanislav Malyshev, Vadim Savchuk, Kirti Velankar\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"JSON\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jakub Zelenka, Omar Kilani, Scott MacVicar\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"LDAP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Amitay Isaacs, Eric Warnke, Rasmus Lerdorf, Gerrit Thomson, Stig Venaas\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"LIBXML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards, Marcus Boerger, Wez Furlong, Shane Caraveo\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Multibyte String Functions\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tsukada Takuya, Rui Hirokawa\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQL driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"George Schlossnagle, Wez Furlong, Ilia Alshanetsky, Johannes Schlueter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQLi\0" as *const u8 as *const ::core::ffi::c_char,
            b"Zak Greant, Georg Richter, Andrey Hristov, Ulf Wendel\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"MySQLnd\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrey Hristov, Ulf Wendel, Georg Richter, Johannes Schl\xC3\xBCter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ODBC driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"ODBC\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Andreas Karajannis, Frank M. Kromann, Daniel R. Kalowsky\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Opcache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andi Gutmans, Zeev Suraski, Stanislav Malyshev, Dmitry Stogov, Xinchen Hui\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"OpenSSL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Venaas, Wez Furlong, Sascha Kettler, Scott MacVicar, Eliot Lear\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"pcntl\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jason Greene, Arnaud Le Blanc\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Perl Compatible Regexps\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Zmievski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Archive\0" as *const u8 as *const ::core::ffi::c_char,
            b"Gregory Beaver, Marcus Boerger\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Data Objects\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong, Marcus Boerger, Sterling Hughes, George Schlossnagle, Ilia Alshanetsky\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP hash\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sara Golemon, Rasmus Lerdorf, Stefan Esser, Michael Wallner, Scott MacVicar\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Posix\0" as *const u8 as *const ::core::ffi::c_char,
            b"Kristian Koehntopp\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PostgreSQL driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Edin Kadribasic, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PostgreSQL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Jouni Ahto, Zeev Suraski, Yasuo Ohgaki, Chris Kings-Lynne\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"random\0" as *const u8 as *const ::core::ffi::c_char,
            b"Go Kudo, Tim D\xC3\xBCsterhus, Guilliam Xavier, Christoph M. Becker, Jakub Zelenka, Bob Weinand, M\xC3\xA1t\xC3\xA9 Kocsis, and Original RNG implementators\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Readline\0" as *const u8 as *const ::core::ffi::c_char,
            b"Thies C. Arntzen\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Reflection\0" as *const u8 as *const ::core::ffi::c_char,
            b"Marcus Boerger, Timm Friebe, George Schlossnagle, Andrei Zmievski, Johannes Schlueter\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sessions\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sascha Schumann, Andrei Zmievski\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Shared Memory Operations\0" as *const u8 as *const ::core::ffi::c_char,
            b"Slava Poliakov, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SimpleXML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Sterling Hughes, Marcus Boerger, Rob Richards\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SNMP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Harrie Hazewinkel, Mike Jackson, Steven Lawrance, Johann Hanne, Boris Lytochkin\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SOAP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Brad Lafountain, Shane Caraveo, Dmitry Stogov\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sockets\0" as *const u8 as *const ::core::ffi::c_char,
            b"Chris Vandomelen, Sterling Hughes, Daniel Beulshausen, Jason Greene\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Sodium\0" as *const u8 as *const ::core::ffi::c_char,
            b"Frank Denis\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SPL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Marcus Boerger, Etienne Kneuss\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SQLite 3.x driver for PDO\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SQLite3\0" as *const u8 as *const ::core::ffi::c_char,
            b"Scott MacVicar, Ilia Alshanetsky, Brad Dewar\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Message based IPC\0" as *const u8 as *const ::core::ffi::c_char,
            b"Wez Furlong\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Semaphores\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tom May\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"System V Shared Memory\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Cartus\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"tidy\0" as *const u8 as *const ::core::ffi::c_char,
            b"John Coggeshall, Ilia Alshanetsky\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"tokenizer\0" as *const u8 as *const ::core::ffi::c_char,
            b"Andrei Zmievski, Johannes Schlueter\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"uri\0" as *const u8 as *const ::core::ffi::c_char,
            b"M\xC3\xA1t\xC3\xA9 Kocsis, Tim D\xC3\xBCsterhus, Ignace Nyamagana Butera, Arnaud Le Blanc, Dennis Snell, Nora Dossche, Nicolas Grekas\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XML\0" as *const u8 as *const ::core::ffi::c_char,
            b"Stig Bakken, Thies C. Arntzen, Sterling Hughes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XMLReader\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rob Richards\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XMLWriter\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rob Richards, Pierre-Alain Joye\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"XSL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Christian Stocker, Rob Richards\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zip\0" as *const u8 as *const ::core::ffi::c_char,
            b"Pierre-Alain Joye, Remi Collet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Zlib\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Stefan Roehrich, Zeev Suraski, Jade Nicoletti, Michael Wallner\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_DOCS) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"PHP Documentation\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Authors\0" as *const u8 as *const ::core::ffi::c_char,
            b"Mehdi Achour, Friedhelm Betz, Antony Dovgal, Nuno Lopes, Hannes Magnusson, Philip Olson, Georg Richter, Damien Seguy, Jakub Vrana, Adam Harvey\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Editor\0" as *const u8 as *const ::core::ffi::c_char,
            b"Peter Cowburn\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"User Note Maintainers\0" as *const u8 as *const ::core::ffi::c_char,
            b"Daniel P. Brown, Thiago Henrique Pojda\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Other Contributors\0" as *const u8 as *const ::core::ffi::c_char,
            b"Previously active authors, editors and other contributors are listed in the manual.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_QA) {
        php_info_print_table_start();
        php_info_print_table_header(
            1 as ::core::ffi::c_int,
            b"PHP Quality Assurance Team\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            1 as ::core::ffi::c_int,
            b"Ilia Alshanetsky, Joerg Behrens, Antony Dovgal, Stefan Esser, Moriyoshi Koizumi, Magnus Maatta, Sebastian Nohn, Derick Rethans, Melvyn Sopacua, Pierre-Alain Joye, Dmitry Stogov, Felipe Pena, David Soria Parra, Stanislav Malyshev, Julien Pauli, Stephen Zarkos, Anatol Belski, Remi Collet, Ferenc Kovacs\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::flags_any_set(flag, PHP_CREDITS_WEB) {
        php_info_print_table_start();
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Websites and Infrastructure team\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"PHP Websites Team\0" as *const u8 as *const ::core::ffi::c_char,
            b"Rasmus Lerdorf, Hannes Magnusson, Philip Olson, Lukas Kahwe Smith, Pierre-Alain Joye, Kalle Sommer Nielsen, Peter Cowburn, Adam Harvey, Ferenc Kovacs, Levi Morrison\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Event Maintainers\0" as *const u8 as *const ::core::ffi::c_char,
            b"Damien Seguy, Daniel P. Brown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Network Infrastructure\0" as *const u8 as *const ::core::ffi::c_char,
            b"Daniel P. Brown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Windows Infrastructure\0" as *const u8 as *const ::core::ffi::c_char,
            b"Alex Schoenmaker\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_info_print_table_end();
    }
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) && php_zend_type_core::flags_any_set(flag, PHP_CREDITS_FULLPAGE) {
        let mut __str_1: *const ::core::ffi::c_char =
            b"</div></body></html>\n\0" as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_1, strlen(__str_1));
    }
}
