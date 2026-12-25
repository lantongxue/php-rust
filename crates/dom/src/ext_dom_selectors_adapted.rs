#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
extern "C" {
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn trunc(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    static mut executor_globals: zend_executor_globals;
    fn lexbor_str_data_ncasecmp_contain(
        where_0: *const lxb_char_t,
        where_size: size_t,
        what: *const lxb_char_t,
        what_size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_nlocmp_right(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp_contain(
        where_0: *const lxb_char_t,
        where_size: size_t,
        what: *const lxb_char_t,
        what_size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_dobject_create() -> *mut lexbor_dobject_t;
    fn lexbor_dobject_init(
        dobject: *mut lexbor_dobject_t,
        chunk_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_dobject_clean(dobject: *mut lexbor_dobject_t);
    fn lexbor_dobject_destroy(
        dobject: *mut lexbor_dobject_t,
        destroy_self: bool,
    ) -> *mut lexbor_dobject_t;
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr;
    fn php_libxml_attr_value(attr: *const xmlAttr, free: *mut bool) -> *mut xmlChar;
    static mut xmlFree: xmlFreeFunc;
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    fn dom_compare_value(attr: *const xmlAttr, value: *const xmlChar) -> bool;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn php_dom_ns_is_html_and_document_is_html(nodep: *const xmlNode) -> bool;
}
pub type xmlChar = ::core::ffi::c_uchar;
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
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed_15 = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed_15 = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed_15 = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed_15 = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed_15 = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed_15 = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed_15 = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed_15 = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed_15 = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed_15 = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed_15 = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed_15 = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed_15 = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed_15 = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed_15 = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed_15 = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed_15 = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed_15 = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed_15 = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed_15 = 1;
pub const LXB_STATUS_OK: C2RustUnnamed_15 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_memory {
    pub objs: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub tree: *mut lexbor_mraw_t,
    pub ref_count: size_t,
}
pub type lxb_css_memory_t = lxb_css_memory;
pub type lxb_css_selector_combinator_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_COMBINATOR__LAST_ENTRY: lxb_css_selector_combinator_t = 6;
pub const LXB_CSS_SELECTOR_COMBINATOR_CELL: lxb_css_selector_combinator_t = 5;
pub const LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING: lxb_css_selector_combinator_t = 4;
pub const LXB_CSS_SELECTOR_COMBINATOR_SIBLING: lxb_css_selector_combinator_t = 3;
pub const LXB_CSS_SELECTOR_COMBINATOR_CHILD: lxb_css_selector_combinator_t = 2;
pub const LXB_CSS_SELECTOR_COMBINATOR_CLOSE: lxb_css_selector_combinator_t = 1;
pub const LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT: lxb_css_selector_combinator_t = 0;
pub type lxb_css_selector_t = lxb_css_selector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector {
    pub type_0: lxb_css_selector_type_t,
    pub combinator: lxb_css_selector_combinator_t,
    pub name: lexbor_str_t,
    pub ns: lexbor_str_t,
    pub u: lxb_css_selector_u,
    pub next: *mut lxb_css_selector_t,
    pub prev: *mut lxb_css_selector_t,
    pub list: *mut lxb_css_selector_list_t,
}
pub type lxb_css_selector_list_t = lxb_css_selector_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_list {
    pub first: *mut lxb_css_selector_t,
    pub last: *mut lxb_css_selector_t,
    pub parent: *mut lxb_css_selector_t,
    pub next: *mut lxb_css_selector_list_t,
    pub prev: *mut lxb_css_selector_list_t,
    pub memory: *mut lxb_css_memory_t,
    pub specificity: lxb_css_selector_specificity_t,
}
pub type lxb_css_selector_specificity_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union lxb_css_selector_u {
    pub attribute: lxb_css_selector_attribute_t,
    pub pseudo: lxb_css_selector_pseudo_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_pseudo_t {
    pub type_0: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_attribute_t {
    pub match_0: lxb_css_selector_match_t,
    pub modifier: lxb_css_selector_modifier_t,
    pub value: lexbor_str_t,
}
pub type lxb_css_selector_modifier_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MODIFIER__LAST_ENTRY: lxb_css_selector_modifier_t = 3;
pub const LXB_CSS_SELECTOR_MODIFIER_S: lxb_css_selector_modifier_t = 2;
pub const LXB_CSS_SELECTOR_MODIFIER_I: lxb_css_selector_modifier_t = 1;
pub const LXB_CSS_SELECTOR_MODIFIER_UNSET: lxb_css_selector_modifier_t = 0;
pub type lxb_css_selector_match_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MATCH__LAST_ENTRY: lxb_css_selector_match_t = 6;
pub const LXB_CSS_SELECTOR_MATCH_SUBSTRING: lxb_css_selector_match_t = 5;
pub const LXB_CSS_SELECTOR_MATCH_SUFFIX: lxb_css_selector_match_t = 4;
pub const LXB_CSS_SELECTOR_MATCH_PREFIX: lxb_css_selector_match_t = 3;
pub const LXB_CSS_SELECTOR_MATCH_DASH: lxb_css_selector_match_t = 2;
pub const LXB_CSS_SELECTOR_MATCH_INCLUDE: lxb_css_selector_match_t = 1;
pub const LXB_CSS_SELECTOR_MATCH_EQUAL: lxb_css_selector_match_t = 0;
pub type lxb_css_selector_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_TYPE__LAST_ENTRY: lxb_css_selector_type_t = 10;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT_FUNCTION: lxb_css_selector_type_t = 9;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT: lxb_css_selector_type_t = 8;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION: lxb_css_selector_type_t = 7;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS: lxb_css_selector_type_t = 6;
pub const LXB_CSS_SELECTOR_TYPE_ATTRIBUTE: lxb_css_selector_type_t = 5;
pub const LXB_CSS_SELECTOR_TYPE_CLASS: lxb_css_selector_type_t = 4;
pub const LXB_CSS_SELECTOR_TYPE_ID: lxb_css_selector_type_t = 3;
pub const LXB_CSS_SELECTOR_TYPE_ELEMENT: lxb_css_selector_type_t = 2;
pub const LXB_CSS_SELECTOR_TYPE_ANY: lxb_css_selector_type_t = 1;
pub const LXB_CSS_SELECTOR_TYPE__UNDEF: lxb_css_selector_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_anb_t {
    pub a: ::core::ffi::c_long,
    pub b: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_anb_of_t {
    pub anb: lxb_css_syntax_anb_t,
    pub of: *mut lxb_css_selector_list_t,
}
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__LAST_ENTRY: C2RustUnnamed_16 = 42;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_WARNING: C2RustUnnamed_16 = 41;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VISITED: C2RustUnnamed_16 = 40;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VALID: C2RustUnnamed_16 = 39;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_USER_INVALID: C2RustUnnamed_16 = 38;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET_WITHIN: C2RustUnnamed_16 = 37;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET: C2RustUnnamed_16 = 36;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_SCOPE: C2RustUnnamed_16 = 35;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ROOT: C2RustUnnamed_16 = 34;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_REQUIRED: C2RustUnnamed_16 = 33;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_WRITE: C2RustUnnamed_16 = 32;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_ONLY: C2RustUnnamed_16 = 31;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PLACEHOLDER_SHOWN: C2RustUnnamed_16 = 30;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PAST: C2RustUnnamed_16 = 29;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OUT_OF_RANGE: C2RustUnnamed_16 = 28;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OPTIONAL: C2RustUnnamed_16 = 27;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_OF_TYPE: C2RustUnnamed_16 = 26;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_CHILD: C2RustUnnamed_16 = 25;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LOCAL_LINK: C2RustUnnamed_16 = 24;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LINK: C2RustUnnamed_16 = 23;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_OF_TYPE: C2RustUnnamed_16 = 22;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_CHILD: C2RustUnnamed_16 = 21;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INVALID: C2RustUnnamed_16 = 20;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INDETERMINATE: C2RustUnnamed_16 = 19;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_IN_RANGE: C2RustUnnamed_16 = 18;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_HOVER: C2RustUnnamed_16 = 17;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUTURE: C2RustUnnamed_16 = 16;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FULLSCREEN: C2RustUnnamed_16 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_WITHIN: C2RustUnnamed_16 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_VISIBLE: C2RustUnnamed_16 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS: C2RustUnnamed_16 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_OF_TYPE: C2RustUnnamed_16 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_CHILD: C2RustUnnamed_16 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ENABLED: C2RustUnnamed_16 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_EMPTY: C2RustUnnamed_16 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DISABLED: C2RustUnnamed_16 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DEFAULT: C2RustUnnamed_16 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CURRENT: C2RustUnnamed_16 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CHECKED: C2RustUnnamed_16 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_BLANK: C2RustUnnamed_16 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ANY_LINK: C2RustUnnamed_16 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ACTIVE: C2RustUnnamed_16 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__UNDEF: C2RustUnnamed_16 = 0;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__LAST_ENTRY: C2RustUnnamed_17 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE: C2RustUnnamed_17 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE: C2RustUnnamed_17 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE: C2RustUnnamed_17 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL: C2RustUnnamed_17 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD: C2RustUnnamed_17 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL: C2RustUnnamed_17 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD: C2RustUnnamed_17 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT: C2RustUnnamed_17 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS: C2RustUnnamed_17 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG: C2RustUnnamed_17 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS: C2RustUnnamed_17 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS: C2RustUnnamed_17 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR: C2RustUnnamed_17 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT: C2RustUnnamed_17 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__UNDEF: C2RustUnnamed_17 = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__LAST_ENTRY: C2RustUnnamed_18 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_TARGET_TEXT: C2RustUnnamed_18 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SPELLING_ERROR: C2RustUnnamed_18 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SELECTION: C2RustUnnamed_18 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_PLACEHOLDER: C2RustUnnamed_18 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_MARKER: C2RustUnnamed_18 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_INACTIVE_SELECTION: C2RustUnnamed_18 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_GRAMMAR_ERROR: C2RustUnnamed_18 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LINE: C2RustUnnamed_18 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LETTER: C2RustUnnamed_18 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BEFORE: C2RustUnnamed_18 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BACKDROP: C2RustUnnamed_18 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_AFTER: C2RustUnnamed_18 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__UNDEF: C2RustUnnamed_18 = 0;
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
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNode = _xmlNode;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type lxb_selectors_opt_t = ::core::ffi::c_uint;
pub const LXB_SELECTORS_OPT_QUIRKS_MODE: lxb_selectors_opt_t = 8;
pub const LXB_SELECTORS_OPT_MATCH_FIRST: lxb_selectors_opt_t = 4;
pub const LXB_SELECTORS_OPT_MATCH_ROOT: lxb_selectors_opt_t = 2;
pub const LXB_SELECTORS_OPT_DEFAULT: lxb_selectors_opt_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_selectors {
    pub state: lxb_selectors_state_cb_f,
    pub objs: *mut lexbor_dobject_t,
    pub nested: *mut lexbor_dobject_t,
    pub current: *mut lxb_selectors_nested_t,
    pub options: lxb_selectors_opt_t,
    pub status: lxb_status_t,
}
pub type lxb_selectors_nested_t = lxb_selectors_nested;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_selectors_nested {
    pub entry: *mut lxb_selectors_entry_t,
    pub return_state: lxb_selectors_state_cb_f,
    pub cb: lxb_selectors_cb_f,
    pub ctx: *mut ::core::ffi::c_void,
    pub root: *const xmlNode,
    pub parent: *mut lxb_selectors_nested_t,
    pub first: *mut lxb_selectors_entry_t,
    pub top: *mut lxb_selectors_entry_t,
    pub index: size_t,
    pub forward: bool,
}
pub type lxb_selectors_entry_t = lxb_selectors_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_selectors_entry {
    pub id: lxb_selectors_adapted_id,
    pub combinator: lxb_css_selector_combinator_t,
    pub selector: *const lxb_css_selector_t,
    pub node: *const xmlNode,
    pub next: *mut lxb_selectors_entry_t,
    pub prev: *mut lxb_selectors_entry_t,
    pub following: *mut lxb_selectors_entry_t,
    pub nested: *mut lxb_selectors_nested_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_selectors_adapted_id {
    pub name: *const xmlChar,
    pub attr_case_insensitive: bool,
}
pub type lxb_selectors_cb_f = Option<
    unsafe extern "C" fn(
        *const xmlNode,
        lxb_css_selector_specificity_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_selectors_state_cb_f = Option<
    unsafe extern "C" fn(
        *mut lxb_selectors_t,
        *mut lxb_selectors_entry_t,
    ) -> *mut lxb_selectors_entry_t,
>;
pub type lxb_selectors_t = lxb_selectors;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_lxb_str_wrapper {
    pub str_0: lexbor_str_t,
    pub should_free: bool,
}
pub type dom_exception_code = ::core::ffi::c_uint;
pub const VALIDATION_ERR: dom_exception_code = 16;
pub const INVALID_ACCESS_ERR: dom_exception_code = 15;
pub const NAMESPACE_ERR: dom_exception_code = 14;
pub const INVALID_MODIFICATION_ERR: dom_exception_code = 13;
pub const SYNTAX_ERR: dom_exception_code = 12;
pub const INVALID_STATE_ERR: dom_exception_code = 11;
pub const INUSE_ATTRIBUTE_ERR: dom_exception_code = 10;
pub const NOT_SUPPORTED_ERR: dom_exception_code = 9;
pub const NOT_FOUND_ERR: dom_exception_code = 8;
pub const NO_MODIFICATION_ALLOWED_ERR: dom_exception_code = 7;
pub const NO_DATA_ALLOWED_ERR: dom_exception_code = 6;
pub const INVALID_CHARACTER_ERR: dom_exception_code = 5;
pub const WRONG_DOCUMENT_ERR: dom_exception_code = 4;
pub const HIERARCHY_REQUEST_ERR: dom_exception_code = 3;
pub const DOMSTRING_SIZE_ERR: dom_exception_code = 2;
pub const INDEX_SIZE_ERR: dom_exception_code = 1;
pub const PHP_ERR: dom_exception_code = 0;
static mut checkbox_length: size_t = 0;
static mut radio_length: size_t = 0;
unsafe extern "C" fn dom_lxb_str_wrapper_release(mut wrapper: *mut dom_lxb_str_wrapper) {
    if (*wrapper).should_free {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*wrapper).str_0.data as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn lxb_selectors_str_cmp_loright(
    mut lhs: *const ::core::ffi::c_char,
    mut rhs: *const ::core::ffi::c_char,
) -> bool {
    loop {
        if *rhs as ::core::ffi::c_int
            != zend_tolower_map[*lhs as ::core::ffi::c_uchar as usize]
                as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        if *lhs == 0 {
            return true_0 != 0;
        }
        rhs = rhs.offset(1);
        lhs = lhs.offset(1);
    };
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_cmp_html_name_lit(
    mut node: *const xmlNode,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    return strcmp((*node).name as *const ::core::ffi::c_char, name)
        == 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_cmp_ns(
    mut a: *const xmlNode,
    mut b: *const xmlNode,
) -> bool {
    return (*a).ns == (*b).ns
        || php_zend_type_core::ptr_is_present((*a).ns.is_null()) && php_zend_type_core::ptr_is_present((*b).ns.is_null())
            && xmlStrEqual((*(*a).ns).href, (*(*b).ns).href) != 0;
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_cmp_local_name_id(
    mut node: *const xmlNode,
    mut id: *const lxb_selectors_adapted_id,
) -> bool {
    if php_dom_ns_is_html_and_document_is_html(node) {
        return lxb_selectors_str_cmp_loright(
            (*id).name as *const ::core::ffi::c_char,
            (*node).name as *const ::core::ffi::c_char,
        )
    } else {
        return strcmp(
            (*node).name as *const ::core::ffi::c_char,
            (*id).name as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    };
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_attr(
    mut node: *const xmlNode,
    mut name: *const lxb_char_t,
) -> *const xmlAttr {
    let mut attr: *const xmlAttr = ::core::ptr::null::<xmlAttr>();
    if php_dom_ns_is_html_and_document_is_html(node) {
        let mut cur: *const xmlAttr = (*node).properties;
        while php_zend_type_core::ptr_is_present(cur.is_null()) {
            if lxb_selectors_str_cmp_loright(
                name as *const ::core::ffi::c_char,
                (*cur).name as *const ::core::ffi::c_char,
            ) {
                attr = cur;
                break;
            } else {
                cur = (*cur).next;
            }
        }
    } else {
        attr = xmlHasProp(node, name as *const xmlChar) as *const xmlAttr;
    }
    if php_zend_type_core::ptr_is_present(attr.is_null()) && php_zend_type_core::ptr_is_present((*attr).ns.is_null()) {
        return ::core::ptr::null::<xmlAttr>();
    }
    return attr;
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_has_attr(
    mut node: *const xmlNode,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    return !lxb_selectors_adapted_attr(node, name as *const lxb_char_t).is_null();
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_attr_value(
    mut attr: *const xmlAttr,
) -> dom_lxb_str_wrapper {
    let mut ret: dom_lxb_str_wrapper = dom_lxb_str_wrapper {
        str_0: lexbor_str_t {
            data: ::core::ptr::null_mut::<lxb_char_t>(),
            length: 0,
        },
        should_free: false,
    };
    ret.str_0.data = php_libxml_attr_value(attr, &raw mut ret.should_free)
        as *mut lxb_char_t;
    ret.str_0.length = strlen(ret.str_0.data as *const ::core::ffi::c_char);
    return ret;
}
unsafe extern "C" fn lxb_selectors_attrib_name_cmp(
    mut selector: *const lxb_css_selector_t,
    mut name: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return (*selector).name.length == len
        && lexbor_str_data_nlocmp_right(
            name as *const lxb_char_t,
            (*selector).name.data,
            len,
        ) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn lxb_selectors_is_lowercased_html_attrib_name(
    mut selector: *const lxb_css_selector_t,
) -> bool {
    return lxb_selectors_attrib_name_cmp(
        selector,
        b"accept\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"accept-charset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"align\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"alink\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"axis\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"bgcolor\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"charset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"checked\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"clear\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"codetype\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"color\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"compact\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"declare\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"defer\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"dir\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"direction\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"enctype\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"face\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"frame\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"hreflang\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"http-equiv\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"lang\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"language\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"link\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"media\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"method\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"multiple\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"nohref\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"noresize\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"noshade\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"nowrap\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"readonly\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"rel\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"rev\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"rules\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"scope\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"scrolling\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"selected\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"shape\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"target\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"text\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"type\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"valign\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"valuetype\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || lxb_selectors_attrib_name_cmp(
            selector,
            b"vlink\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn lxb_selectors_adapted_set_entry_id_ex(
    mut entry: *mut lxb_selectors_entry_t,
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
) {
    (*entry).id.attr_case_insensitive = lxb_selectors_is_lowercased_html_attrib_name(
        selector,
    );
    (*entry).id.name = (*selector).name.data;
}
#[inline(always)]
unsafe extern "C" fn lxb_selectors_adapted_set_entry_id(
    mut entry: *mut lxb_selectors_entry_t,
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
) {
    if php_zend_type_core::ptr_is_absent((*entry).id.name.is_null()) {
        lxb_selectors_adapted_set_entry_id_ex(entry, selector, node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_init(
    mut selectors: *mut lxb_selectors_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    (*selectors).objs = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*selectors).objs,
        128 as size_t,
        ::core::mem::size_of::<lxb_selectors_entry_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*selectors).nested = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*selectors).nested,
        64 as size_t,
        ::core::mem::size_of::<lxb_selectors_nested_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*selectors).options = LXB_SELECTORS_OPT_DEFAULT;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_clean(mut selectors: *mut lxb_selectors_t) {
    lexbor_dobject_clean((*selectors).objs);
    lexbor_dobject_clean((*selectors).nested);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_destroy(mut selectors: *mut lxb_selectors_t) {
    (*selectors).objs = lexbor_dobject_destroy((*selectors).objs, true_0 != 0);
    (*selectors).nested = lexbor_dobject_destroy((*selectors).nested, true_0 != 0);
}
unsafe extern "C" fn lxb_selectors_state_entry_create(
    mut selectors: *mut lxb_selectors_t,
    mut selector: *const lxb_css_selector_t,
    mut root: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *mut lxb_selectors_entry_t {
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut combinator: lxb_css_selector_combinator_t = LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT;
    combinator = (*selector).combinator;
    loop {
        selector = (*selector).prev;
        entry = lexbor_dobject_calloc((*selectors).objs) as *mut lxb_selectors_entry_t;
        (*entry).combinator = (*selector).combinator;
        (*entry).selector = selector;
        (*entry).node = node;
        if php_zend_type_core::ptr_is_present((*root).prev.is_null()) {
            (*(*root).prev).next = entry;
            (*entry).prev = (*root).prev;
        }
        (*entry).next = root;
        (*root).prev = entry;
        if !((*selector).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present((*selector).prev.is_null()))
        {
            break;
        }
    }
    (*entry).combinator = combinator;
    return entry;
}
unsafe extern "C" fn lxb_selectors_state_entry_create_forward(
    mut selectors: *mut lxb_selectors_t,
    mut selector: *const lxb_css_selector_t,
    mut root: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *mut lxb_selectors_entry_t {
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    selector = (*selector).next;
    entry = lexbor_dobject_calloc((*selectors).objs) as *mut lxb_selectors_entry_t;
    (*entry).combinator = (*selector).combinator;
    (*entry).selector = selector;
    (*entry).node = node;
    (*entry).prev = root;
    (*root).next = entry;
    return entry;
}
unsafe extern "C" fn lxb_selectors_entry_make_first(
    mut selectors: *mut lxb_selectors_t,
    mut selector: *mut lxb_css_selector_t,
) -> *mut lxb_selectors_entry_t {
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut prev: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    prev = ::core::ptr::null_mut::<lxb_selectors_entry_t>();
    loop {
        entry = lexbor_dobject_calloc((*selectors).objs) as *mut lxb_selectors_entry_t;
        (*entry).selector = selector;
        (*entry).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
        if php_zend_type_core::ptr_is_present(prev.is_null()) {
            (*prev).next = entry;
            (*entry).prev = prev;
        }
        if (*selector).combinator as ::core::ffi::c_uint
            != LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint || php_zend_type_core::ptr_is_absent((*selector).prev.is_null())
        {
            break;
        }
        prev = entry;
        selector = (*selector).prev;
    }
    return entry;
}
#[inline]
unsafe extern "C" fn lxb_selectors_descendant(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    node = (*node).parent;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero(lxb_selectors_match(selectors, entry, node) as ::core::ffi::c_int)
        {
            return node;
        }
        node = (*node).parent;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_descendant_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    let mut root: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut current: *mut lxb_selectors_nested_t = (*selectors).current;
    if php_zend_type_core::ptr_is_present((*entry).prev.is_null()) {
        root = (*(*entry).prev).node;
    } else {
        root = (*current).root;
    }
    let mut current_block_13: u64;
    's_28: loop {
        if php_zend_type_core::ptr_is_present((*node).children.is_null()) {
            node = (*node).children;
            current_block_13 = 12800627514080957624;
        } else {
            current_block_13 = 8682907066667999103;
        }
        loop {
            match current_block_13 {
                12800627514080957624 => {
                    if !((*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_ELEMENT_NODE as ::core::ffi::c_int)
                    {
                        current_block_13 = 8682907066667999103;
                    } else {
                        break;
                    }
                }
                _ => {
                    while node != root && php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
                        node = (*node).parent;
                    }
                    if node == root {
                        break 's_28;
                    }
                    node = (*node).next;
                    current_block_13 = 12800627514080957624;
                }
            }
        }
        if lxb_selectors_match(selectors, entry, node) {
            return node;
        }
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            break;
        }
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_close(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    if lxb_selectors_match(selectors, entry, node) {
        return node;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_close_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    if lxb_selectors_match(selectors, entry, node) {
        return node;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_child(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut root: *const xmlNode,
) -> *const xmlNode {
    root = (*root).parent;
    if php_zend_type_core::ptr_is_present(root.is_null())
        && (*root).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
        && php_zend_type_core::value_is_nonzero(lxb_selectors_match(selectors, entry, root) as ::core::ffi::c_int)
    {
        return root;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_child_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut root: *const xmlNode,
) -> *const xmlNode {
    if php_zend_type_core::ptr_is_present((*entry).prev.is_null()) {
        if (*(*entry).prev).node == root {
            root = (*root).children;
        } else {
            root = (*root).next;
        }
    } else if (*(*selectors).current).root == root {
        root = (*root).children;
    } else {
        root = (*root).next;
    }
    while php_zend_type_core::ptr_is_present(root.is_null()) {
        if (*root).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero(lxb_selectors_match(selectors, entry, root) as ::core::ffi::c_int)
        {
            return root;
        }
        root = (*root).next;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_sibling(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    node = (*node).prev;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
        {
            if lxb_selectors_match(selectors, entry, node) {
                return node;
            }
            return ::core::ptr::null::<xmlNode>();
        }
        node = (*node).prev;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_sibling_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    node = (*node).next;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
        {
            if lxb_selectors_match(selectors, entry, node) {
                return node;
            }
            return ::core::ptr::null::<xmlNode>();
        }
        node = (*node).next;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_following(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    node = (*node).prev;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero(lxb_selectors_match(selectors, entry, node) as ::core::ffi::c_int)
        {
            return node;
        }
        node = (*node).prev;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_following_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    node = (*node).next;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero(lxb_selectors_match(selectors, entry, node) as ::core::ffi::c_int)
        {
            return node;
        }
        node = (*node).next;
    }
    return ::core::ptr::null::<xmlNode>();
}
#[inline]
unsafe extern "C" fn lxb_selectors_switch_to_found_check(
    mut selectors: *mut lxb_selectors_t,
    mut current: *mut lxb_selectors_nested_t,
) {
    if (*current).forward {
        (*selectors).state = Some(
            lxb_selectors_state_found_check_forward
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    } else {
        (*selectors).state = Some(
            lxb_selectors_state_found_check
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    };
}
#[inline]
unsafe extern "C" fn lxb_selectors_switch_to_not_found(
    mut selectors: *mut lxb_selectors_t,
    mut current: *mut lxb_selectors_nested_t,
) {
    if (*current).forward {
        (*selectors).state = Some(
            lxb_selectors_state_not_found_forward
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    } else {
        (*selectors).state = Some(
            lxb_selectors_state_not_found
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_find(
    mut selectors: *mut lxb_selectors_t,
    mut root: *const xmlNode,
    mut list: *const lxb_css_selector_list_t,
    mut cb: lxb_selectors_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut nested: lxb_selectors_nested_t = lxb_selectors_nested {
        entry: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        return_state: None,
        cb: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        root: ::core::ptr::null::<xmlNode>(),
        parent: ::core::ptr::null_mut::<lxb_selectors_nested_t>(),
        first: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        top: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        index: 0,
        forward: false,
    };
    entry = lxb_selectors_entry_make_first(selectors, (*list).last);
    nested.parent = ::core::ptr::null_mut::<lxb_selectors_nested_t>();
    nested.entry = entry;
    nested.first = entry;
    nested.top = entry;
    nested.cb = cb;
    nested.ctx = ctx;
    nested.forward = false_0 != 0;
    (*selectors).current = &raw mut nested;
    (*selectors).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    return lxb_selectors_tree(selectors, root);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_match_node(
    mut selectors: *mut lxb_selectors_t,
    mut node: *const xmlNode,
    mut list: *const lxb_css_selector_list_t,
    mut cb: lxb_selectors_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut nested: lxb_selectors_nested_t = lxb_selectors_nested {
        entry: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        return_state: None,
        cb: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        root: ::core::ptr::null::<xmlNode>(),
        parent: ::core::ptr::null_mut::<lxb_selectors_nested_t>(),
        first: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        top: ::core::ptr::null_mut::<lxb_selectors_entry_t>(),
        index: 0,
        forward: false,
    };
    if !((*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
        == XML_ELEMENT_NODE as ::core::ffi::c_int)
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    entry = lxb_selectors_entry_make_first(selectors, (*list).last);
    nested.parent = ::core::ptr::null_mut::<lxb_selectors_nested_t>();
    nested.entry = entry;
    nested.first = entry;
    nested.top = entry;
    nested.cb = cb;
    nested.ctx = ctx;
    nested.forward = false_0 != 0;
    (*selectors).current = &raw mut nested;
    (*selectors).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    status = lxb_selectors_run(selectors, node);
    lxb_selectors_clean(selectors);
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_selectors_find_reverse(
    mut selectors: *mut lxb_selectors_t,
    mut root: *const xmlNode,
    mut list: *const lxb_css_selector_list_t,
    mut cb: lxb_selectors_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_selectors_find(selectors, root, list, cb, ctx);
}
unsafe extern "C" fn lxb_selectors_tree(
    mut selectors: *mut lxb_selectors_t,
    mut root: *const xmlNode,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    node = (*root).children;
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        loop {
            if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                == XML_ELEMENT_NODE as ::core::ffi::c_int
            {
                status = lxb_selectors_run(selectors, node);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
                        break;
                    }
                    lxb_selectors_clean(selectors);
                    return status;
                } else if php_zend_type_core::ptr_is_present((*node).children.is_null()) {
                    node = (*node).children;
                    continue;
                }
            }
            while node != root && php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
                node = (*node).parent;
            }
            if node == root {
                break;
            }
            node = (*node).next;
        }
    }
    lxb_selectors_clean(selectors);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_selectors_run(
    mut selectors: *mut lxb_selectors_t,
    mut node: *const xmlNode,
) -> lxb_status_t {
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut current: *mut lxb_selectors_nested_t = (*selectors).current;
    entry = (*current).entry;
    (*entry).node = node;
    (*current).root = node;
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    loop {
        entry = (*selectors).state.expect("non-null function pointer")(selectors, entry);
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            break;
        }
    }
    (*current).first = (*current).top;
    (*current).entry = (*current).top;
    return (*selectors).status;
}
unsafe extern "C" fn lxb_selectors_state_find(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    (*selectors).state = Some(
        lxb_selectors_state_found_check
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    match (*entry).combinator as ::core::ffi::c_uint {
        0 => {
            node = lxb_selectors_descendant(selectors, entry, (*entry).node);
        }
        1 => {
            node = lxb_selectors_close(selectors, entry, (*entry).node);
        }
        2 => {
            node = lxb_selectors_child(selectors, entry, (*entry).node);
        }
        3 => {
            node = lxb_selectors_sibling(selectors, entry, (*entry).node);
        }
        4 => {
            node = lxb_selectors_following(selectors, entry, (*entry).node);
        }
        5 | _ => {
            (*selectors).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            return ::core::ptr::null_mut::<lxb_selectors_entry_t>();
        }
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*selectors).state = Some(
            lxb_selectors_state_not_found
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    } else {
        (*(*(*selectors).current).entry).node = node;
    }
    return (*(*selectors).current).entry;
}
unsafe extern "C" fn lxb_selectors_state_find_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    (*selectors).state = Some(
        lxb_selectors_state_found_check_forward
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    match (*entry).combinator as ::core::ffi::c_uint {
        0 => {
            node = lxb_selectors_descendant_forward(selectors, entry, (*entry).node);
        }
        1 => {
            node = lxb_selectors_close_forward(selectors, entry, (*entry).node);
        }
        2 => {
            node = lxb_selectors_child_forward(selectors, entry, (*entry).node);
        }
        3 => {
            node = lxb_selectors_sibling_forward(selectors, entry, (*entry).node);
        }
        4 => {
            node = lxb_selectors_following_forward(selectors, entry, (*entry).node);
        }
        5 | _ => {
            (*selectors).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            return ::core::ptr::null_mut::<lxb_selectors_entry_t>();
        }
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        loop {
            loop {
                if php_zend_type_core::ptr_is_absent((*entry).prev.is_null()) {
                    return lxb_selectors_next_list_forward(selectors, entry);
                }
                entry = (*entry).prev;
                if !((*entry).combinator as ::core::ffi::c_uint
                    == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                        as ::core::ffi::c_uint)
                {
                    break;
                }
            }
            if !((*entry).combinator as ::core::ffi::c_uint
                == LXB_CSS_SELECTOR_COMBINATOR_SIBLING as ::core::ffi::c_int
                    as ::core::ffi::c_uint)
            {
                break;
            }
        }
        (*(*selectors).current).entry = entry;
        (*selectors).state = Some(
            lxb_selectors_state_find_forward
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
    } else {
        (*(*(*selectors).current).entry).node = node;
    }
    return (*(*selectors).current).entry;
}
#[inline]
unsafe extern "C" fn lxb_selectors_done(
    mut selectors: *mut lxb_selectors_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = (*selectors).current;
    if php_zend_type_core::ptr_is_absent((*current).parent.is_null()) {
        return ::core::ptr::null_mut::<lxb_selectors_entry_t>();
    }
    (*selectors).current = (*current).parent;
    return (*(*selectors).current).entry;
}
#[inline]
unsafe extern "C" fn lxb_selectors_exit(
    mut selectors: *mut lxb_selectors_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = (*selectors).current;
    if php_zend_type_core::ptr_is_absent((*current).parent.is_null()) {
        return ::core::ptr::null_mut::<lxb_selectors_entry_t>();
    }
    (*selectors).state = (*current).return_state;
    return (*current).entry;
}
unsafe extern "C" fn lxb_selectors_state_found_check(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut prev: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    current = (*selectors).current;
    entry = (*current).entry;
    node = (*entry).node;
    if php_zend_type_core::ptr_is_absent((*entry).prev.is_null()) {
        selector = (*entry).selector;
        while (*selector).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present((*selector).prev.is_null())
        {
            selector = (*selector).prev;
        }
        if php_zend_type_core::ptr_is_absent((*selector).prev.is_null()) {
            return lxb_selectors_state_found(selectors, entry);
        }
        prev = lxb_selectors_state_entry_create(selectors, selector, entry, node);
        (*current).entry = prev;
        (*selectors).state = Some(
            lxb_selectors_state_find
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
        return prev;
    }
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    (*current).entry = (*entry).prev;
    (*(*entry).prev).node = node;
    return (*entry).prev;
}
unsafe extern "C" fn lxb_selectors_state_found_check_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut next: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    current = (*selectors).current;
    entry = (*current).entry;
    node = (*entry).node;
    if php_zend_type_core::ptr_is_absent((*entry).next.is_null()) {
        selector = (*entry).selector;
        if php_zend_type_core::ptr_is_absent((*selector).next.is_null()) {
            return lxb_selectors_state_found_forward(selectors, entry);
        }
        next = lxb_selectors_state_entry_create_forward(
            selectors,
            selector,
            entry,
            node,
        );
        (*current).entry = next;
        (*selectors).state = Some(
            lxb_selectors_state_find_forward
                as unsafe extern "C" fn(
                    *mut lxb_selectors_t,
                    *mut lxb_selectors_entry_t,
                ) -> *mut lxb_selectors_entry_t,
        ) as lxb_selectors_state_cb_f;
        return next;
    }
    (*selectors).state = Some(
        lxb_selectors_state_find_forward
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    (*current).entry = (*entry).next;
    (*(*entry).next).node = node;
    return (*entry).next;
}
unsafe extern "C" fn lxb_selectors_state_found(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    current = (*selectors).current;
    selector = (*(*current).entry).selector;
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    (*selectors).status = (*current)
        .cb
        .expect(
            "non-null function pointer",
        )((*current).root, (*(*selector).list).specificity, (*current).ctx);
    if (*selectors).options as ::core::ffi::c_uint
        & LXB_SELECTORS_OPT_MATCH_FIRST as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_absent((*current).parent.is_null())
    {
        if (*selectors).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            entry = (*(*selectors).current).first;
            return lxb_selectors_next_list(selectors, entry);
        }
    }
    return lxb_selectors_done(selectors);
}
unsafe extern "C" fn lxb_selectors_state_found_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    current = (*selectors).current;
    selector = (*(*current).entry).selector;
    (*selectors).state = Some(
        lxb_selectors_state_find_forward
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    (*selectors).status = (*current)
        .cb
        .expect(
            "non-null function pointer",
        )((*current).root, (*(*selector).list).specificity, (*current).ctx);
    if (*selectors).options as ::core::ffi::c_uint
        & LXB_SELECTORS_OPT_MATCH_FIRST as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_absent((*current).parent.is_null())
    {
        if (*selectors).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            entry = (*(*selectors).current).first;
            return lxb_selectors_next_list_forward(selectors, entry);
        }
    }
    return lxb_selectors_done(selectors);
}
unsafe extern "C" fn lxb_selectors_state_not_found(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    current = (*selectors).current;
    entry = (*current).entry;
    '_try_next: loop {
        if php_zend_type_core::ptr_is_absent((*entry).next.is_null()) {
            return lxb_selectors_next_list(selectors, entry);
        }
        entry = (*entry).next;
        while (*entry).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_absent((*entry).next.is_null()) {
                continue '_try_next;
            }
            entry = (*entry).next;
        }
        match (*entry).combinator as ::core::ffi::c_uint {
            3 | 2 | 1 => {}
            _ => {
                break;
            }
        }
    }
    (*current).entry = entry;
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return entry;
}
unsafe extern "C" fn lxb_selectors_state_not_found_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    '_try_next: loop {
        if php_zend_type_core::ptr_is_absent((*entry).prev.is_null()) {
            return lxb_selectors_next_list_forward(selectors, entry);
        }
        while (*entry).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_absent((*entry).prev.is_null()) {
                continue '_try_next;
            }
            entry = (*entry).prev;
        }
        if !((*entry).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_SIBLING as ::core::ffi::c_int
                as ::core::ffi::c_uint)
        {
            break;
        }
        if php_zend_type_core::ptr_is_present((*entry).prev.is_null()) {
            entry = (*entry).prev;
        }
    }
    (*(*selectors).current).entry = entry;
    (*selectors).state = Some(
        lxb_selectors_state_find_forward
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return entry;
}
unsafe extern "C" fn lxb_selectors_next_list(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    if (*(*(*entry).selector).list).next.is_null() {
        return lxb_selectors_exit(selectors);
    }
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return lxb_selectors_make_following(selectors, entry);
}
unsafe extern "C" fn lxb_selectors_next_list_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    if (*(*(*entry).selector).list).next.is_null() {
        return lxb_selectors_exit(selectors);
    }
    (*selectors).state = Some(
        lxb_selectors_state_find_forward
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return lxb_selectors_make_following_forward(selectors, entry);
}
unsafe extern "C" fn lxb_selectors_make_following(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut next: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    selector = (*entry).selector;
    current = (*selectors).current;
    if php_zend_type_core::ptr_is_present((*entry).following.is_null()) {
        (*(*entry).following).node = (*current).root;
        (*current).first = (*entry).following;
        (*current).entry = (*entry).following;
        return (*entry).following;
    }
    next = lxb_selectors_entry_make_first(selectors, (*(*(*selector).list).next).last);
    (*next).node = (*current).root;
    (*entry).following = next;
    (*current).first = next;
    (*current).entry = next;
    return next;
}
unsafe extern "C" fn lxb_selectors_make_following_forward(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut next: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut selector: *const lxb_css_selector_t = ::core::ptr::null::<
        lxb_css_selector_t,
    >();
    selector = (*entry).selector;
    current = (*selectors).current;
    if php_zend_type_core::ptr_is_present((*entry).following.is_null()) {
        (*(*entry).following).node = (*current).root;
        (*current).first = (*entry).following;
        (*current).entry = (*entry).following;
        return (*entry).following;
    }
    next = lexbor_dobject_calloc((*selectors).objs) as *mut lxb_selectors_entry_t;
    (*next).selector = (*(*(*selector).list).next).first;
    (*next).node = (*current).root;
    (*next).combinator = (*(*next).selector).combinator;
    (*entry).following = next;
    (*current).first = next;
    (*current).entry = next;
    return next;
}
unsafe extern "C" fn lxb_selectors_state_after_find(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    (*selectors).current = (*(*selectors).current).parent;
    lxb_selectors_switch_to_not_found(selectors, (*selectors).current);
    return (*(*selectors).current).entry;
}
unsafe extern "C" fn lxb_selectors_state_after_not(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    (*selectors).current = (*(*selectors).current).parent;
    lxb_selectors_switch_to_found_check(selectors, (*selectors).current);
    return (*(*selectors).current).entry;
}
#[inline]
unsafe extern "C" fn lxb_selectors_state_nth_child_node(
    mut pseudo: *const lxb_css_selector_pseudo_t,
    mut node: *const xmlNode,
) -> *const xmlNode {
    if (*pseudo).type_0
        == LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        node = (*node).prev;
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                == XML_ELEMENT_NODE as ::core::ffi::c_int
            {
                break;
            }
            node = (*node).prev;
        }
    } else {
        node = (*node).next;
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                == XML_ELEMENT_NODE as ::core::ffi::c_int
            {
                break;
            }
            node = (*node).next;
        }
    }
    return node;
}
#[inline]
unsafe extern "C" fn lxb_selectors_state_nth_child_done(
    mut selectors: *mut lxb_selectors_t,
    mut pseudo: *const lxb_css_selector_pseudo_t,
    mut index: size_t,
) -> *mut lxb_selectors_entry_t {
    if lxb_selectors_anb_calc(
        (*pseudo).data as *const lxb_css_selector_anb_of_t,
        index,
    ) {
        lxb_selectors_switch_to_found_check(selectors, (*selectors).current);
    } else {
        lxb_selectors_switch_to_not_found(selectors, (*selectors).current);
    }
    return (*(*selectors).current).entry;
}
unsafe extern "C" fn lxb_selectors_state_after_nth_child(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut pseudo: *const lxb_css_selector_pseudo_t = ::core::ptr::null::<
        lxb_css_selector_pseudo_t,
    >();
    current = (*selectors).current;
    if php_zend_type_core::value_is_zero((*current).index) {
        (*selectors).current = (*(*selectors).current).parent;
        lxb_selectors_switch_to_not_found(selectors, (*selectors).current);
        return (*(*selectors).current).entry;
    }
    pseudo = &raw const (*(*(*(*current).parent).entry).selector).u.pseudo;
    node = lxb_selectors_state_nth_child_node(pseudo, (*current).root);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*selectors).current = (*(*selectors).current).parent;
        return lxb_selectors_state_nth_child_done(selectors, pseudo, (*current).index);
    }
    (*current).root = node;
    (*(*current).entry).node = node;
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return entry;
}
unsafe extern "C" fn lxb_selectors_state_nth_child_found(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
) -> *mut lxb_selectors_entry_t {
    let mut node: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut pseudo: *const lxb_css_selector_pseudo_t = ::core::ptr::null::<
        lxb_css_selector_pseudo_t,
    >();
    current = (*entry).nested;
    pseudo = &raw const (*(*entry).selector).u.pseudo;
    node = lxb_selectors_state_nth_child_node(pseudo, (*current).root);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return lxb_selectors_state_nth_child_done(selectors, pseudo, (*current).index);
    }
    (*current).root = node;
    (*(*current).entry).node = node;
    (*selectors).current = current;
    (*selectors).state = Some(
        lxb_selectors_state_find
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return (*current).entry;
}
unsafe extern "C" fn lxb_selectors_match(
    mut selectors: *mut lxb_selectors_t,
    mut entry: *mut lxb_selectors_entry_t,
    mut node: *const xmlNode,
) -> bool {
    match (*(*entry).selector).type_0 as ::core::ffi::c_uint {
        1 => return true_0 != 0,
        2 => return lxb_selectors_match_element((*entry).selector, node, entry),
        3 => {
            return lxb_selectors_match_id(
                (*entry).selector,
                node,
                (*selectors).options as ::core::ffi::c_uint & LXB_SELECTORS_OPT_QUIRKS_MODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint != 0,
            );
        }
        4 => {
            let mut dom_attr: *const xmlAttr = lxb_selectors_adapted_attr(
                node,
                b"class\0" as *const u8 as *const ::core::ffi::c_char
                    as *const lxb_char_t,
            );
            if php_zend_type_core::ptr_is_absent(dom_attr.is_null()) {
                return false_0 != 0;
            }
            let mut trg: dom_lxb_str_wrapper = lxb_selectors_adapted_attr_value(
                dom_attr,
            );
            if php_zend_type_core::value_is_zero(trg.str_0.length) {
                dom_lxb_str_wrapper_release(&raw mut trg);
                return false_0 != 0;
            }
            let mut ret: bool = lxb_selectors_match_class(
                &raw mut trg.str_0,
                &raw const (*(*entry).selector).name,
                (*selectors).options as ::core::ffi::c_uint & LXB_SELECTORS_OPT_QUIRKS_MODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint != 0,
            );
            dom_lxb_str_wrapper_release(&raw mut trg);
            return ret;
        }
        5 => return lxb_selectors_match_attribute((*entry).selector, node, entry),
        6 => return lxb_selectors_pseudo_class((*entry).selector, node),
        7 => {
            return lxb_selectors_pseudo_class_function(
                selectors,
                (*entry).selector,
                node,
            );
        }
        8 => return lxb_selectors_pseudo_element((*entry).selector, node),
        9 => return false_0 != 0,
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn lxb_selectors_match_element(
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
    mut entry: *mut lxb_selectors_entry_t,
) -> bool {
    lxb_selectors_adapted_set_entry_id(entry, selector, node);
    return lxb_selectors_adapted_cmp_local_name_id(node, &raw mut (*entry).id);
}
unsafe extern "C" fn lxb_selectors_match_id(
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
    mut quirks: bool,
) -> bool {
    let mut dom_attr: *const xmlAttr = lxb_selectors_adapted_attr(
        node,
        b"id\0" as *const u8 as *const ::core::ffi::c_char as *const lxb_char_t,
    );
    if php_zend_type_core::ptr_is_absent(dom_attr.is_null()) {
        return false_0 != 0;
    }
    let mut src: *const lexbor_str_t = &raw const (*selector).name;
    let mut trg: dom_lxb_str_wrapper = lxb_selectors_adapted_attr_value(dom_attr);
    let mut ret: bool = false_0 != 0;
    if trg.str_0.length == (*src).length {
        if quirks {
            ret = lexbor_str_data_ncasecmp(trg.str_0.data, (*src).data, (*src).length);
        } else {
            ret = lexbor_str_data_ncmp(trg.str_0.data, (*src).data, (*src).length);
        }
    }
    dom_lxb_str_wrapper_release(&raw mut trg);
    return ret;
}
unsafe extern "C" fn lxb_selectors_match_class(
    mut target: *const lexbor_str_t,
    mut src: *const lexbor_str_t,
    mut quirks: bool,
) -> bool {
    let mut chr: lxb_char_t = 0;
    if (*target).length < (*src).length {
        return false_0 != 0;
    }
    let mut is_it: bool = false_0 != 0;
    let mut data: *const lxb_char_t = (*target).data;
    let mut pos: *const lxb_char_t = data;
    let mut end: *const lxb_char_t = data.offset((*target).length as isize);
    while data < end {
        chr = *data;
        if chr as ::core::ffi::c_int == ' ' as i32
            || chr as ::core::ffi::c_int == '\t' as i32
            || chr as ::core::ffi::c_int == '\n' as i32
            || chr as ::core::ffi::c_int == '\u{c}' as i32
            || chr as ::core::ffi::c_int == '\r' as i32
        {
            if data.offset_from(pos) as ::core::ffi::c_long as size_t == (*src).length {
                if quirks {
                    is_it = lexbor_str_data_ncasecmp(pos, (*src).data, (*src).length);
                } else {
                    is_it = lexbor_str_data_ncmp(pos, (*src).data, (*src).length);
                }
                if is_it {
                    return true_0 != 0;
                }
            }
            if (end.offset_from(data) as ::core::ffi::c_long as size_t) < (*src).length {
                return false_0 != 0;
            }
            pos = data.offset(1 as ::core::ffi::c_int as isize);
        }
        data = data.offset(1);
    }
    if end.offset_from(pos) as ::core::ffi::c_long as size_t == (*src).length
        && php_zend_type_core::value_is_nonzero((*src).length)
    {
        if quirks {
            is_it = lexbor_str_data_ncasecmp(pos, (*src).data, (*src).length);
        } else {
            is_it = lexbor_str_data_ncmp(pos, (*src).data, (*src).length);
        }
    }
    return is_it;
}
unsafe extern "C" fn lxb_selectors_match_attribute_value(
    mut attr: *const lxb_css_selector_attribute_t,
    mut force_modifier_i: bool,
    mut trg: *const lexbor_str_t,
    mut src: *const lexbor_str_t,
) -> bool {
    let mut res: bool = false;
    let mut ins: bool = (*attr).modifier as ::core::ffi::c_uint
        == LXB_CSS_SELECTOR_MODIFIER_I as ::core::ffi::c_int as ::core::ffi::c_uint
        || php_zend_type_core::value_is_nonzero(force_modifier_i as ::core::ffi::c_int);
    match (*attr).match_0 as ::core::ffi::c_uint {
        0 => {
            if (*trg).length == (*src).length {
                if ins {
                    return lexbor_str_data_ncasecmp(
                        (*trg).data,
                        (*src).data,
                        (*src).length,
                    );
                }
                return lexbor_str_data_ncmp((*trg).data, (*src).data, (*src).length);
            }
            return false_0 != 0;
        }
        1 => return lxb_selectors_match_class(trg, src, ins),
        2 => {
            if (*trg).length == (*src).length {
                if ins {
                    return lexbor_str_data_ncasecmp(
                        (*trg).data,
                        (*src).data,
                        (*src).length,
                    );
                }
                return lexbor_str_data_ncmp((*trg).data, (*src).data, (*src).length);
            }
            if (*trg).length > (*src).length {
                if ins {
                    res = lexbor_str_data_ncasecmp(
                        (*trg).data,
                        (*src).data,
                        (*src).length,
                    );
                } else {
                    res = lexbor_str_data_ncmp((*trg).data, (*src).data, (*src).length);
                }
                if php_zend_type_core::value_is_nonzero(res as ::core::ffi::c_int)
                    && *(*trg).data.offset((*src).length as isize) as ::core::ffi::c_int
                        == '-' as i32
                {
                    return true_0 != 0;
                }
            }
            return false_0 != 0;
        }
        3 => {
            if php_zend_type_core::value_is_nonzero((*src).length) && (*trg).length >= (*src).length {
                if ins {
                    return lexbor_str_data_ncasecmp(
                        (*trg).data,
                        (*src).data,
                        (*src).length,
                    );
                }
                return lexbor_str_data_ncmp((*trg).data, (*src).data, (*src).length);
            }
            return false_0 != 0;
        }
        4 => {
            if php_zend_type_core::value_is_nonzero((*src).length) && (*trg).length >= (*src).length {
                let mut dif: size_t = (*trg).length.wrapping_sub((*src).length);
                if ins {
                    return lexbor_str_data_ncasecmp(
                        (*trg).data.offset(dif as isize),
                        (*src).data,
                        (*src).length,
                    );
                }
                return lexbor_str_data_ncmp(
                    (*trg).data.offset(dif as isize),
                    (*src).data,
                    (*src).length,
                );
            }
            return false_0 != 0;
        }
        5 => {
            if php_zend_type_core::value_is_zero((*src).length) {
                return false_0 != 0;
            }
            if ins {
                return lexbor_str_data_ncasecmp_contain(
                    (*trg).data,
                    (*trg).length,
                    (*src).data,
                    (*src).length,
                );
            }
            return lexbor_str_data_ncmp_contain(
                (*trg).data,
                (*trg).length,
                (*src).data,
                (*src).length,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn lxb_selectors_match_attribute(
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
    mut entry: *mut lxb_selectors_entry_t,
) -> bool {
    let mut attr: *const lxb_css_selector_attribute_t = &raw const (*selector)
        .u
        .attribute;
    lxb_selectors_adapted_set_entry_id(entry, selector, node);
    let mut dom_attr: *const xmlAttr = lxb_selectors_adapted_attr(
        node,
        (*entry).id.name as *const lxb_char_t,
    );
    if php_zend_type_core::ptr_is_absent(dom_attr.is_null()) {
        return false_0 != 0;
    }
    let mut src: *const lexbor_str_t = &raw const (*attr).value;
    if php_zend_type_core::ptr_is_absent((*src).data.is_null()) {
        return true_0 != 0;
    }
    let mut trg: dom_lxb_str_wrapper = lxb_selectors_adapted_attr_value(dom_attr);
    let mut res: bool = lxb_selectors_match_attribute_value(
        attr,
        php_zend_type_core::value_is_nonzero((*entry).id.attr_case_insensitive as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(php_dom_ns_is_html_and_document_is_html(node) as ::core::ffi::c_int),
        &raw mut trg.str_0,
        src,
    );
    dom_lxb_str_wrapper_release(&raw mut trg);
    return res;
}
unsafe extern "C" fn lxb_selectors_pseudo_class(
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
) -> bool {
    let mut pseudo: *const lxb_css_selector_pseudo_t = &raw const (*selector).u.pseudo;
    static mut checkbox: [lxb_char_t; 9] = unsafe {
        ::core::mem::transmute::<[u8; 9], [lxb_char_t; 9]>(*b"checkbox\0")
    };
    static mut radio: [lxb_char_t; 6] = unsafe {
        ::core::mem::transmute::<[u8; 6], [lxb_char_t; 6]>(*b"radio\0")
    };
    match (*pseudo).type_0 {
        1 => return false_0 != 0,
        2 => {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && (lxb_selectors_cmp_html_name_lit(
                    node,
                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"area\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0)
            {
                return lxb_selectors_adapted_has_attr(
                    node,
                    b"href\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return false_0 != 0;
        }
        3 => {
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                php_dom_throw_error_with_message(
                    NOT_SUPPORTED_ERR,
                    b":blank selector is not implemented because CSSWG has not yet decided its semantics (https://github.com/w3c/csswg-drafts/issues/1967)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
            }
            return false_0 != 0;
        }
        4 => {
            if !php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token) {
                return false_0 != 0;
            }
            if lxb_selectors_cmp_html_name_lit(
                node,
                b"input\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                let mut dom_attr: *const xmlAttr = lxb_selectors_adapted_attr(
                    node,
                    b"type\0" as *const u8 as *const ::core::ffi::c_char
                        as *const lxb_char_t,
                );
                if php_zend_type_core::ptr_is_absent(dom_attr.is_null()) {
                    return false_0 != 0;
                }
                let mut str: dom_lxb_str_wrapper = lxb_selectors_adapted_attr_value(
                    dom_attr,
                );
                let mut res: bool = false_0 != 0;
                if str.str_0.length == 8 as size_t {
                    if lexbor_str_data_ncasecmp(
                        &raw const checkbox as *const lxb_char_t,
                        str.str_0.data,
                        checkbox_length,
                    ) {
                        res = lxb_selectors_adapted_has_attr(
                            node,
                            b"checked\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                } else if str.str_0.length == 5 as size_t {
                    if lexbor_str_data_ncasecmp(
                        &raw const radio as *const lxb_char_t,
                        str.str_0.data,
                        radio_length,
                    ) {
                        res = lxb_selectors_adapted_has_attr(
                            node,
                            b"checked\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                }
                dom_lxb_str_wrapper_release(&raw mut str);
                return res;
            } else if lxb_selectors_cmp_html_name_lit(
                node,
                b"option\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                return lxb_selectors_adapted_has_attr(
                    node,
                    b"selected\0" as *const u8 as *const ::core::ffi::c_char,
                )
            }
            return false_0 != 0;
        }
        5 | 6 => return false_0 != 0,
        7 => return lxb_selectors_pseudo_class_disabled(node),
        8 => {
            node = (*node).children;
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                if !((*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    == XML_COMMENT_NODE as ::core::ffi::c_int)
                    && !((*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_PI_NODE as ::core::ffi::c_int)
                {
                    return false_0 != 0;
                }
                node = (*node).next;
            }
            return true_0 != 0;
        }
        9 => return !lxb_selectors_pseudo_class_disabled(node),
        10 => return lxb_selectors_pseudo_class_first_child(node),
        11 => return lxb_selectors_pseudo_class_first_of_type(node),
        21 => return lxb_selectors_pseudo_class_last_child(node),
        22 => return lxb_selectors_pseudo_class_last_of_type(node),
        23 => {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && (lxb_selectors_cmp_html_name_lit(
                    node,
                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"area\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0)
            {
                return lxb_selectors_adapted_has_attr(
                    node,
                    b"href\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return false_0 != 0;
        }
        25 => {
            return lxb_selectors_pseudo_class_first_child(node) as ::core::ffi::c_int
                != 0
                && php_zend_type_core::value_is_nonzero(lxb_selectors_pseudo_class_last_child(node) as ::core::ffi::c_int);
        }
        26 => {
            return lxb_selectors_pseudo_class_first_of_type(node) as ::core::ffi::c_int
                != 0
                && lxb_selectors_pseudo_class_last_of_type(node) as ::core::ffi::c_int
                    != 0;
        }
        27 => {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && (lxb_selectors_cmp_html_name_lit(
                    node,
                    b"input\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"select\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"textarea\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0)
            {
                return !lxb_selectors_adapted_has_attr(
                    node,
                    b"required\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return false_0 != 0;
        }
        30 => {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && (lxb_selectors_cmp_html_name_lit(
                    node,
                    b"input\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"textarea\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0)
            {
                return lxb_selectors_adapted_has_attr(
                    node,
                    b"placeholder\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return false_0 != 0;
        }
        31 => return !lxb_selectors_pseudo_class_read_write(node),
        32 => return lxb_selectors_pseudo_class_read_write(node),
        33 => {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && (lxb_selectors_cmp_html_name_lit(
                    node,
                    b"input\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"select\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0
                    || lxb_selectors_cmp_html_name_lit(
                        node,
                        b"textarea\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as ::core::ffi::c_int != 0)
            {
                return lxb_selectors_adapted_has_attr(
                    node,
                    b"required\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return false_0 != 0;
        }
        34 => {
            return php_zend_type_core::ptr_is_present((*node).parent.is_null())
                && ((*(*node).parent).type_0 as ::core::ffi::c_uint
                    == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                    || (*(*node).parent).type_0 as ::core::ffi::c_uint
                        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*(*node).parent).type_0 as ::core::ffi::c_uint
                        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint);
        }
        12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 24 | 28 | 29 | 35 | 36 | 37 | 38
        | 39 | 40 | 41 | _ => {}
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_selectors_nested_make(
    mut selectors: *mut lxb_selectors_t,
    mut node: *const xmlNode,
    mut selector: *mut lxb_css_selector_t,
    mut forward: bool,
) -> *mut lxb_selectors_nested_t {
    let mut next: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    let mut entry: *mut lxb_selectors_entry_t = ::core::ptr::null_mut::<
        lxb_selectors_entry_t,
    >();
    entry = (*(*selectors).current).entry;
    (*entry).node = node;
    if php_zend_type_core::ptr_is_absent((*entry).nested.is_null()) {
        if !forward {
            next = lxb_selectors_entry_make_first(selectors, selector);
        } else {
            next = lexbor_dobject_calloc((*selectors).objs)
                as *mut lxb_selectors_entry_t;
            (*next).combinator = (*selector).combinator;
            (*next).selector = selector;
        }
        (*entry).nested = lexbor_dobject_calloc((*selectors).nested)
            as *mut lxb_selectors_nested_t;
        (*(*entry).nested).top = next;
        (*(*entry).nested).parent = (*selectors).current;
        (*(*entry).nested).forward = forward;
    }
    (*selectors).current = (*entry).nested;
    (*(*entry).nested).entry = (*(*entry).nested).top;
    (*(*entry).nested).first = (*(*entry).nested).top;
    (*(*selectors).current).root = node;
    (*(*selectors).current).ctx = selectors as *mut ::core::ffi::c_void;
    return (*selectors).current;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_function(
    mut selectors: *mut lxb_selectors_t,
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
) -> bool {
    let mut index: size_t = 0;
    let mut base: *const xmlNode = ::core::ptr::null::<xmlNode>();
    let mut current: *mut lxb_selectors_nested_t = ::core::ptr::null_mut::<
        lxb_selectors_nested_t,
    >();
    let mut list: *const lxb_css_selector_list_t = ::core::ptr::null::<
        lxb_css_selector_list_t,
    >();
    let mut anb: *const lxb_css_selector_anb_of_t = ::core::ptr::null::<
        lxb_css_selector_anb_of_t,
    >();
    let mut pseudo: *const lxb_css_selector_pseudo_t = ::core::ptr::null::<
        lxb_css_selector_pseudo_t,
    >();
    pseudo = &raw const (*selector).u.pseudo;
    match (*pseudo).type_0 {
        3 => {
            list = (*pseudo).data as *mut lxb_css_selector_list_t;
            current = lxb_selectors_nested_make(
                selectors,
                node,
                (*list).first,
                true_0 != 0,
            );
            (*current).cb = Some(
                lxb_selectors_cb_ok
                    as unsafe extern "C" fn(
                        *const xmlNode,
                        lxb_css_selector_specificity_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ) as lxb_selectors_cb_f;
            (*current).return_state = Some(
                lxb_selectors_state_after_find
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
            (*selectors).state = Some(
                lxb_selectors_state_find_forward
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
        }
        1 | 4 | 14 => {
            list = (*pseudo).data as *mut lxb_css_selector_list_t;
            current = lxb_selectors_nested_make(
                selectors,
                node,
                (*list).last,
                false_0 != 0,
            );
            (*current).cb = Some(
                lxb_selectors_cb_ok
                    as unsafe extern "C" fn(
                        *const xmlNode,
                        lxb_css_selector_specificity_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ) as lxb_selectors_cb_f;
            (*current).return_state = Some(
                lxb_selectors_state_after_find
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
            (*selectors).state = Some(
                lxb_selectors_state_find
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
        }
        7 => {
            list = (*pseudo).data as *mut lxb_css_selector_list_t;
            current = lxb_selectors_nested_make(
                selectors,
                node,
                (*list).last,
                false_0 != 0,
            );
            (*current).cb = Some(
                lxb_selectors_cb_not
                    as unsafe extern "C" fn(
                        *const xmlNode,
                        lxb_css_selector_specificity_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ) as lxb_selectors_cb_f;
            (*current).return_state = Some(
                lxb_selectors_state_after_not
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
            (*selectors).state = Some(
                lxb_selectors_state_find
                    as unsafe extern "C" fn(
                        *mut lxb_selectors_t,
                        *mut lxb_selectors_entry_t,
                    ) -> *mut lxb_selectors_entry_t,
            ) as lxb_selectors_state_cb_f;
        }
        8 | 10 => {
            anb = (*pseudo).data as *const lxb_css_selector_anb_of_t;
            if php_zend_type_core::ptr_is_present((*anb).of.is_null()) {
                current = lxb_selectors_nested_make(
                    selectors,
                    node,
                    (*(*anb).of).last,
                    false_0 != 0,
                );
                (*current).return_state = Some(
                    lxb_selectors_state_after_nth_child
                        as unsafe extern "C" fn(
                            *mut lxb_selectors_t,
                            *mut lxb_selectors_entry_t,
                        ) -> *mut lxb_selectors_entry_t,
                ) as lxb_selectors_state_cb_f;
                (*current).cb = Some(
                    lxb_selectors_cb_nth_ok
                        as unsafe extern "C" fn(
                            *const xmlNode,
                            lxb_css_selector_specificity_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ) as lxb_selectors_cb_f;
                (*current).index = 0 as size_t;
                (*selectors).state = Some(
                    lxb_selectors_state_find
                        as unsafe extern "C" fn(
                            *mut lxb_selectors_t,
                            *mut lxb_selectors_entry_t,
                        ) -> *mut lxb_selectors_entry_t,
                ) as lxb_selectors_state_cb_f;
                return true_0 != 0;
            }
            index = 0 as size_t;
            if (*pseudo).type_0
                == LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                while php_zend_type_core::ptr_is_present(node.is_null()) {
                    if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_ELEMENT_NODE as ::core::ffi::c_int
                    {
                        index = index.wrapping_add(1);
                    }
                    node = (*node).prev;
                }
            } else {
                while php_zend_type_core::ptr_is_present(node.is_null()) {
                    if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_ELEMENT_NODE as ::core::ffi::c_int
                    {
                        index = index.wrapping_add(1);
                    }
                    node = (*node).next;
                }
            }
            return lxb_selectors_anb_calc(
                (*pseudo).data as *const lxb_css_selector_anb_of_t,
                index,
            );
        }
        13 | 12 => {
            index = 0 as size_t;
            base = node;
            if (*pseudo).type_0
                == LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE
                    as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                while php_zend_type_core::ptr_is_present(node.is_null()) {
                    if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_ELEMENT_NODE as ::core::ffi::c_int
                        && xmlStrEqual((*node).name, (*base).name) != 0
                        && lxb_selectors_adapted_cmp_ns(node, base) as ::core::ffi::c_int
                            != 0
                    {
                        index = index.wrapping_add(1);
                    }
                    node = (*node).prev;
                }
            } else {
                while php_zend_type_core::ptr_is_present(node.is_null()) {
                    if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == XML_ELEMENT_NODE as ::core::ffi::c_int
                        && xmlStrEqual((*node).name, (*base).name) != 0
                        && lxb_selectors_adapted_cmp_ns(node, base) as ::core::ffi::c_int
                            != 0
                    {
                        index = index.wrapping_add(1);
                    }
                    node = (*node).next;
                }
            }
            return lxb_selectors_anb_calc(
                (*pseudo).data as *const lxb_css_selector_anb_of_t,
                index,
            );
        }
        2 | 5 | 9 | 11 | _ => return false_0 != 0,
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_element(
    mut selector: *const lxb_css_selector_t,
    mut node: *const xmlNode,
) -> bool {
    let mut pseudo: *const lxb_css_selector_pseudo_t = &raw const (*selector).u.pseudo;
    match (*pseudo).type_0 {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | _ => {}
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_disabled(
    mut node: *const xmlNode,
) -> bool {
    if !php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token) {
        return false_0 != 0;
    }
    if lxb_selectors_adapted_has_attr(
        node,
        b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
    ) as ::core::ffi::c_int != 0
        && (lxb_selectors_cmp_html_name_lit(
            node,
            b"button\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"input\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"select\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"textarea\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"optgroup\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"fieldset\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0)
    {
        return true_0 != 0;
    }
    if lxb_selectors_cmp_html_name_lit(
        node,
        b"fieldset\0" as *const u8 as *const ::core::ffi::c_char,
    ) {
        let mut fieldset: *const xmlNode = node;
        node = (*node).parent;
        while php_zend_type_core::ptr_is_present(node.is_null())
            && (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
                == XML_ELEMENT_NODE as ::core::ffi::c_int
        {
            if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                as ::core::ffi::c_int != 0
                && lxb_selectors_cmp_html_name_lit(
                    node,
                    b"fieldset\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
                && lxb_selectors_adapted_has_attr(
                    node,
                    b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != 0
            {
                let mut search_current: *const xmlNode = (*node).children;
                loop {
                    if (*search_current).type_0 as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                        && php_dom_ns_is_fast(
                            search_current,
                            php_dom_ns_is_html_magic_token,
                        ) as ::core::ffi::c_int != 0
                        && lxb_selectors_cmp_html_name_lit(
                            search_current,
                            b"legend\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as ::core::ffi::c_int != 0
                    {
                        let mut inner_search_current: *const xmlNode = fieldset;
                        loop {
                            if inner_search_current == search_current {
                                return false_0 != 0;
                            }
                            inner_search_current = (*inner_search_current).parent;
                            if php_zend_type_core::ptr_is_absent(inner_search_current.is_null()) {
                                break;
                            }
                        }
                        return true_0 != 0;
                    }
                    search_current = (*search_current).next;
                    if php_zend_type_core::ptr_is_absent(search_current.is_null()) {
                        break;
                    }
                }
            }
            node = (*node).parent;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_first_child(
    mut node: *const xmlNode,
) -> bool {
    node = (*node).prev;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        node = (*node).prev;
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_first_of_type(
    mut node: *const xmlNode,
) -> bool {
    let mut root: *const xmlNode = node;
    node = (*node).prev;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && xmlStrEqual((*node).name, (*root).name) != 0
            && php_zend_type_core::value_is_nonzero(lxb_selectors_adapted_cmp_ns(node, root) as ::core::ffi::c_int)
        {
            return false_0 != 0;
        }
        node = (*node).prev;
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_last_child(
    mut node: *const xmlNode,
) -> bool {
    node = (*node).next;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        node = (*node).next;
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_last_of_type(
    mut node: *const xmlNode,
) -> bool {
    let mut root: *const xmlNode = node;
    node = (*node).next;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uchar as ::core::ffi::c_int
            == XML_ELEMENT_NODE as ::core::ffi::c_int
            && xmlStrEqual((*node).name, (*root).name) != 0
            && php_zend_type_core::value_is_nonzero(lxb_selectors_adapted_cmp_ns(node, root) as ::core::ffi::c_int)
        {
            return false_0 != 0;
        }
        node = (*node).next;
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_selectors_pseudo_class_read_write(
    mut node: *const xmlNode,
) -> bool {
    if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token) {
        if lxb_selectors_cmp_html_name_lit(
            node,
            b"input\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
            || lxb_selectors_cmp_html_name_lit(
                node,
                b"textarea\0" as *const u8 as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != 0
        {
            return !lxb_selectors_adapted_has_attr(
                node,
                b"readonly\0" as *const u8 as *const ::core::ffi::c_char,
            )
                && !lxb_selectors_adapted_has_attr(
                    node,
                    b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
                )
        } else {
            let mut attr: *const xmlAttr = lxb_selectors_adapted_attr(
                node,
                b"contenteditable\0" as *const u8 as *const ::core::ffi::c_char
                    as *const lxb_char_t,
            );
            return php_zend_type_core::ptr_is_present(attr.is_null())
                && !dom_compare_value(
                    attr,
                    b"false\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                );
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_selectors_anb_calc(
    mut anb: *const lxb_css_selector_anb_of_t,
    mut index: size_t,
) -> bool {
    let mut num: ::core::ffi::c_double = 0.;
    if (*anb).anb.a == 0 as ::core::ffi::c_long {
        if (*anb).anb.b >= 0 as ::core::ffi::c_long && (*anb).anb.b as size_t == index {
            return true_0 != 0;
        }
    } else {
        num = (index as ::core::ffi::c_double - (*anb).anb.b as ::core::ffi::c_double)
            / (*anb).anb.a as ::core::ffi::c_double;
        if num >= 0.0f64 && num - trunc(num) == 0.0f64 {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_selectors_cb_ok(
    mut node: *const xmlNode,
    mut spec: lxb_css_selector_specificity_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut selectors: *mut lxb_selectors_t = ctx as *mut lxb_selectors_t;
    lxb_selectors_switch_to_found_check(selectors, (*(*selectors).current).parent);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_selectors_cb_not(
    mut node: *const xmlNode,
    mut spec: lxb_css_selector_specificity_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut selectors: *mut lxb_selectors_t = ctx as *mut lxb_selectors_t;
    lxb_selectors_switch_to_not_found(selectors, (*(*selectors).current).parent);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_selectors_cb_nth_ok(
    mut node: *const xmlNode,
    mut spec: lxb_css_selector_specificity_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut selectors: *mut lxb_selectors_t = ctx as *mut lxb_selectors_t;
    (*(*selectors).current).index = (*(*selectors).current)
        .index
        .wrapping_add(1 as size_t);
    (*selectors).state = Some(
        lxb_selectors_state_nth_child_found
            as unsafe extern "C" fn(
                *mut lxb_selectors_t,
                *mut lxb_selectors_entry_t,
            ) -> *mut lxb_selectors_entry_t,
    ) as lxb_selectors_state_cb_f;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    checkbox_length = (::core::mem::size_of::<[lxb_char_t; 9]>() as size_t)
        .wrapping_div(::core::mem::size_of::<lxb_char_t>() as size_t)
        .wrapping_sub(1 as size_t);
    radio_length = (::core::mem::size_of::<[lxb_char_t; 6]>() as size_t)
        .wrapping_div(::core::mem::size_of::<lxb_char_t>() as size_t)
        .wrapping_sub(1 as size_t);
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
