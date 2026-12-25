#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn php_dom_retrieve_templated_content(
        private_data: *mut php_dom_private_data,
        template_node: *const xmlNode,
    ) -> xmlNodePtr;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_mathml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_svg_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xlink_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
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
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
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
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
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
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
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
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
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
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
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
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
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
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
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
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type xmlChar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDoc {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *mut ::core::ffi::c_char,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub compression: ::core::ffi::c_int,
    pub standalone: ::core::ffi::c_int,
    pub intSubset: *mut _xmlDtd,
    pub extSubset: *mut _xmlDtd,
    pub oldNs: *mut _xmlNs,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub ids: *mut ::core::ffi::c_void,
    pub refs: *mut ::core::ffi::c_void,
    pub URL: *const xmlChar,
    pub charset: ::core::ffi::c_int,
    pub dict: *mut _xmlDict,
    pub psvi: *mut ::core::ffi::c_void,
    pub parseFlags: ::core::ffi::c_int,
    pub properties: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
pub type xmlElementType = xmlNsType;
pub type xmlNsType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlNsType = 21;
pub const XML_XINCLUDE_END: xmlNsType = 20;
pub const XML_XINCLUDE_START: xmlNsType = 19;
pub const XML_NAMESPACE_DECL: xmlNsType = 18;
pub const XML_ENTITY_DECL: xmlNsType = 17;
pub const XML_ATTRIBUTE_DECL: xmlNsType = 16;
pub const XML_ELEMENT_DECL: xmlNsType = 15;
pub const XML_DTD_NODE: xmlNsType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlNsType = 13;
pub const XML_NOTATION_NODE: xmlNsType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlNsType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlNsType = 10;
pub const XML_DOCUMENT_NODE: xmlNsType = 9;
pub const XML_COMMENT_NODE: xmlNsType = 8;
pub const XML_PI_NODE: xmlNsType = 7;
pub const XML_ENTITY_NODE: xmlNsType = 6;
pub const XML_ENTITY_REF_NODE: xmlNsType = 5;
pub const XML_CDATA_SECTION_NODE: xmlNsType = 4;
pub const XML_TEXT_NODE: xmlNsType = 3;
pub const XML_ATTRIBUTE_NODE: xmlNsType = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDtd {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDoc,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub notations: *mut ::core::ffi::c_void,
    pub elements: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub entities: *mut ::core::ffi::c_void,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub pentities: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNode {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub content: *mut xmlChar,
    pub properties: *mut _xmlAttr,
    pub nsDef: *mut xmlNs,
    pub psvi: *mut ::core::ffi::c_void,
    pub line: ::core::ffi::c_ushort,
    pub extra: ::core::ffi::c_ushort,
}
pub type xmlNs = _xmlNs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttr {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlAttr,
    pub prev: *mut _xmlAttr,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub atype: xmlAttributeType,
    pub psvi: *mut ::core::ffi::c_void,
}
pub type xmlAttributeType = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_private_data {
    pub header: php_libxml_private_data_header,
    pub ns_mapper: php_dom_libxml_ns_mapper,
    pub template_fragments: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_libxml_ns_mapper {
    pub html_ns: xmlNsPtr,
    pub prefixless_xmlns_ns: xmlNsPtr,
    pub uri_to_prefix_map: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_html5_serialize_context {
    pub write_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub write_string_len: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            size_t,
        ) -> zend_result,
    >,
    pub application_data: *mut ::core::ffi::c_void,
    pub private_data: *mut php_dom_private_data,
}
unsafe extern "C" fn dom_html5_serialize_doctype(
    mut ctx: *mut dom_html5_serialize_context,
    mut dtd: *const xmlDtd,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<!DOCTYPE \0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<!DOCTYPE \0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*dtd).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_comment(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<!--\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<!--\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*node).content.is_null()) {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )((*ctx).application_data, (*node).content as *const ::core::ffi::c_char)
            as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"-->\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"-->\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_processing_instruction(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<?\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<?\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b" \0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b" \0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*node).content.is_null()) {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )((*ctx).application_data, (*node).content as *const ::core::ffi::c_char)
            as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_entity_ref(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"&\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"&\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b";\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b";\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_escape_string(
    mut ctx: *mut dom_html5_serialize_context,
    mut content: *const ::core::ffi::c_char,
    mut attribute_mode: bool,
) -> zend_result {
    let mut last_output: *const ::core::ffi::c_char = content;
    let mut mask: *const ::core::ffi::c_char = if attribute_mode as ::core::ffi::c_int
        != 0
    {
        b"&\xC2\"\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"&\xC2<>\0" as *const u8 as *const ::core::ffi::c_char
    };
    loop {
        let mut chunk_length: size_t = strcspn(content, mask) as size_t;
        content = content.offset(chunk_length as isize);
        if *content as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        match *content as ::core::ffi::c_int {
            38 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&amp;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&amp;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            -62 => {
                if *content.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == -96i32
                {
                    if ((*ctx)
                        .write_string_len
                        .expect(
                            "non-null function pointer",
                        )(
                        (*ctx).application_data,
                        last_output,
                        content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return FAILURE;
                    }
                    if ((*ctx)
                        .write_string_len
                        .expect(
                            "non-null function pointer",
                        )(
                        (*ctx).application_data,
                        b"&nbsp;\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(b"&nbsp;\0" as *const u8 as *const ::core::ffi::c_char),
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return FAILURE;
                    }
                    content = content.offset(1);
                    last_output = content.offset(1 as ::core::ffi::c_int as isize);
                }
            }
            34 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&quot;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            60 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&lt;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&lt;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&gt;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&gt;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {}
        }
        content = content.offset(1);
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        last_output,
        content.offset_from(last_output) as ::core::ffi::c_long as size_t,
    );
}
unsafe extern "C" fn dom_html5_serialize_text_node(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if php_zend_type_core::ptr_is_absent((*node).content.is_null()) {
        return SUCCESS;
    }
    let mut parent: *const xmlNode = (*node).parent;
    if php_zend_type_core::ptr_is_present(parent.is_null())
        && (*parent).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_dom_ns_is_fast(parent, php_dom_ns_is_html_magic_token)
            as ::core::ffi::c_int != 0
    {
        let mut name_length: size_t = strlen(
            (*parent).name as *const ::core::ffi::c_char,
        );
        if dom_local_name_compare_ex(
            parent,
            b"style\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"style\0" as *const u8 as *const ::core::ffi::c_char),
            name_length,
        ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"script\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"script\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"xmp\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xmp\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"iframe\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"iframe\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"noembed\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"noembed\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"noframes\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"noframes\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"plaintext\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"plaintext\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
        {
            return (*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                (*node).content as *const ::core::ffi::c_char,
            );
        }
    }
    return dom_html5_escape_string(
        ctx,
        (*node).content as *const ::core::ffi::c_char,
        false_0 != 0,
    );
}
unsafe extern "C" fn dom_html5_serialize_element_tag_name(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*node).ns.is_null()) && !(*(*node).ns).prefix.is_null()
        && !(php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
            as ::core::ffi::c_int != 0
            || php_dom_ns_is_fast(node, php_dom_ns_is_mathml_magic_token)
                as ::core::ffi::c_int != 0
            || php_dom_ns_is_fast(node, php_dom_ns_is_svg_magic_token)
                as ::core::ffi::c_int != 0)
    {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            (*(*node).ns).prefix as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b":\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b":\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char);
}
unsafe extern "C" fn dom_html5_serialize_element_start(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if (dom_html5_serialize_element_tag_name(ctx, node) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return FAILURE;
    }
    let mut attr: *const xmlAttr = (*node).properties;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b" \0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xml_magic_token,
        ) {
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b"xml:\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xml:\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xmlns_magic_token,
        ) {
            if strcmp(
                (*attr).name as *const ::core::ffi::c_char,
                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"xmlns\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            } else {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    (*attr).name as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xlink_magic_token,
        ) {
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b"xlink:\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xlink:\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        } else if (*(*attr).ns).prefix.is_null() {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        } else {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                (*(*attr).ns).prefix as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b":\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b":\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"=\"\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        let mut child: xmlNodePtr = (*attr).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            if (*child).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_zend_type_core::ptr_is_present((*child).content.is_null()) {
                    if (dom_html5_escape_string(
                        ctx,
                        (*child).content as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int != 0,
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return FAILURE;
                    }
                }
            } else if (*child).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if (dom_html5_escape_string(
                    ctx,
                    (*child).name as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b";\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b";\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            child = (*child).next as xmlNodePtr;
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        attr = (*attr).next;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serializes_as_void(mut node: *const xmlNode) -> bool {
    if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token) {
        let mut name_length: size_t = strlen((*node).name as *const ::core::ffi::c_char);
        if dom_local_name_compare_ex(
            node,
            b"area\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"area\0" as *const u8 as *const ::core::ffi::c_char),
            name_length,
        ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"base\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"base\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"br\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"br\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"col\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"col\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"embed\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"embed\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"hr\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"hr\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"img\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"img\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"input\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"input\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"link\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"link\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"meta\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"source\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"source\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"track\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"track\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"wbr\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"wbr\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"basefont\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"basefont\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"bgsound\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"bgsound\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"frame\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"frame\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"keygen\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"keygen\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"param\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"param\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn dom_html5_serialize_element_end(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if !dom_html5_serializes_as_void(node) {
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"</\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"</\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if (dom_html5_serialize_element_tag_name(ctx, node) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        return (*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b">\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
        );
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_html5_serialize_node(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
    mut bound: *const xmlNode,
) -> zend_result {
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        match (*node).type_0 as ::core::ffi::c_uint {
            14 => {
                if (dom_html5_serialize_doctype(ctx, node as *const xmlDtd)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            4 | 3 => {
                if (dom_html5_serialize_text_node(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            7 => {
                if (dom_html5_serialize_processing_instruction(ctx, node)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            8 => {
                if (dom_html5_serialize_comment(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            1 => {
                if (dom_html5_serialize_element_start(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                let mut children: *const xmlNode = (*node).children;
                if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                    as ::core::ffi::c_int != 0
                    && xmlStrEqual(
                        (*node).name,
                        b"template\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                {
                    children = php_dom_retrieve_templated_content(
                        (*ctx).private_data,
                        node,
                    ) as *const xmlNode;
                }
                if php_zend_type_core::ptr_is_present(children.is_null()) {
                    if !dom_html5_serializes_as_void(node) {
                        node = children;
                        continue;
                    }
                } else if (dom_html5_serialize_element_end(ctx, node)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return FAILURE
                }
            }
            11 => {
                if php_zend_type_core::ptr_is_present((*node).children.is_null()) {
                    node = (*node).children;
                    continue;
                }
            }
            5 => {
                if (dom_html5_serialize_entity_ref(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
            node = (*node).next;
        } else {
            loop {
                node = (*node).parent;
                if node == bound {
                    return SUCCESS;
                }
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if (dom_html5_serialize_element_end(ctx, node) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return FAILURE;
                    }
                }
                if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
                    break;
                }
            }
            node = (*node).next;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html5_serialize(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if (*node).type_0 as ::core::ffi::c_uint
        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return SUCCESS;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_nonzero(dom_html5_serializes_as_void(node) as ::core::ffi::c_int)
    {
        return SUCCESS;
    }
    let mut children: xmlNodePtr = php_dom_retrieve_templated_content(
        (*ctx).private_data,
        node,
    );
    if php_zend_type_core::ptr_is_absent(children.is_null()) {
        children = (*node).children as xmlNodePtr;
    }
    return dom_html5_serialize_node(ctx, children as *const xmlNode, node);
}
#[no_mangle]
pub unsafe extern "C" fn dom_html5_serialize_outer(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = (*node).children;
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            return SUCCESS;
        }
        return dom_html5_serialize_node(ctx, node, (*node).parent);
    } else {
        let mut old_next: xmlNodePtr = (*node).next as xmlNodePtr;
        let ref mut fresh0 = (*(node as xmlNodePtr)).next;
        *fresh0 = ::core::ptr::null_mut::<_xmlNode>();
        let mut result: zend_result = dom_html5_serialize_node(
            ctx,
            node,
            (*node).parent,
        );
        let ref mut fresh1 = (*(node as xmlNodePtr)).next;
        *fresh1 = old_next as *mut _xmlNode;
        return result;
    };
}
#[inline(always)]
unsafe extern "C" fn dom_local_name_compare_ex(
    mut node: *const xmlNode,
    mut tag: *const ::core::ffi::c_char,
    mut tag_length: size_t,
    mut name_length: size_t,
) -> bool {
    return name_length == tag_length
        && memcmp(
            (*node).name as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            tag as *const ::core::ffi::c_void,
            name_length.wrapping_add(1 as size_t),
        ) == 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
