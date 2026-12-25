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
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn dom_get_strict_error(document: *mut php_libxml_ref_obj) -> bool;
    fn dom_reconcile_ns(doc: xmlDocPtr, nodep: xmlNodePtr);
    fn dom_reconcile_ns_list(doc: xmlDocPtr, nodep: xmlNodePtr, last: xmlNodePtr);
    fn dom_hierarchy(parent: xmlNodePtr, child: xmlNodePtr) -> ::core::ffi::c_int;
    fn dom_node_is_read_only(node: *const xmlNode) -> bool;
    fn php_dom_has_sibling_following_node(
        node: xmlNodePtr,
        type_0: xmlElementType,
    ) -> bool;
    fn php_dom_has_sibling_preceding_node(
        node: xmlNodePtr,
        type_0: xmlElementType,
    ) -> bool;
    fn php_dom_has_child_of_type(node: xmlNodePtr, type_0: xmlElementType) -> bool;
    fn php_dom_create_nullable_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_get_prop_checked_offset(
        obj: *mut dom_object,
        offset: uint32_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn dom_remove_all_children(nodep: xmlNodePtr);
    fn xmlNewDocTextLen(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    static mut xmlFree: xmlFreeFunc;
    static mut dom_node_class_entry: *mut zend_class_entry;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    static mut dom_modern_node_class_entry: *mut zend_class_entry;
    static mut dom_html_collection_class_entry: *mut zend_class_entry;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    fn php_dom_create_obj_map(
        basenode: *mut dom_object,
        intern: *mut dom_object,
        ht: xmlHashTablePtr,
        local: *mut zend_string,
        ns: *mut zend_string,
        handler: *const php_dom_obj_map_handler,
    );
    static php_dom_obj_map_child_elements: php_dom_obj_map_handler;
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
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
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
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
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_cache_tag(
    mut cache_tag: *mut php_libxml_cache_tag,
) {
    (*cache_tag).modification_nr = (*cache_tag).modification_nr.wrapping_add(1);
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_node_list_cache(
    mut doc_ptr: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_present(doc_ptr.is_null()) {
        php_libxml_invalidate_cache_tag(&raw mut (*doc_ptr).cache_tag);
    }
}
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_doc_ref(
    mut document: *const php_libxml_ref_obj,
) -> bool {
    return php_zend_type_core::ptr_is_present(document.is_null())
        && (*document).class_type() as ::core::ffi::c_int
            == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_children(
    mut obj: *mut dom_object,
) -> *mut zval {
    return dom_get_prop_checked_offset(
        obj,
        0 as uint32_t,
        b"children\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_children_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut cached_children: *mut zval = dom_parent_node_children(obj);
    if zval_get_type(cached_children) as ::core::ffi::c_int == IS_UNDEF {
        object_init_ex(cached_children, dom_html_collection_class_entry);
        php_dom_create_obj_map(
            obj,
            php_dom_obj_from_obj((*cached_children).value.obj as *mut zend_object),
            ::core::ptr::null_mut::<xmlHashTable>(),
            ::core::ptr::null_mut::<zend_string>(),
            ::core::ptr::null_mut::<zend_string>(),
            &raw const php_dom_obj_map_child_elements,
        );
        if zend_gc_refcount(&raw mut (*obj).std.gc) == 2 as uint32_t {
            gc_possible_root((*cached_children).value.counted);
        }
    }
    let mut __z: *mut zval = retval;
    let mut __o: *mut zend_object = (*cached_children).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_first_element_child_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut first: xmlNodePtr = (*nodep).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(first.is_null())
        && (*first).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        first = (*first).next as xmlNodePtr;
    }
    php_dom_create_nullable_object(first, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_last_element_child_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut last: xmlNodePtr = (*nodep).last as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(last.is_null())
        && (*last).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        last = (*last).prev as xmlNodePtr;
    }
    php_dom_create_nullable_object(last, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_child_element_count(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut count: zend_long = 0 as zend_long;
    let mut first: xmlNodePtr = (*nodep).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(first.is_null()) {
        if (*first).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            count += 1;
        }
        first = (*first).next as xmlNodePtr;
    }
    let mut __z: *mut zval = retval;
    (*__z).value.lval = count;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_cannot_create_temp_nodes() {
    php_dom_throw_error_with_message(
        INVALID_MODIFICATION_ERR,
        b"Unable to allocate temporary nodes\0" as *const u8
            as *const ::core::ffi::c_char,
        true_0 != 0,
    );
}
unsafe extern "C" fn dom_is_node_in_list(
    mut nodes: *const zval,
    mut nodesc: uint32_t,
    mut node_to_find: *const xmlNode,
) -> bool {
    let mut i: uint32_t = 0 as uint32_t;
    while i < nodesc {
        if zval_get_type(nodes.offset(i as isize) as *const zval) as ::core::ffi::c_int
            == IS_OBJECT
        {
            if dom_object_get_node(
                php_dom_obj_from_obj(
                    (*nodes.offset(i as isize)).value.obj as *mut zend_object,
                ),
            ) == node_to_find as xmlNodePtr
            {
                return true_0 != 0;
            }
        }
        i = i.wrapping_add(1);
    }
    return false_0 != 0;
}
unsafe extern "C" fn dom_doc_from_context_node(
    mut contextNode: xmlNodePtr,
) -> xmlDocPtr {
    if (*contextNode).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*contextNode).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return contextNode as xmlDocPtr
    } else {
        return (*contextNode).doc as xmlDocPtr
    };
}
unsafe extern "C" fn dom_add_child_without_merging(
    mut parent: xmlNodePtr,
    mut child: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_absent((*parent).children.is_null()) {
        (*parent).children = child as *mut _xmlNode;
    } else {
        let mut last: xmlNodePtr = (*parent).last as xmlNodePtr;
        (*last).next = child as *mut _xmlNode;
        (*child).prev = last as *mut _xmlNode;
    }
    (*parent).last = child as *mut _xmlNode;
    (*child).parent = parent as *mut _xmlNode;
}
unsafe extern "C" fn dom_fragment_assign_parent_node(
    mut parentNode: xmlNodePtr,
    mut fragment: xmlNodePtr,
) {
    let mut node: xmlNodePtr = (*fragment).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        (*node).parent = parentNode as *mut _xmlNode;
        if node == (*fragment).last {
            break;
        }
        node = (*node).next as xmlNodePtr;
    }
}
unsafe extern "C" fn dom_fragment_common_hierarchy_check_part(
    mut node: xmlNodePtr,
    mut seen_element: *mut bool,
) -> bool {
    let mut iter: xmlNodePtr = (*node).children as xmlNodePtr;
    *seen_element = false_0 != 0;
    while php_zend_type_core::ptr_is_present(iter.is_null()) {
        if (*iter).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if *seen_element {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"Cannot have more than one element child in a document\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                return false_0 != 0;
            }
            *seen_element = true_0 != 0;
        } else if (*iter).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*iter).type_0 as ::core::ffi::c_uint
                == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Cannot insert text as a child of a document\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
        iter = (*iter).next as xmlNodePtr;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_fragment_insertion_hierarchy_check_pre_insertion(
    mut parent: xmlNodePtr,
    mut node: xmlNodePtr,
    mut child: xmlNodePtr,
) -> bool {
    let mut seen_element: bool = false;
    if !dom_fragment_common_hierarchy_check_part(node, &raw mut seen_element) {
        return false_0 != 0;
    }
    if seen_element {
        if php_dom_has_child_of_type(parent, XML_ELEMENT_NODE) {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Cannot have more than one element child in a document\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
        if php_zend_type_core::ptr_is_present(child.is_null())
            && ((*child).type_0 as ::core::ffi::c_uint
                == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || php_dom_has_sibling_following_node(child, XML_DTD_NODE)
                    as ::core::ffi::c_int != 0)
        {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Document types must be the first child in a document\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_fragment_insertion_hierarchy_check_replace(
    mut parent: xmlNodePtr,
    mut node: xmlNodePtr,
    mut child: xmlNodePtr,
) -> bool {
    let mut seen_element: bool = false;
    if !dom_fragment_common_hierarchy_check_part(node, &raw mut seen_element) {
        return false_0 != 0;
    }
    if seen_element {
        let mut iter: xmlNodePtr = (*parent).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(iter.is_null()) {
            if (*iter).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                && iter != child
            {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"Cannot have more than one element child in a document\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                return false_0 != 0;
            }
            iter = (*iter).next as xmlNodePtr;
        }
        if php_dom_has_sibling_following_node(child, XML_DTD_NODE) {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Document types must be the first child in a document\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_pre_insert_is_parent_invalid(
    mut parent: xmlNodePtr,
) -> bool {
    return (*parent).type_0 as ::core::ffi::c_uint
        != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*parent).type_0 as ::core::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*parent).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*parent).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint;
}
unsafe extern "C" fn dom_is_pre_insert_valid_without_step_1(
    mut document: *mut php_libxml_ref_obj,
    mut parentNode: xmlNodePtr,
    mut node: xmlNodePtr,
    mut child: xmlNodePtr,
    mut documentNode: xmlDocPtr,
) -> bool {
    if php_dom_pre_insert_is_parent_invalid(parentNode) {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, dom_get_strict_error(document));
        return false_0 != 0;
    }
    if (*node).doc != documentNode {
        php_dom_throw_error(WRONG_DOCUMENT_ERR, dom_get_strict_error(document));
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(child.is_null()) && (*child).parent != parentNode {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error(document));
        return false_0 != 0;
    }
    let mut parent_is_document: bool = (*parentNode).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*parentNode).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint;
    if dom_hierarchy(parentNode, node) != SUCCESS as ::core::ffi::c_int
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || php_zend_type_core::value_is_nonzero(php_dom_follow_spec_doc_ref(document) as ::core::ffi::c_int)
            && ((*node).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_ENTITY_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_NOTATION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    >= XML_ELEMENT_DECL as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, dom_get_strict_error(document));
        return false_0 != 0;
    }
    if php_dom_follow_spec_doc_ref(document) {
        if php_zend_type_core::value_is_nonzero(parent_is_document as ::core::ffi::c_int)
            && ((*node).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*node).type_0 as ::core::ffi::c_uint
                    == XML_CDATA_SECTION_NODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint)
        {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Cannot insert text as a child of a document\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
        if !parent_is_document
            && (*node).type_0 as ::core::ffi::c_uint
                == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Cannot insert a document type into anything other than a document\0"
                    as *const u8 as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return false_0 != 0;
        }
        if parent_is_document {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if !php_dom_fragment_insertion_hierarchy_check_pre_insertion(
                    parentNode,
                    node,
                    child,
                ) {
                    return false_0 != 0;
                }
            } else if (*node).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_dom_has_child_of_type(parentNode, XML_ELEMENT_NODE) {
                    php_dom_throw_error_with_message(
                        HIERARCHY_REQUEST_ERR,
                        b"Cannot have more than one element child in a document\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                    return false_0 != 0;
                }
                if php_zend_type_core::ptr_is_present(child.is_null())
                    && ((*child).type_0 as ::core::ffi::c_uint
                        == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                        || php_dom_has_sibling_following_node(child, XML_DTD_NODE)
                            as ::core::ffi::c_int != 0)
                {
                    php_dom_throw_error_with_message(
                        HIERARCHY_REQUEST_ERR,
                        b"Document types must be the first child in a document\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                    return false_0 != 0;
                }
            } else if (*node).type_0 as ::core::ffi::c_uint
                == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_dom_has_child_of_type(parentNode, XML_DTD_NODE) {
                    php_dom_throw_error_with_message(
                        HIERARCHY_REQUEST_ERR,
                        b"Cannot have more than one document type\0" as *const u8
                            as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                    return false_0 != 0;
                }
                if php_zend_type_core::ptr_is_present(child.is_null())
                    && php_dom_has_sibling_preceding_node(child, XML_ELEMENT_NODE)
                        as ::core::ffi::c_int != 0
                    || php_zend_type_core::ptr_is_absent(child.is_null())
                        && php_dom_has_child_of_type(parentNode, XML_ELEMENT_NODE)
                            as ::core::ffi::c_int != 0
                {
                    php_dom_throw_error_with_message(
                        HIERARCHY_REQUEST_ERR,
                        b"Document types must be the first child in a document\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        true_0 != 0,
                    );
                    return false_0 != 0;
                }
            }
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn dom_free_node_after_zval_single_node_creation(
    mut node: xmlNodePtr,
) {
    let mut next: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        next = (*child).next as xmlNodePtr;
        xmlUnlinkNode(child);
        if php_zend_type_core::ptr_is_absent((*child)._private.is_null()) {
            xmlFreeNode(child);
        }
        child = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn dom_zvals_to_single_node(
    mut document: *mut php_libxml_ref_obj,
    mut contextNode: *mut xmlNode,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) -> *mut xmlNode {
    let mut current_block: u64;
    let mut documentNode: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut newNode: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut newNodeObj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    documentNode = dom_doc_from_context_node(contextNode as xmlNodePtr) as *mut xmlDoc;
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::value_is_one(nodesc) {
        if zval_get_type(nodes) as ::core::ffi::c_int == IS_OBJECT {
            return dom_object_get_node(
                php_dom_obj_from_obj((*nodes).value.obj as *mut zend_object),
            ) as *mut xmlNode
        } else {
            node = xmlNewDocTextLen(
                documentNode as xmlDocPtr,
                &raw mut (*(*nodes).value.str_0).val as *mut ::core::ffi::c_char
                    as *mut xmlChar,
                (*(*nodes).value.str_0).len as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                dom_cannot_create_temp_nodes();
            }
            return node as *mut xmlNode;
        }
    }
    node = xmlNewDocFragment(documentNode as xmlDocPtr);
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        dom_cannot_create_temp_nodes();
        return ::core::ptr::null_mut::<xmlNode>();
    }
    let mut i: uint32_t = 0 as uint32_t;
    loop {
        if !(i < nodesc) {
            current_block = 15597372965620363352;
            break;
        }
        if zval_get_type(nodes.offset(i as isize) as *mut zval) as ::core::ffi::c_int
            == IS_OBJECT
        {
            newNodeObj = php_dom_obj_from_obj(
                (*nodes.offset(i as isize)).value.obj as *mut zend_object,
            );
            newNode = dom_object_get_node(newNodeObj) as *mut xmlNode;
            if php_zend_type_core::ptr_is_absent(newNode.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
                current_block = 12090461608865907087;
                break;
            } else {
                if !dom_is_pre_insert_valid_without_step_1(
                    document,
                    node,
                    newNode as xmlNodePtr,
                    ::core::ptr::null_mut::<xmlNode>(),
                    documentNode as xmlDocPtr,
                ) {
                    current_block = 12090461608865907087;
                    break;
                }
                if php_zend_type_core::ptr_is_present((*newNode).parent.is_null()) {
                    xmlUnlinkNode(newNode as xmlNodePtr);
                }
                if (*newNode).type_0 as ::core::ffi::c_uint
                    == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    newNode = (*newNode).children as *mut xmlNode;
                    while php_zend_type_core::ptr_is_present(newNode.is_null()) {
                        let mut next: xmlNodePtr = (*newNode).next as xmlNodePtr;
                        xmlUnlinkNode(newNode as xmlNodePtr);
                        dom_add_child_without_merging(node, newNode as xmlNodePtr);
                        newNode = next as *mut xmlNode;
                    }
                } else {
                    dom_add_child_without_merging(node, newNode as xmlNodePtr);
                }
            }
        } else {
            newNode = xmlNewDocTextLen(
                documentNode as xmlDocPtr,
                &raw mut (*(*nodes.offset(i as isize)).value.str_0).val
                    as *mut ::core::ffi::c_char as *mut xmlChar,
                (*(*nodes.offset(i as isize)).value.str_0).len as ::core::ffi::c_int,
            ) as *mut xmlNode;
            if php_zend_type_core::ptr_is_absent(newNode.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                dom_cannot_create_temp_nodes();
                current_block = 12090461608865907087;
                break;
            } else {
                dom_add_child_without_merging(node, newNode as xmlNodePtr);
            }
        }
        i = i.wrapping_add(1);
    }
    match current_block {
        15597372965620363352 => return node as *mut xmlNode,
        _ => {
            dom_free_node_after_zval_single_node_creation(node);
            xmlFree
                .expect("non-null function pointer")(node as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<xmlNode>();
        }
    };
}
unsafe extern "C" fn dom_sanity_check_node_list_types(
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
    mut node_ce: *mut zend_class_entry,
) -> zend_result {
    let mut i: uint32_t = 0 as uint32_t;
    while i < nodesc {
        let mut type_0: zend_uchar = zval_get_type(nodes.offset(i as isize) as *mut zval)
            as zend_uchar;
        if type_0 as ::core::ffi::c_int == IS_OBJECT {
            let mut ce: *const zend_class_entry = (*(*nodes.offset(i as isize))
                .value
                .obj)
                .ce;
            if !instanceof_function(ce, node_ce) {
                zend_argument_type_error(
                    i.wrapping_add(1 as uint32_t),
                    b"must be of type %s|string, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*node_ce).name).val as *mut ::core::ffi::c_char,
                    zend_zval_type_name(nodes.offset(i as isize) as *mut zval),
                );
                return FAILURE;
            }
        } else if type_0 as ::core::ffi::c_int == IS_STRING {
            if (*(*nodes.offset(i as isize)).value.str_0).len > INT_MAX as size_t {
                zend_argument_value_error(
                    i.wrapping_add(1 as uint32_t),
                    b"must be less than or equal to %d bytes long\0" as *const u8
                        as *const ::core::ffi::c_char,
                    INT_MAX,
                );
                return FAILURE;
            }
        } else {
            zend_argument_type_error(
                i.wrapping_add(1 as uint32_t),
                b"must be of type %s|string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*node_ce).name).val as *mut ::core::ffi::c_char,
                zend_zval_type_name(nodes.offset(i as isize) as *mut zval),
            );
            return FAILURE;
        }
        i = i.wrapping_add(1);
    }
    return SUCCESS;
}
unsafe extern "C" fn php_dom_pre_insert_helper(
    mut insertion_point: xmlNodePtr,
    mut parentNode: xmlNodePtr,
    mut newchild: xmlNodePtr,
    mut last: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_absent(insertion_point.is_null()) {
        if php_zend_type_core::ptr_is_present((*parentNode).children.is_null()) {
            (*newchild).prev = (*parentNode).last;
            (*(*parentNode).last).next = newchild as *mut _xmlNode;
        } else {
            (*parentNode).children = newchild as *mut _xmlNode;
        }
        (*parentNode).last = last as *mut _xmlNode;
    } else {
        (*last).next = insertion_point as *mut _xmlNode;
        if php_zend_type_core::ptr_is_present((*insertion_point).prev.is_null()) {
            (*(*insertion_point).prev).next = newchild as *mut _xmlNode;
            (*newchild).prev = (*insertion_point).prev;
        }
        (*insertion_point).prev = last as *mut _xmlNode;
        if (*parentNode).children == insertion_point {
            (*parentNode).children = newchild as *mut _xmlNode;
        }
    };
}
unsafe extern "C" fn dom_insert_node_list_cleanup(mut node: xmlNodePtr) {
    if php_zend_type_core::ptr_is_present((*node)._private.is_null()) {
        return;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        dom_free_node_after_zval_single_node_creation(node);
        xmlFree.expect("non-null function pointer")(node as *mut ::core::ffi::c_void);
    } else if (*node).type_0 as ::core::ffi::c_uint
        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        xmlFreeNode(node);
    } else {
        unreachable!();
    };
}
unsafe extern "C" fn dom_insert_node_list_unchecked(
    mut document: *mut php_libxml_ref_obj,
    mut node: xmlNodePtr,
    mut parent: xmlNodePtr,
    mut insertion_point: xmlNodePtr,
) {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut newchild: xmlNodePtr = (*node).children as xmlNodePtr;
        if php_zend_type_core::ptr_is_present(newchild.is_null()) {
            let mut last: xmlNodePtr = (*node).last as xmlNodePtr;
            php_dom_pre_insert_helper(insertion_point, parent, newchild, last);
            dom_fragment_assign_parent_node(parent, node);
            if !php_dom_follow_spec_doc_ref(document) {
                dom_reconcile_ns_list((*parent).doc as xmlDocPtr, newchild, last);
            }
            if php_zend_type_core::ptr_is_present((*parent).doc.is_null())
                && (*newchild).type_0 as ::core::ffi::c_uint
                    == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*(*parent).doc).intSubset = newchild as xmlDtdPtr as *mut _xmlDtd;
                (*newchild).parent = (*parent).doc as xmlNodePtr as *mut _xmlNode;
            }
        }
        if php_zend_type_core::ptr_is_absent((*node)._private.is_null()) {
            xmlFree
                .expect("non-null function pointer")(node as *mut ::core::ffi::c_void);
        } else {
            (*node).children = ::core::ptr::null_mut::<_xmlNode>();
            (*node).last = ::core::ptr::null_mut::<_xmlNode>();
        }
    } else {
        if insertion_point == node {
            insertion_point = (*node).next as xmlNodePtr;
        }
        xmlUnlinkNode(node);
        php_dom_pre_insert_helper(insertion_point, parent, node, node);
        (*node).parent = parent as *mut _xmlNode;
        if php_zend_type_core::ptr_is_present((*parent).doc.is_null())
            && (*node).type_0 as ::core::ffi::c_uint
                == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*(*parent).doc).intSubset = node as xmlDtdPtr as *mut _xmlDtd;
            (*node).parent = (*parent).doc as xmlNodePtr as *mut _xmlNode;
        } else if !php_dom_follow_spec_doc_ref(document) {
            dom_reconcile_ns((*parent).doc as xmlDocPtr, node);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_pre_insert(
    mut document: *mut php_libxml_ref_obj,
    mut node: xmlNodePtr,
    mut parent: xmlNodePtr,
    mut insertion_point: xmlNodePtr,
) -> bool {
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return false_0 != 0;
    }
    if dom_is_pre_insert_valid_without_step_1(
        document,
        parent,
        node,
        insertion_point,
        (*parent).doc as xmlDocPtr,
    ) {
        dom_insert_node_list_unchecked(document, node, parent, insertion_point);
        return true_0 != 0;
    } else {
        dom_insert_node_list_cleanup(node);
        return false_0 != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_pre_insert_is_valid_before_adopt(
    mut document: *mut php_libxml_ref_obj,
    mut node: xmlNodePtr,
    mut parent: xmlNodePtr,
    mut insertion_point: xmlNodePtr,
) -> bool {
    return dom_is_pre_insert_valid_without_step_1(
        document,
        parent,
        node,
        insertion_point,
        (*node).doc as xmlDocPtr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_node_append(
    mut document: *mut php_libxml_ref_obj,
    mut node: xmlNodePtr,
    mut parent: xmlNodePtr,
) {
    php_dom_pre_insert(document, node, parent, ::core::ptr::null_mut::<xmlNode>());
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_append(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut parentNode: *mut xmlNode = dom_object_get_node(context) as *mut xmlNode;
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut node: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        parentNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    php_dom_node_append((*context).document, node, parentNode as xmlNodePtr);
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_prepend(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    let mut parentNode: *mut xmlNode = dom_object_get_node(context) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent((*parentNode).children.is_null()) {
        dom_parent_node_append(context, nodes, nodesc);
        return;
    }
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut node: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        parentNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    php_dom_pre_insert(
        (*context).document,
        node,
        parentNode as xmlNodePtr,
        (*parentNode).children as xmlNodePtr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_after(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut thisp: *mut xmlNode = dom_object_get_node(context) as *mut xmlNode;
    let mut parentNode: xmlNodePtr = (*thisp).parent as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(parentNode.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut viable_next_sibling: xmlNodePtr = (*thisp).next as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(viable_next_sibling.is_null())
        && dom_is_node_in_list(nodes, nodesc, viable_next_sibling as *const xmlNode)
            as ::core::ffi::c_int != 0
    {
        viable_next_sibling = (*viable_next_sibling).next as xmlNodePtr;
    }
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut fragment: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        parentNode as *mut xmlNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    php_dom_pre_insert((*context).document, fragment, parentNode, viable_next_sibling);
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_before(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut thisp: *mut xmlNode = dom_object_get_node(context) as *mut xmlNode;
    let mut parentNode: xmlNodePtr = (*thisp).parent as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(parentNode.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut viable_previous_sibling: xmlNodePtr = (*thisp).prev as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(viable_previous_sibling.is_null())
        && dom_is_node_in_list(nodes, nodesc, viable_previous_sibling as *const xmlNode)
            as ::core::ffi::c_int != 0
    {
        viable_previous_sibling = (*viable_previous_sibling).prev as xmlNodePtr;
    }
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut fragment: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        parentNode as *mut xmlNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(viable_previous_sibling.is_null()) {
        viable_previous_sibling = (*parentNode).children as xmlNodePtr;
    } else {
        viable_previous_sibling = (*viable_previous_sibling).next as xmlNodePtr;
    }
    php_dom_pre_insert(
        (*context).document,
        fragment,
        parentNode,
        viable_previous_sibling,
    );
}
unsafe extern "C" fn dom_child_removal_preconditions(
    mut child: *const xmlNode,
    mut context: *const dom_object,
) -> zend_result {
    if php_zend_type_core::value_is_nonzero(dom_node_is_read_only(child) as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_present((*child).parent.is_null())
            && php_zend_type_core::value_is_nonzero(dom_node_is_read_only((*child).parent) as ::core::ffi::c_int)
    {
        php_dom_throw_error(
            NO_MODIFICATION_ALLOWED_ERR,
            dom_get_strict_error((*context).document),
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_absent((*child).parent.is_null()) {
        php_dom_throw_error(NOT_FOUND_ERR, dom_get_strict_error((*context).document));
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_child_node_remove(mut context: *mut dom_object) {
    let mut child: *mut xmlNode = dom_object_get_node(context) as *mut xmlNode;
    if (dom_child_removal_preconditions(child, context) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    php_libxml_invalidate_node_list_cache((*context).document);
    xmlUnlinkNode(child as xmlNodePtr);
}
#[no_mangle]
pub unsafe extern "C" fn dom_child_replace_with(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut child: xmlNodePtr = dom_object_get_node(context);
    let mut parentNode: xmlNodePtr = (*child).parent as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(parentNode.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut viable_next_sibling: xmlNodePtr = (*child).next as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(viable_next_sibling.is_null())
        && dom_is_node_in_list(nodes, nodesc, viable_next_sibling as *const xmlNode)
            as ::core::ffi::c_int != 0
    {
        viable_next_sibling = (*viable_next_sibling).next as xmlNodePtr;
    }
    if (dom_child_removal_preconditions(child as *const xmlNode, context)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut node: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        parentNode as *mut xmlNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if dom_is_pre_insert_valid_without_step_1(
        (*context).document,
        parentNode,
        node,
        viable_next_sibling,
        (*parentNode).doc as xmlDocPtr,
    ) {
        if (*child).parent != node {
            xmlUnlinkNode(child);
        }
        dom_insert_node_list_unchecked(
            (*context).document,
            node,
            parentNode,
            viable_next_sibling,
        );
    } else {
        dom_insert_node_list_cleanup(node);
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_parent_node_replace_children(
    mut context: *mut dom_object,
    mut nodes: *mut zval,
    mut nodesc: uint32_t,
) {
    if (dom_sanity_check_node_list_types(
        nodes,
        nodesc,
        dom_get_node_ce(php_dom_follow_spec_doc_ref((*context).document)),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut thisp: xmlNodePtr = dom_object_get_node(context);
    php_libxml_invalidate_node_list_cache((*context).document);
    let mut node: xmlNodePtr = dom_zvals_to_single_node(
        (*context).document,
        thisp as *mut xmlNode,
        nodes,
        nodesc,
    ) as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if dom_is_pre_insert_valid_without_step_1(
        (*context).document,
        thisp,
        node,
        ::core::ptr::null_mut::<xmlNode>(),
        (*thisp).doc as xmlDocPtr,
    ) {
        dom_remove_all_children(thisp);
        php_dom_pre_insert(
            (*context).document,
            node,
            thisp,
            ::core::ptr::null_mut::<xmlNode>(),
        );
    } else {
        dom_insert_node_list_cleanup(node);
    };
}
#[inline(always)]
unsafe extern "C" fn dom_get_node_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_node_class_entry
    } else {
        dom_node_class_entry
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
