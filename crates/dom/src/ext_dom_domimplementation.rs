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
extern "C" {
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    static mut zend_empty_string: *mut zend_string;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn dom_check_qname(
        qname: *mut ::core::ffi::c_char,
        localname: *mut *mut ::core::ffi::c_char,
        prefix: *mut *mut ::core::ffi::c_char,
        uri_len: ::core::ffi::c_int,
        name_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dom_has_feature(feature: *mut zend_string, version: *mut zend_string) -> bool;
    fn php_dom_adopt_node(
        nodep: xmlNodePtr,
        dom_object_new_document: *mut dom_object,
        new_document: xmlDocPtr,
    ) -> bool;
    fn dom_validate_and_extract(
        namespace: *const zend_string,
        qname: *const zend_string,
        localName: *mut *mut xmlChar,
        prefix: *mut *mut xmlChar,
    ) -> ::core::ffi::c_int;
    fn php_dom_instantiate_object_helper(
        return_value: *mut zval,
        ce: *mut zend_class_entry,
        obj: xmlNodePtr,
        parent: *mut dom_object,
    ) -> *mut dom_object;
    fn php_dom_create_html_doc() -> xmlDocPtr;
    fn dom_set_xml_class(document: *mut php_libxml_ref_obj);
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlValidateQName(
        value: *const xmlChar,
        space: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlCreateIntSubset(
        doc: xmlDocPtr,
        name: *const xmlChar,
        ExternalID: *const xmlChar,
        SystemID: *const xmlChar,
    ) -> xmlDtdPtr;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocRawNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlDocSetRootElement(doc: xmlDocPtr, root: xmlNodePtr) -> xmlNodePtr;
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    static mut xmlFree: xmlFreeFunc;
    fn xmlParseURI(str: *const ::core::ffi::c_char) -> xmlURIPtr;
    fn xmlFreeURI(uri: xmlURIPtr);
    fn php_libxml_increment_doc_ref(
        object: *mut php_libxml_node_object,
        docp: xmlDocPtr,
    ) -> ::core::ffi::c_uint;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn php_dom_libxml_private_data_header(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_libxml_private_data_header;
    fn php_dom_ns_mapper_from_private(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_private_data_create() -> *mut php_dom_private_data;
    fn php_dom_private_data_destroy(data: *mut php_dom_private_data);
    static mut dom_html_document_class_entry: *mut zend_class_entry;
    static mut dom_xml_document_class_entry: *mut zend_class_entry;
    static mut dom_documenttype_class_entry: *mut zend_class_entry;
    static mut dom_modern_documenttype_class_entry: *mut zend_class_entry;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *const xmlChar,
        prefix_len: size_t,
        uri: *mut zend_string,
    ) -> xmlNsPtr;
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
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlURI {
    pub scheme: *mut ::core::ffi::c_char,
    pub opaque: *mut ::core::ffi::c_char,
    pub authority: *mut ::core::ffi::c_char,
    pub server: *mut ::core::ffi::c_char,
    pub user: *mut ::core::ffi::c_char,
    pub port: ::core::ffi::c_int,
    pub path: *mut ::core::ffi::c_char,
    pub query: *mut ::core::ffi::c_char,
    pub fragment: *mut ::core::ffi::c_char,
    pub cleanup: ::core::ffi::c_int,
    pub query_raw: *mut ::core::ffi::c_char,
}
pub type xmlURI = _xmlURI;
pub type xmlURIPtr = *mut xmlURI;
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
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMImplementation_hasFeature(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut feature: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut version: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"SS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut feature,
        &raw mut version,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if dom_has_feature(feature, version)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMImplementation_createDocumentType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut doctype: *mut xmlDtd = ::core::ptr::null_mut::<xmlDtd>();
    let mut name_len: size_t = 0 as size_t;
    let mut publicid_len: size_t = 0 as size_t;
    let mut systemid_len: size_t = 0 as size_t;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut publicid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut systemid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pch1: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut pch2: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut uri: xmlURIPtr = ::core::ptr::null_mut::<xmlURI>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut publicid,
        &raw mut publicid_len,
        &raw mut systemid,
        &raw mut systemid_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_positive(publicid_len) {
        pch1 = publicid as *mut xmlChar;
    }
    if php_zend_type_core::value_is_positive(systemid_len) {
        pch2 = systemid as *mut xmlChar;
    }
    if !strstr(name, b"%00\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"URI must not contain percent-encoded NUL bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    uri = xmlParseURI(name);
    if php_zend_type_core::ptr_is_present(uri.is_null()) && php_zend_type_core::ptr_is_present((*uri).opaque.is_null()) {
        localname = xmlStrdup((*uri).opaque as *mut xmlChar);
        if !xmlStrchr(localname, ':' as i32 as xmlChar).is_null() {
            php_dom_throw_error(NAMESPACE_ERR, true_0 != 0);
            xmlFreeURI(uri);
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        localname = xmlStrdup(name as *mut xmlChar);
    }
    if php_zend_type_core::ptr_is_present(uri.is_null()) {
        xmlFreeURI(uri);
    }
    doctype = xmlCreateIntSubset(
        ::core::ptr::null_mut::<xmlDoc>(),
        localname,
        pch1,
        pch2,
    ) as *mut xmlDtd;
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_absent(doctype.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(
        doctype as xmlNodePtr,
        return_value,
        ::core::ptr::null_mut::<dom_object>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Implementation_createDocumentType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut name_len: size_t = 0;
    let mut publicid_len: size_t = 0 as size_t;
    let mut systemid_len: size_t = 0 as size_t;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut publicid: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut systemid: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ppp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut publicid,
        &raw mut publicid_len,
        &raw mut systemid,
        &raw mut systemid_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if xmlValidateQName(name as *mut xmlChar, 0 as ::core::ffi::c_int)
        != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(NAMESPACE_ERR, true_0 != 0);
        return;
    }
    let mut doctype: xmlDtdPtr = xmlCreateIntSubset(
        ::core::ptr::null_mut::<xmlDoc>(),
        name as *mut xmlChar,
        if php_zend_type_core::value_is_nonzero(publicid_len) {
            publicid as *mut xmlChar
        } else {
            ::core::ptr::null_mut::<xmlChar>()
        },
        if php_zend_type_core::value_is_nonzero(systemid_len) {
            systemid as *mut xmlChar
        } else {
            ::core::ptr::null_mut::<xmlChar>()
        },
    );
    if php_zend_type_core::ptr_is_absent(doctype.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_instantiate_object_helper(
        return_value,
        dom_modern_documenttype_class_entry,
        doctype as xmlNodePtr,
        ::core::ptr::null_mut::<dom_object>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMImplementation_createDocument(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut doctype: xmlDtdPtr = ::core::ptr::null_mut::<xmlDtd>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut errorcode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut uri_len: size_t = 0 as size_t;
    let mut name_len: size_t = 0 as size_t;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut localname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut doctobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!sO!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut uri_len,
        &raw mut name,
        &raw mut name_len,
        &raw mut node,
        dom_documenttype_class_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        doctobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*doctobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*doctobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        doctype = (*((*doctobj).ptr as *mut php_libxml_node_ptr)).node as xmlDtdPtr;
        if (*doctype).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_TYPE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_argument_value_error(
                3 as uint32_t,
                b"is an invalid DocumentType object\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if php_zend_type_core::ptr_is_present((*doctype).doc.is_null()) {
            php_dom_throw_error(WRONG_DOCUMENT_ERR, true_0 != 0);
            return;
        }
    } else {
        doctobj = ::core::ptr::null_mut::<dom_object>();
    }
    if php_zend_type_core::value_is_positive(name_len) {
        errorcode = dom_check_qname(
            name,
            &raw mut localname,
            &raw mut prefix,
            1 as ::core::ffi::c_int,
            name_len as ::core::ffi::c_int,
        );
        if errorcode == 0 as ::core::ffi::c_int && php_zend_type_core::value_is_positive(uri_len)
            && {
                nsptr = xmlNewNs(
                    ::core::ptr::null_mut::<xmlNode>(),
                    uri as *mut xmlChar,
                    prefix as *mut xmlChar,
                );
                php_zend_type_core::ptr_is_absent(nsptr.is_null())
            }
        {
            errorcode = NAMESPACE_ERR as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    }
    if errorcode != 0 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present(localname.is_null()) {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
        }
        php_dom_throw_error(errorcode as dom_exception_code, true_0 != 0);
        return;
    }
    docp = xmlNewDoc(::core::ptr::null::<xmlChar>()) as *mut xmlDoc;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        if php_zend_type_core::ptr_is_present(localname.is_null()) {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
        }
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    if php_zend_type_core::ptr_is_present(doctype.is_null()) {
        (*docp).intSubset = doctype as *mut _xmlDtd;
        (*doctype).parent = docp as *mut _xmlDoc;
        (*doctype).doc = docp as *mut _xmlDoc;
        (*docp).children = doctype as xmlNodePtr as *mut _xmlNode;
        (*docp).last = doctype as xmlNodePtr as *mut _xmlNode;
    }
    if php_zend_type_core::ptr_is_present(localname.is_null()) {
        nodep = xmlNewDocNode(
            docp as xmlDocPtr,
            nsptr,
            localname as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        ) as *mut xmlNode;
        if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
            if php_zend_type_core::ptr_is_present(doctype.is_null()) {
                (*docp).intSubset = ::core::ptr::null_mut::<_xmlDtd>();
                (*doctype).parent = ::core::ptr::null_mut::<_xmlDoc>();
                (*doctype).doc = ::core::ptr::null_mut::<_xmlDoc>();
                (*docp).children = ::core::ptr::null_mut::<_xmlNode>();
                (*docp).last = ::core::ptr::null_mut::<_xmlNode>();
            }
            xmlFreeDoc(docp as xmlDocPtr);
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return;
        }
        (*nodep).nsDef = nsptr as *mut xmlNs;
        xmlDocSetRootElement(docp as xmlDocPtr, nodep as xmlNodePtr);
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    }
    php_dom_create_object(
        docp as xmlNodePtr,
        return_value,
        ::core::ptr::null_mut::<dom_object>(),
    );
    if php_zend_type_core::ptr_is_present(doctobj.is_null()) {
        (*doctobj).document = (*((*((*docp)._private as *mut php_libxml_node_ptr))
            ._private as *mut dom_object))
            .document;
        php_libxml_increment_doc_ref(
            doctobj as *mut php_libxml_node_object,
            docp as xmlDocPtr,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Implementation_createDocument(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut current_block: u64;
    let mut dtd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut doctype: xmlDtdPtr = ::core::ptr::null_mut::<xmlDtd>();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut qualified_name: *mut zend_string = zend_empty_string as *mut zend_string;
    let mut doctobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P!P|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut qualified_name,
        &raw mut dtd,
        dom_modern_documenttype_class_entry,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(dtd.is_null()) {
        doctobj = php_dom_obj_from_obj((*dtd).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*doctobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*doctobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        doctype = (*((*doctobj).ptr as *mut php_libxml_node_ptr)).node as xmlDtdPtr;
    }
    let mut document: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut private_data: *mut php_dom_private_data = php_dom_private_data_create();
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_ns_mapper_from_private(
        private_data,
    );
    document = xmlNewDoc(
        b"1.0\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_absent(document.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block = 10242585452487516661;
    } else {
        (*document).encoding = xmlStrdup(
            b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
        element = ::core::ptr::null_mut::<xmlNode>();
        if php_zend_type_core::value_is_nonzero((*qualified_name).len) {
            let mut errorcode: ::core::ffi::c_int = dom_validate_and_extract(
                uri,
                qualified_name,
                &raw mut localname,
                &raw mut prefix,
            );
            if (errorcode == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
                    ns_mapper as *mut php_dom_libxml_ns_mapper,
                    prefix,
                    xmlStrlen(prefix) as size_t,
                    uri,
                );
                element = xmlNewDocNode(
                    document,
                    ns,
                    localname,
                    ::core::ptr::null::<xmlChar>(),
                );
                if php_zend_type_core::ptr_is_absent(element.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block = 10242585452487516661;
                } else {
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(localname as *mut ::core::ffi::c_void);
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(prefix as *mut ::core::ffi::c_void);
                    localname = ::core::ptr::null_mut::<xmlChar>();
                    prefix = ::core::ptr::null_mut::<xmlChar>();
                    current_block = 17281240262373992796;
                }
            } else {
                php_dom_throw_error(errorcode as dom_exception_code, true_0 != 0);
                current_block = 10941424102311839435;
            }
        } else {
            current_block = 17281240262373992796;
        }
        match current_block {
            10941424102311839435 => {}
            10242585452487516661 => {}
            _ => {
                intern = php_dom_instantiate_object_helper(
                    return_value,
                    dom_xml_document_class_entry,
                    document as xmlNodePtr,
                    ::core::ptr::null_mut::<dom_object>(),
                );
                dom_set_xml_class((*intern).document);
                (*(*intern).document).private_data = php_dom_libxml_private_data_header(
                    private_data,
                ) as *mut php_libxml_private_data_header;
                if php_zend_type_core::ptr_is_present(doctype.is_null()) {
                    php_dom_adopt_node(doctype as xmlNodePtr, intern, document);
                    xmlAddChild(document as xmlNodePtr, doctype as xmlNodePtr);
                    (*doctype).doc = document as *mut _xmlDoc;
                    (*document).intSubset = doctype as *mut _xmlDtd;
                }
                if php_zend_type_core::ptr_is_present(element.is_null()) {
                    xmlAddChild(document as xmlNodePtr, element);
                }
                return;
            }
        }
    }
    match current_block {
        10242585452487516661 => {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        }
        _ => {}
    }
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    xmlFreeDoc(document);
    php_dom_private_data_destroy(private_data);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Implementation_createHTMLDocument(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut title: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut title_len: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|p!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut title,
        &raw mut title_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    let mut doc: xmlDocPtr = php_dom_create_html_doc();
    if php_zend_type_core::ptr_is_absent(doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    (*doc).encoding = xmlStrdup(
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    );
    let mut dtd: xmlDtdPtr = xmlCreateIntSubset(
        doc,
        b"html\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
        ::core::ptr::null::<xmlChar>(),
    );
    let mut private_data: *mut php_dom_private_data = php_dom_private_data_create();
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_ns_mapper_from_private(
        private_data,
    );
    let mut html_ns: xmlNsPtr = php_dom_libxml_ns_mapper_ensure_html_ns(
        ns_mapper as *mut php_dom_libxml_ns_mapper,
    );
    let mut html_element: xmlNodePtr = xmlNewDocRawNode(
        doc,
        html_ns,
        b"html\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(doc as xmlNodePtr, html_element);
    let mut head_element: xmlNodePtr = xmlNewDocRawNode(
        doc,
        html_ns,
        b"head\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(html_element, head_element);
    let mut title_element: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(title.is_null()) {
        title_element = xmlNewDocRawNode(
            doc,
            html_ns,
            b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            title as *mut xmlChar,
        );
        xmlAddChild(head_element, title_element);
    }
    let mut body_element: xmlNodePtr = xmlNewDocRawNode(
        doc,
        html_ns,
        b"body\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(html_element, body_element);
    if (php_zend_type_core::ptr_is_absent(dtd.is_null()) || php_zend_type_core::ptr_is_absent(html_element.is_null()) || php_zend_type_core::ptr_is_absent(head_element.is_null())
        || php_zend_type_core::ptr_is_present(title.is_null()) && php_zend_type_core::ptr_is_absent(title_element.is_null()) || php_zend_type_core::ptr_is_absent(body_element.is_null()))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        xmlFreeDoc(doc);
        php_dom_private_data_destroy(private_data);
        return;
    }
    let mut intern: *mut dom_object = php_dom_instantiate_object_helper(
        return_value,
        dom_html_document_class_entry,
        doc as xmlNodePtr,
        ::core::ptr::null_mut::<dom_object>(),
    );
    dom_set_xml_class((*intern).document);
    (*(*intern).document).private_data = php_dom_libxml_private_data_header(private_data)
        as *mut php_libxml_private_data_header;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
