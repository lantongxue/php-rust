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
pub struct _xmlHashTable {
    _private: [u8; 0],
}
extern "C" {
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_string_tolower_ex(
        str: *mut zend_string,
        persistent: bool,
    ) -> *mut zend_string;
    fn zend_objects_store_del(object: *mut zend_object);
    fn dom_get_elements_by_tag_name_ns_raw(
        basep: xmlNodePtr,
        nodep: xmlNodePtr,
        ns: *const xmlChar,
        local: *const xmlChar,
        local_lower: *const zend_string,
        cur: *mut zend_long,
        index: zend_long,
    ) -> *mut xmlNode;
    fn create_notation(
        name: *const xmlChar,
        ExternalID: *const xmlChar,
        SystemID: *const xmlChar,
    ) -> xmlNodePtr;
    fn php_dom_libxml_hash_iter(
        ht: *mut xmlHashTable,
        index: ::core::ffi::c_int,
    ) -> *mut xmlNode;
    fn php_dom_get_attribute_node(
        elem: xmlNodePtr,
        name: *const xmlChar,
        name_len: size_t,
    ) -> xmlAttrPtr;
    fn dom_nodelist_iter_start_first_child(nodep: xmlNodePtr) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr;
    fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlDictReference(dict: xmlDictPtr) -> ::core::ffi::c_int;
    fn xmlDictExists(
        dict: xmlDictPtr,
        name: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> *const xmlChar;
    fn xmlHashLookup(
        table: xmlHashTablePtr,
        name: *const xmlChar,
    ) -> *mut ::core::ffi::c_void;
    fn xmlHashSize(table: xmlHashTablePtr) -> ::core::ffi::c_int;
    static mut xmlFree: xmlFreeFunc;
    fn php_libxml_attr_value(attr: *const xmlAttr, free: *mut bool) -> *mut xmlChar;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn dom_ordered_set_all_contained(
        token_set: *mut HashTable,
        value: *const ::core::ffi::c_char,
        to_lowercase: bool,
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
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNotation {
    pub name: *const xmlChar,
    pub PublicID: *const xmlChar,
    pub SystemID: *const xmlChar,
}
pub type xmlNotation = _xmlNotation;
pub type xmlNotationPtr = *mut xmlNotation;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _libxml_doc_props {
    pub classmap: *mut HashTable,
    pub formatoutput: bool,
    pub validateonparse: bool,
    pub resolveexternals: bool,
    pub preservewhitespace: bool,
    pub substituteentities: bool,
    pub stricterror: bool,
    pub recover: bool,
}
pub type libxml_doc_props = _libxml_doc_props;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_cache_tag {
    pub modification_nr: size_t,
}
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
pub struct php_libxml_document_handlers {
    pub dump_node_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_doc_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_node_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
    pub dump_doc_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
}
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_ref_obj {
    pub ptr: *mut ::core::ffi::c_void,
    pub doc_props: *mut libxml_doc_props,
    pub cache_tag: php_libxml_cache_tag,
    pub private_data: *mut php_libxml_private_data_header,
    pub handlers: *const php_libxml_document_handlers,
    pub refcount: ::core::ffi::c_uint,
    pub class_type_quirks_mode: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_libxml_ref_obj {
    pub fn class_type(&self) -> php_libxml_class_type {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 0) & 255) as php_libxml_class_type
    }
    pub fn set_class_type(&mut self, value: php_libxml_class_type) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
    pub fn quirks_mode(&self) -> php_libxml_quirks_mode {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 8) & 255) as php_libxml_quirks_mode
    }
    pub fn set_quirks_mode(&mut self, value: php_libxml_quirks_mode) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 8)) | ((value & 255) << 8);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
}
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_ptr {
    pub node: xmlNodePtr,
    pub refcount: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
}
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub std: zend_object,
}
pub type php_libxml_node_object = _php_libxml_node_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_nnodemap_object {
    pub baseobj: *mut dom_object,
    pub cached_length: zend_long,
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub cache_tag: php_libxml_cache_tag,
    pub cached_obj: *mut dom_object,
    pub cached_obj_index: zend_long,
    pub dict: xmlDictPtr,
    pub handler: *const php_dom_obj_map_handler,
    pub release_local: bool,
    pub release_ns: bool,
    pub release_array: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_obj_map_handler {
    pub length: Option<unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long>,
    pub get_item: Option<
        unsafe extern "C" fn(*mut dom_nnodemap_object, zend_long, *mut zval) -> (),
    >,
    pub get_ns_named_item: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *const zend_string,
            *const ::core::ffi::c_char,
        ) -> xmlNodePtr,
    >,
    pub has_ns_named_item: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *const zend_string,
            *const ::core::ffi::c_char,
        ) -> bool,
    >,
    pub collection_named_item_iter: Option<
        unsafe extern "C" fn(
            *mut dom_nnodemap_object,
            *mut php_dom_obj_map_collection_iter,
        ) -> (),
    >,
    pub use_cache: bool,
    pub nameless: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_obj_map_collection_iter {
    pub cur: zend_long,
    pub next: zend_long,
    pub candidate: xmlNodePtr,
    pub basep: xmlNodePtr,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ht: *mut xmlHashTable,
    pub array: *mut HashTable,
    pub c2rust_unnamed: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub local: *mut xmlChar,
    pub local_lower: *mut zend_string,
    pub ns: *mut xmlChar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_node_idx_pair {
    pub node: xmlNodePtr,
    pub index: zend_long,
}
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
#[inline(always)]
unsafe extern "C" fn php_dom_is_cache_tag_stale_from_doc_ptr(
    mut cache_tag: *const php_libxml_cache_tag,
    mut doc_ptr: *const php_libxml_ref_obj,
) -> bool {
    return php_libxml_is_cache_tag_stale(cache_tag, &raw const (*doc_ptr).cache_tag);
}
#[inline(always)]
unsafe extern "C" fn php_dom_is_cache_tag_stale_from_node(
    mut cache_tag: *const php_libxml_cache_tag,
    mut node: *const xmlNode,
) -> bool {
    let mut _private: *mut php_libxml_node_ptr = (*node)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_absent(_private.is_null()) {
        return true_0 != 0;
    }
    let mut object_private: *mut php_libxml_node_object = (*_private)._private
        as *mut php_libxml_node_object;
    if php_zend_type_core::ptr_is_absent(object_private.is_null()) || php_zend_type_core::ptr_is_absent((*object_private).document.is_null()) {
        return true_0 != 0;
    }
    return php_dom_is_cache_tag_stale_from_doc_ptr(
        cache_tag,
        (*object_private).document,
    );
}
#[inline(always)]
unsafe extern "C" fn php_dom_mark_cache_tag_up_to_date_from_node(
    mut cache_tag: *mut php_libxml_cache_tag,
    mut node: *const xmlNode,
) {
    let mut _private: *mut php_libxml_node_ptr = (*node)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_present(_private.is_null()) {
        let mut object_private: *mut php_libxml_node_object = (*_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present((*object_private).document.is_null()) {
            (*cache_tag).modification_nr = (*(*object_private).document)
                .cache_tag
                .modification_nr;
        }
    }
}
#[inline(always)]
unsafe extern "C" fn php_dom_first_child_of_container_node(
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    if (*parent).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*parent).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return xmlDocGetRootElement(parent as *mut xmlDoc)
    } else {
        return (*parent).children as xmlNodePtr
    };
}
#[inline(always)]
unsafe extern "C" fn php_libxml_is_cache_tag_stale(
    mut object_tag: *const php_libxml_cache_tag,
    mut cache_tag: *const php_libxml_cache_tag,
) -> bool {
    return (*cache_tag).modification_nr != (*object_tag).modification_nr;
}
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_next_in_tree_order(
    mut nodep: *const xmlNode,
    mut basep: *const xmlNode,
) -> xmlNodePtr {
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).children.is_null())
    {
        return (*nodep).children as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
        return (*nodep).next as xmlNodePtr
    } else {
        loop {
            nodep = (*nodep).parent;
            if nodep == basep {
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Current node in traversal is not in the document. Please report this as a bug in php-src.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
                break;
            }
        }
        return (*nodep).next as xmlNodePtr;
    };
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_doc_ref(
    mut document: *const php_libxml_ref_obj,
) -> bool {
    return php_zend_type_core::ptr_is_present(document.is_null())
        && (*document).class_type() as ::core::ffi::c_int
            == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_intern(mut intern: *const dom_object) -> bool {
    return php_dom_follow_spec_doc_ref((*intern).document);
}
#[inline(always)]
unsafe extern "C" fn objmap_cache_release_cached_obj(
    mut objmap: *mut dom_nnodemap_object,
) {
    if php_zend_type_core::ptr_is_present((*objmap).cached_obj.is_null()) {
        zend_object_release(&raw mut (*(*objmap).cached_obj).std);
        (*objmap).cached_obj = ::core::ptr::null_mut::<dom_object>();
        (*objmap).cached_obj_index = 0 as zend_long;
    }
}
#[inline(always)]
unsafe extern "C" fn reset_objmap_cache(mut objmap: *mut dom_nnodemap_object) {
    objmap_cache_release_cached_obj(objmap);
    (*objmap).cached_length = -(1 as ::core::ffi::c_int) as zend_long;
}
unsafe extern "C" fn dom_matches_class_name(
    mut map: *const dom_nnodemap_object,
    mut nodep: *const xmlNode,
) -> bool {
    let mut ret: bool = false_0 != 0;
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut classes: xmlAttrPtr = xmlHasNsProp(
            nodep,
            b"class\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        if php_zend_type_core::ptr_is_present(classes.is_null()) {
            let mut should_free: bool = false;
            let mut value: *mut xmlChar = php_libxml_attr_value(
                classes as *const xmlAttr,
                &raw mut should_free,
            );
            let mut quirks: bool = (*(*(*map).baseobj).document).quirks_mode()
                as ::core::ffi::c_int == PHP_LIBXML_QUIRKS as ::core::ffi::c_int;
            if dom_ordered_set_all_contained(
                (*map).c2rust_unnamed.array,
                value as *const ::core::ffi::c_char,
                quirks,
            ) {
                ret = true_0 != 0;
            }
            if should_free {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(value as *mut ::core::ffi::c_void);
            }
        }
    }
    return ret;
}
unsafe extern "C" fn dom_map_get_xmlht_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    return (if php_zend_type_core::ptr_is_present((*map).c2rust_unnamed.ht.is_null()) {
        xmlHashSize((*map).c2rust_unnamed.ht as xmlHashTablePtr)
    } else {
        0 as ::core::ffi::c_int
    }) as zend_long;
}
unsafe extern "C" fn dom_map_get_nodeset_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    return zend_hash_num_elements((*map).c2rust_unnamed.array) as zend_long;
}
unsafe extern "C" fn dom_map_get_prop_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    let mut count: zend_long = 0 as zend_long;
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        let mut curnode: xmlAttrPtr = (*nodep).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(curnode.is_null()) {
            count += 1;
            curnode = (*curnode).next as xmlAttrPtr;
        }
    }
    return count;
}
unsafe extern "C" fn dom_map_get_nodes_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    let mut count: zend_long = 0 as zend_long;
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        let mut curnode: xmlNodePtr = dom_nodelist_iter_start_first_child(nodep);
        while php_zend_type_core::ptr_is_present(curnode.is_null()) {
            count += 1;
            curnode = (*curnode).next as xmlNodePtr;
        }
    }
    return count;
}
unsafe extern "C" fn dom_map_get_elements_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    let mut count: zend_long = 0 as zend_long;
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        let mut curnode: xmlNodePtr = dom_nodelist_iter_start_first_child(nodep);
        while php_zend_type_core::ptr_is_present(curnode.is_null()) {
            if (*curnode).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                count += 1;
            }
            curnode = (*curnode).next as xmlNodePtr;
        }
    }
    return count;
}
unsafe extern "C" fn dom_map_get_by_tag_name_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut count: zend_long = 0 as zend_long;
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        let mut basep: xmlNodePtr = nodep;
        nodep = php_dom_first_child_of_container_node(basep);
        dom_get_elements_by_tag_name_ns_raw(
            basep,
            nodep,
            (*map).c2rust_unnamed.c2rust_unnamed.ns,
            (*map).c2rust_unnamed.c2rust_unnamed.local,
            (*map).c2rust_unnamed.c2rust_unnamed.local_lower,
            &raw mut count,
            ZEND_LONG_MAX as zend_long - 1 as zend_long,
        );
    }
    return count;
}
unsafe extern "C" fn dom_map_get_by_class_name_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut count: zend_long = 0 as zend_long;
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        let mut basep: xmlNodePtr = nodep;
        nodep = php_dom_first_child_of_container_node(basep);
        while php_zend_type_core::ptr_is_present(nodep.is_null()) {
            if dom_matches_class_name(map, nodep as *const xmlNode) {
                count += 1;
            }
            nodep = php_dom_next_in_tree_order(
                nodep as *const xmlNode,
                basep as *const xmlNode,
            );
        }
    }
    return count;
}
unsafe extern "C" fn dom_map_get_zero_length(
    mut map: *mut dom_nnodemap_object,
) -> zend_long {
    return 0 as zend_long;
}
unsafe extern "C" fn dom_ret_node_to_zobj(
    mut map: *mut dom_nnodemap_object,
    mut node: xmlNodePtr,
    mut return_value: *mut zval,
) {
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        php_dom_create_object(node, return_value, (*map).baseobj);
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe extern "C" fn dom_map_get_entity_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut node: xmlNodePtr = if php_zend_type_core::ptr_is_present((*map).c2rust_unnamed.ht.is_null()) {
        php_dom_libxml_hash_iter((*map).c2rust_unnamed.ht, index as ::core::ffi::c_int)
            as xmlNodePtr
    } else {
        ::core::ptr::null_mut::<xmlNode>()
    };
    dom_ret_node_to_zobj(map, node, return_value);
}
unsafe extern "C" fn dom_map_get_notation_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut node: xmlNodePtr = if php_zend_type_core::ptr_is_present((*map).c2rust_unnamed.ht.is_null()) {
        php_dom_libxml_hash_iter((*map).c2rust_unnamed.ht, index as ::core::ffi::c_int)
            as xmlNodePtr
    } else {
        ::core::ptr::null_mut::<xmlNode>()
    };
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        let mut notation: *mut xmlNotation = node as *mut xmlNotation;
        node = create_notation(
            (*notation).name,
            (*notation).PublicID,
            (*notation).SystemID,
        );
    }
    dom_ret_node_to_zobj(map, node, return_value);
}
unsafe extern "C" fn dom_map_get_nodeset_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut entry: *mut zval = zend_hash_index_find(
        (*map).c2rust_unnamed.array,
        index as zend_ulong,
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = entry;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe extern "C" fn dom_obj_map_get_start_point(
    mut map: *mut dom_nnodemap_object,
    mut basep: xmlNodePtr,
    mut index: zend_long,
) -> dom_node_idx_pair {
    let mut ret: dom_node_idx_pair = dom_node_idx_pair {
        node: ::core::ptr::null_mut::<xmlNode>(),
        index: 0,
    };
    let mut restart: bool = true_0 != 0;
    let mut relative_index: zend_long = index;
    if index >= (*map).cached_obj_index && php_zend_type_core::ptr_is_present((*map).cached_obj.is_null())
        && !php_dom_is_cache_tag_stale_from_node(
            &raw mut (*map).cache_tag,
            basep as *const xmlNode,
        )
    {
        let mut cached_obj_xml_node: xmlNodePtr = dom_object_get_node((*map).cached_obj);
        if php_zend_type_core::ptr_is_absent(cached_obj_xml_node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            reset_objmap_cache(map);
        } else {
            restart = false_0 != 0;
            relative_index -= (*map).cached_obj_index;
            basep = cached_obj_xml_node;
        }
    }
    ret.node = if php_zend_type_core::value_is_nonzero(restart as ::core::ffi::c_int) {
        ::core::ptr::null_mut::<xmlNode>()
    } else {
        basep
    };
    ret.index = relative_index;
    return ret;
}
unsafe extern "C" fn dom_map_cache_obj(
    mut map: *mut dom_nnodemap_object,
    mut itemnode: xmlNodePtr,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut cached_obj: *mut dom_object = php_dom_obj_from_obj(
        (*return_value).value.obj as *mut zend_object,
    );
    zend_gc_addref(&raw mut (*cached_obj).std.gc);
    if php_dom_is_cache_tag_stale_from_node(
        &raw mut (*map).cache_tag,
        itemnode as *const xmlNode,
    ) {
        php_dom_mark_cache_tag_up_to_date_from_node(
            &raw mut (*map).cache_tag,
            itemnode as *const xmlNode,
        );
        reset_objmap_cache(map);
    } else {
        objmap_cache_release_cached_obj(map);
    }
    (*map).cached_obj_index = index;
    (*map).cached_obj = cached_obj;
}
unsafe extern "C" fn dom_map_get_attributes_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut itemnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::value_is_nonnegative(index) {
        itemnode = (*nodep).properties as xmlNodePtr;
        while php_zend_type_core::value_is_positive(index) && php_zend_type_core::ptr_is_present(itemnode.is_null()) {
            itemnode = (*itemnode).next as xmlNodePtr;
            index -= 1;
        }
    }
    dom_ret_node_to_zobj(map, itemnode, return_value);
}
unsafe extern "C" fn dom_map_get_nodes_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut itemnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::value_is_nonnegative(index) {
        let mut start_point: dom_node_idx_pair = dom_obj_map_get_start_point(
            map,
            nodep,
            index,
        );
        itemnode = if php_zend_type_core::ptr_is_present(start_point.node.is_null()) {
            start_point.node
        } else {
            dom_nodelist_iter_start_first_child(nodep)
        };
        while php_zend_type_core::value_is_positive(start_point.index) && php_zend_type_core::ptr_is_present(itemnode.is_null()) {
            itemnode = (*itemnode).next as xmlNodePtr;
            start_point.index -= 1;
        }
    }
    dom_ret_node_to_zobj(map, itemnode, return_value);
    if php_zend_type_core::ptr_is_present(itemnode.is_null()) {
        dom_map_cache_obj(map, itemnode, index, return_value);
    }
}
unsafe extern "C" fn dom_map_get_elements_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut itemnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::value_is_nonnegative(index) {
        let mut start_point: dom_node_idx_pair = dom_obj_map_get_start_point(
            map,
            nodep,
            index,
        );
        if php_zend_type_core::ptr_is_present(start_point.node.is_null()) {
            itemnode = start_point.node;
        } else {
            itemnode = (*nodep).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(itemnode.is_null())
                && (*itemnode).type_0 as ::core::ffi::c_uint
                    != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                itemnode = (*itemnode).next as xmlNodePtr;
            }
        }
        while php_zend_type_core::value_is_positive(start_point.index) && php_zend_type_core::ptr_is_present(itemnode.is_null()) {
            loop {
                itemnode = (*itemnode).next as xmlNodePtr;
                if !(php_zend_type_core::ptr_is_present(itemnode.is_null())
                    && (*itemnode).type_0 as ::core::ffi::c_uint
                        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    break;
                }
            }
            start_point.index -= 1;
        }
        if php_zend_type_core::ptr_is_present(itemnode.is_null())
            && (*itemnode).type_0 as ::core::ffi::c_uint
                != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            itemnode = ::core::ptr::null_mut::<xmlNode>();
        }
    }
    dom_ret_node_to_zobj(map, itemnode, return_value);
    if php_zend_type_core::ptr_is_present(itemnode.is_null()) {
        dom_map_cache_obj(map, itemnode, index, return_value);
    }
}
unsafe extern "C" fn dom_map_collection_named_item_elements_iter(
    mut map: *mut dom_nnodemap_object,
    mut iter: *mut php_dom_obj_map_collection_iter,
) {
    (*iter).candidate = (if php_zend_type_core::ptr_is_present((*iter).candidate.is_null()) {
        (*(*iter).candidate).next
    } else {
        (*(*iter).basep).children
    }) as xmlNodePtr;
    while php_zend_type_core::ptr_is_present((*iter).candidate.is_null())
        && (*(*iter).candidate).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*iter).candidate = (*(*iter).candidate).next as xmlNodePtr;
    }
}
unsafe extern "C" fn dom_map_collection_named_item_null(
    mut map: *mut dom_nnodemap_object,
    mut iter: *mut php_dom_obj_map_collection_iter,
) {}
unsafe extern "C" fn dom_map_get_by_tag_name_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut itemnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::value_is_nonnegative(index) {
        let mut count: zend_long = 0 as zend_long;
        let mut start_point: dom_node_idx_pair = dom_obj_map_get_start_point(
            map,
            nodep,
            index,
        );
        itemnode = if php_zend_type_core::ptr_is_present(start_point.node.is_null()) {
            start_point.node
        } else {
            php_dom_first_child_of_container_node(nodep)
        };
        itemnode = dom_get_elements_by_tag_name_ns_raw(
            nodep,
            itemnode,
            (*map).c2rust_unnamed.c2rust_unnamed.ns,
            (*map).c2rust_unnamed.c2rust_unnamed.local,
            (*map).c2rust_unnamed.c2rust_unnamed.local_lower,
            &raw mut count,
            start_point.index,
        ) as xmlNodePtr;
    }
    dom_ret_node_to_zobj(map, itemnode, return_value);
    if php_zend_type_core::ptr_is_present(itemnode.is_null()) {
        dom_map_cache_obj(map, itemnode, index, return_value);
    }
}
unsafe extern "C" fn dom_map_get_by_class_name_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    let mut itemnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) && php_zend_type_core::value_is_nonnegative(index) {
        let mut start_point: dom_node_idx_pair = dom_obj_map_get_start_point(
            map,
            nodep,
            index,
        );
        if php_zend_type_core::ptr_is_present(start_point.node.is_null()) {
            itemnode = start_point.node;
        } else {
            itemnode = php_dom_first_child_of_container_node(nodep);
            while php_zend_type_core::ptr_is_present(itemnode.is_null())
                && !dom_matches_class_name(map, itemnode as *const xmlNode)
            {
                itemnode = php_dom_next_in_tree_order(
                    itemnode as *const xmlNode,
                    nodep as *const xmlNode,
                );
            }
        }
        while php_zend_type_core::value_is_positive(start_point.index) && php_zend_type_core::ptr_is_present(itemnode.is_null()) {
            itemnode = php_dom_next_in_tree_order(
                itemnode as *const xmlNode,
                nodep as *const xmlNode,
            );
            while php_zend_type_core::ptr_is_present(itemnode.is_null())
                && !dom_matches_class_name(map, itemnode as *const xmlNode)
            {
                itemnode = php_dom_next_in_tree_order(
                    itemnode as *const xmlNode,
                    nodep as *const xmlNode,
                );
            }
            start_point.index -= 1;
        }
    }
    dom_ret_node_to_zobj(map, itemnode, return_value);
    if php_zend_type_core::ptr_is_present(itemnode.is_null()) {
        dom_map_cache_obj(map, itemnode, index, return_value);
    }
}
unsafe extern "C" fn dom_map_collection_named_item_by_tag_name_iter(
    mut map: *mut dom_nnodemap_object,
    mut iter: *mut php_dom_obj_map_collection_iter,
) {
    let mut nodep: xmlNodePtr = if php_zend_type_core::ptr_is_present((*iter).candidate.is_null()) {
        (*iter).candidate
    } else {
        (*(*iter).basep).children as xmlNodePtr
    };
    (*iter).candidate = dom_get_elements_by_tag_name_ns_raw(
        (*iter).basep,
        nodep,
        (*map).c2rust_unnamed.c2rust_unnamed.ns,
        (*map).c2rust_unnamed.c2rust_unnamed.local,
        (*map).c2rust_unnamed.c2rust_unnamed.local_lower,
        &raw mut (*iter).cur,
        (*iter).next,
    ) as xmlNodePtr;
    (*iter).next = (*iter).cur + 1 as zend_long;
}
unsafe extern "C" fn dom_map_collection_named_item_by_class_name_iter(
    mut map: *mut dom_nnodemap_object,
    mut iter: *mut php_dom_obj_map_collection_iter,
) {
    let mut basep: xmlNodePtr = (*iter).basep;
    let mut nodep: xmlNodePtr = if php_zend_type_core::ptr_is_present((*iter).candidate.is_null()) {
        php_dom_next_in_tree_order(
            (*iter).candidate as *const xmlNode,
            basep as *const xmlNode,
        )
    } else {
        php_dom_first_child_of_container_node(basep)
    };
    while php_zend_type_core::ptr_is_present(nodep.is_null()) && !dom_matches_class_name(map, nodep as *const xmlNode) {
        nodep = php_dom_next_in_tree_order(
            nodep as *const xmlNode,
            basep as *const xmlNode,
        );
    }
    (*iter).candidate = nodep;
}
unsafe extern "C" fn dom_map_get_null_item(
    mut map: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_get_nodelist_length(
    mut obj: *mut dom_object,
) -> zend_long {
    let mut objmap: *mut dom_nnodemap_object = (*obj).ptr as *mut dom_nnodemap_object;
    if (*(*objmap).handler).use_cache {
        let mut nodep: xmlNodePtr = dom_object_get_node((*objmap).baseobj);
        if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
            return 0 as zend_long;
        }
        if !php_dom_is_cache_tag_stale_from_node(
            &raw mut (*objmap).cache_tag,
            nodep as *const xmlNode,
        ) {
            if php_zend_type_core::value_is_nonnegative((*objmap).cached_length) {
                return (*objmap).cached_length;
            }
        } else {
            php_dom_mark_cache_tag_up_to_date_from_node(
                &raw mut (*objmap).cache_tag,
                nodep as *const xmlNode,
            );
            reset_objmap_cache(objmap);
        }
    }
    let mut count: zend_long = (*(*objmap).handler)
        .length
        .expect("non-null function pointer")(objmap as *mut dom_nnodemap_object);
    if (*(*objmap).handler).use_cache {
        (*objmap).cached_length = count;
    }
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_create_obj_map(
    mut basenode: *mut dom_object,
    mut intern: *mut dom_object,
    mut ht: xmlHashTablePtr,
    mut local: *mut zend_string,
    mut ns: *mut zend_string,
    mut handler: *const php_dom_obj_map_handler,
) {
    let mut mapptr: *mut dom_nnodemap_object = (*intern).ptr as *mut dom_nnodemap_object;
    zend_gc_addref(&raw mut (*basenode).std.gc);
    let mut doc: xmlDocPtr = (if php_zend_type_core::ptr_is_present((*basenode).document.is_null()) {
        (*(*basenode).document).ptr
    } else {
        NULL
    }) as xmlDocPtr;
    (*mapptr).handler = handler;
    (*mapptr).baseobj = basenode;
    (*mapptr).c2rust_unnamed.ht = ht as *mut xmlHashTable;
    if php_zend_type_core::ptr_is_present(doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*mapptr).dict = (*doc).dict as xmlDictPtr;
        xmlDictReference((*doc).dict as xmlDictPtr);
    }
    let mut tmp: *const xmlChar = ::core::ptr::null::<xmlChar>();
    if php_zend_type_core::ptr_is_present(local.is_null()) {
        let mut len: ::core::ffi::c_int = (*local).len as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(doc.is_null())
            && {
                tmp = xmlDictExists(
                    (*doc).dict as xmlDictPtr,
                    &raw mut (*local).val as *mut ::core::ffi::c_char as *const xmlChar,
                    len,
                );
                php_zend_type_core::ptr_is_present(tmp.is_null())
            }
        {
            (*mapptr).c2rust_unnamed.c2rust_unnamed.local = tmp as *mut xmlChar;
        } else {
            (*mapptr).c2rust_unnamed.c2rust_unnamed.local = &raw mut (*(zend_string_copy
                as unsafe extern "C" fn(
                    *mut zend_string,
                ) -> *mut zend_string)(local as *mut zend_string))
                .val as *mut ::core::ffi::c_char as *mut xmlChar;
            (*mapptr).release_local = true_0 != 0;
        }
        (*mapptr).c2rust_unnamed.c2rust_unnamed.local_lower = zend_string_tolower(local);
    }
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        let mut len_0: ::core::ffi::c_int = (*ns).len as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(doc.is_null())
            && {
                tmp = xmlDictExists(
                    (*doc).dict as xmlDictPtr,
                    &raw mut (*ns).val as *mut ::core::ffi::c_char as *const xmlChar,
                    len_0,
                );
                php_zend_type_core::ptr_is_present(tmp.is_null())
            }
        {
            (*mapptr).c2rust_unnamed.c2rust_unnamed.ns = tmp as *mut xmlChar;
        } else {
            (*mapptr).c2rust_unnamed.c2rust_unnamed.ns = &raw mut (*(zend_string_copy
                as unsafe extern "C" fn(
                    *mut zend_string,
                ) -> *mut zend_string)(ns as *mut zend_string))
                .val as *mut ::core::ffi::c_char as *mut xmlChar;
            (*mapptr).release_ns = true_0 != 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_obj_map_get_item_into_zval(
    mut objmap: *mut dom_nnodemap_object,
    mut index: zend_long,
    mut return_value: *mut zval,
) {
    if php_zend_type_core::ptr_is_present(objmap.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*(*objmap).handler)
            .get_item
            .expect(
                "non-null function pointer",
            )(objmap as *mut dom_nnodemap_object, index, return_value);
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_obj_map_get_ns_named_item_into_zval(
    mut objmap: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
    mut return_value: *mut zval,
) {
    let mut itemnode: xmlNodePtr = (*(*objmap).handler)
        .get_ns_named_item
        .expect(
            "non-null function pointer",
        )(objmap as *mut dom_nnodemap_object, named, ns);
    if php_zend_type_core::ptr_is_present(itemnode.is_null()) {
        php_dom_create_object(itemnode, return_value, (*objmap).baseobj);
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
unsafe extern "C" fn dom_map_get_ns_named_item_entity(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    return xmlHashLookup(
        (*map).c2rust_unnamed.ht as xmlHashTablePtr,
        &raw const (*named).val as *const ::core::ffi::c_char as *mut xmlChar,
    ) as xmlNodePtr;
}
unsafe extern "C" fn dom_map_has_ns_named_item_xmlht(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> bool {
    return !dom_map_get_ns_named_item_entity(map, named, ns).is_null();
}
unsafe extern "C" fn dom_map_get_ns_named_item_notation(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    let mut notation: xmlNotationPtr = xmlHashLookup(
        (*map).c2rust_unnamed.ht as xmlHashTablePtr,
        &raw const (*named).val as *const ::core::ffi::c_char as *mut xmlChar,
    ) as xmlNotationPtr;
    if php_zend_type_core::ptr_is_present(notation.is_null()) {
        return create_notation(
            (*notation).name,
            (*notation).PublicID,
            (*notation).SystemID,
        );
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn dom_map_get_ns_named_item_prop(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    let mut nodep: xmlNodePtr = dom_object_get_node((*map).baseobj);
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            let mut itemnode: xmlNodePtr = xmlHasNsProp(
                nodep as *const xmlNode,
                &raw const (*named).val as *const ::core::ffi::c_char as *mut xmlChar,
                ns as *mut xmlChar,
            ) as xmlNodePtr;
            if php_zend_type_core::ptr_is_present(itemnode.is_null())
                && (*itemnode).type_0 as ::core::ffi::c_uint
                    == XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return ::core::ptr::null_mut::<xmlNode>();
            }
            return itemnode;
        } else if php_dom_follow_spec_intern((*map).baseobj) {
            return php_dom_get_attribute_node(
                nodep,
                &raw const (*named).val as *const ::core::ffi::c_char as *mut xmlChar,
                (*named).len,
            ) as xmlNodePtr
        } else {
            return xmlHasProp(
                nodep as *const xmlNode,
                &raw const (*named).val as *const ::core::ffi::c_char as *mut xmlChar,
            ) as xmlNodePtr
        }
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn dom_map_has_ns_named_item_prop(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> bool {
    return !dom_map_get_ns_named_item_prop(map, named, ns).is_null();
}
unsafe extern "C" fn dom_map_get_ns_named_item_null(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> xmlNodePtr {
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn dom_map_has_ns_named_item_null(
    mut map: *mut dom_nnodemap_object,
    mut named: *const zend_string,
    mut ns: *const ::core::ffi::c_char,
) -> bool {
    return false_0 != 0;
}
#[no_mangle]
pub static mut php_dom_obj_map_attributes: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_prop_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_attributes_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_prop
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_prop
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: None,
        use_cache: false_0 != 0,
        nameless: false_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_by_tag_name: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_by_tag_name_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_by_tag_name_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: Some(
            dom_map_collection_named_item_by_tag_name_iter
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *mut php_dom_obj_map_collection_iter,
                ) -> (),
        ),
        use_cache: true_0 != 0,
        nameless: true_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_by_class_name: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_by_class_name_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_by_class_name_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: Some(
            dom_map_collection_named_item_by_class_name_iter
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *mut php_dom_obj_map_collection_iter,
                ) -> (),
        ),
        use_cache: true_0 != 0,
        nameless: true_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_child_nodes: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_nodes_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_nodes_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: None,
        use_cache: true_0 != 0,
        nameless: true_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_nodeset: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_nodeset_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_nodeset_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: None,
        use_cache: false_0 != 0,
        nameless: true_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_entities: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_xmlht_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_entity_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_entity
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_xmlht
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: None,
        use_cache: false_0 != 0,
        nameless: false_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_notations: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_xmlht_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_notation_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_notation
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_xmlht
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: None,
        use_cache: false_0 != 0,
        nameless: false_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_child_elements: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_elements_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_elements_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: Some(
            dom_map_collection_named_item_elements_iter
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *mut php_dom_obj_map_collection_iter,
                ) -> (),
        ),
        use_cache: true_0 != 0,
        nameless: true_0 != 0,
    }
};
#[no_mangle]
pub static mut php_dom_obj_map_noop: php_dom_obj_map_handler = unsafe {
    php_dom_obj_map_handler {
        length: Some(
            dom_map_get_zero_length
                as unsafe extern "C" fn(*mut dom_nnodemap_object) -> zend_long,
        ),
        get_item: Some(
            dom_map_get_null_item
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    zend_long,
                    *mut zval,
                ) -> (),
        ),
        get_ns_named_item: Some(
            dom_map_get_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> xmlNodePtr,
        ),
        has_ns_named_item: Some(
            dom_map_has_ns_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *const zend_string,
                    *const ::core::ffi::c_char,
                ) -> bool,
        ),
        collection_named_item_iter: Some(
            dom_map_collection_named_item_null
                as unsafe extern "C" fn(
                    *mut dom_nnodemap_object,
                    *mut php_dom_obj_map_collection_iter,
                ) -> (),
        ),
        use_cache: false_0 != 0,
        nameless: true_0 != 0,
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
