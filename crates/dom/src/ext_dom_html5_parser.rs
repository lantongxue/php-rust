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
pub struct _xmlAutomataState {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlAutomata {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlValidState {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_css {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_form_element {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_body_element {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_head_element {
    _private: [u8; 0],
}
extern "C" {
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn php_dom_create_html_doc() -> xmlDocPtr;
    fn xmlCreateIntSubset(
        doc: xmlDocPtr,
        name: *const xmlChar,
        ExternalID: *const xmlChar,
        SystemID: *const xmlChar,
    ) -> xmlDtdPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlFreeProp(cur: xmlAttrPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocTextLen(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlNewDocComment(doc: xmlDocPtr, content: *const xmlChar) -> xmlNodePtr;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlDictLookup(
        dict: xmlDictPtr,
        name: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> *const xmlChar;
    fn xmlAddID(
        ctxt: xmlValidCtxtPtr,
        doc: xmlDocPtr,
        value: *const xmlChar,
        attr: xmlAttrPtr,
    ) -> xmlIDPtr;
    static mut xmlMalloc: xmlMallocFunc;
    static xmlStringText: [xmlChar; 0];
    fn php_dom_ns_mapper_from_private(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_add_templated_content(
        private_data: *mut php_dom_private_data,
        template_node: *const xmlNode,
        fragment: xmlNodePtr,
    );
    fn php_dom_remove_templated_content_in_subtree(
        private_data: *mut php_dom_private_data,
        base: xmlNodePtr,
    );
    fn dom_add_element_ns_hook(
        private_data: *mut php_dom_private_data,
        element: xmlNodePtr,
    );
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_mathml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_svg_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xlink_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_ensure_prefixless_xmlns_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *mut zend_string,
        uri: *mut zend_string,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *const ::core::ffi::c_char,
        uri: *const ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn lxb_dom_attr_data_by_id(
        hash: *mut lexbor_hash_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_attr_qualified_name(
        attr: *mut lxb_dom_attr_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_push_wo_cls(
        array: *mut lexbor_array_obj_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lxb_dom_element_qualified_name(
        element: *mut lxb_dom_element_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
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
pub type ptrdiff_t = isize;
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
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlValidCtxt = _xmlValidCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlValidCtxt {
    pub userData: *mut ::core::ffi::c_void,
    pub error: xmlValidityErrorFunc,
    pub warning: xmlValidityWarningFunc,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub finishDtd: ::core::ffi::c_uint,
    pub doc: xmlDocPtr,
    pub valid: ::core::ffi::c_int,
    pub vstate: *mut xmlValidState,
    pub vstateNr: ::core::ffi::c_int,
    pub vstateMax: ::core::ffi::c_int,
    pub vstateTab: *mut xmlValidState,
    pub am: xmlAutomataPtr,
    pub state: xmlAutomataStatePtr,
}
pub type xmlAutomataStatePtr = *mut xmlAutomataState;
pub type xmlAutomataState = _xmlAutomataState;
pub type xmlAutomataPtr = *mut xmlAutomata;
pub type xmlAutomata = _xmlAutomata;
pub type xmlValidState = _xmlValidState;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlValidityWarningFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlValidityErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlID {
    pub next: *mut _xmlID,
    pub value: *const xmlChar,
    pub attr: xmlAttrPtr,
    pub name: *const xmlChar,
    pub lineno: ::core::ffi::c_int,
    pub doc: *mut _xmlDoc,
}
pub type xmlID = _xmlID;
pub type xmlIDPtr = *mut xmlID;
pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
pub type xmlMallocFunc = Option<
    unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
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
pub struct lxb_html_tokenizer {
    pub state: lxb_html_tokenizer_state_f,
    pub state_return: lxb_html_tokenizer_state_f,
    pub callback_token_done: lxb_html_tokenizer_token_f,
    pub callback_token_ctx: *mut ::core::ffi::c_void,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub attrs_mraw: *mut lexbor_mraw_t,
    pub mraw: *mut lexbor_mraw_t,
    pub token: *mut lxb_html_token_t,
    pub dobj_token: *mut lexbor_dobject_t,
    pub dobj_token_attr: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub tree: *mut lxb_html_tree_t,
    pub markup: *const lxb_char_t,
    pub temp: *const lxb_char_t,
    pub tmp_tag_id: lxb_tag_id_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub begin: *const lxb_char_t,
    pub last: *const lxb_char_t,
    pub current_line: size_t,
    pub current_column: size_t,
    pub entity: *const lexbor_sbst_entry_static_t,
    pub entity_match: *const lexbor_sbst_entry_static_t,
    pub entity_start: uintptr_t,
    pub entity_end: uintptr_t,
    pub entity_length: uint32_t,
    pub entity_number: uint32_t,
    pub is_attribute: bool,
    pub opt: lxb_html_tokenizer_opt_t,
    pub status: lxb_status_t,
    pub is_eof: bool,
    pub utf8_buf: [lxb_char_t; 4],
    pub utf8_buf_len: ::core::ffi::c_uint,
    pub base: *mut lxb_html_tokenizer_t,
    pub ref_count: size_t,
}
pub type lxb_html_tokenizer_t = lxb_html_tokenizer;
pub type lxb_html_tokenizer_opt_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
}
pub type lxb_tag_id_t = uintptr_t;
pub type lxb_html_tree_t = lxb_html_tree;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree {
    pub tkz_ref: *mut lxb_html_tokenizer_t,
    pub document: *mut lxb_html_document_t,
    pub fragment: *mut lxb_dom_node_t,
    pub form: *mut lxb_html_form_element_t,
    pub open_elements: *mut lexbor_array_t,
    pub active_formatting: *mut lexbor_array_t,
    pub template_insertion_modes: *mut lexbor_array_obj_t,
    pub pending_table: lxb_html_tree_pending_table_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: lxb_html_tree_insertion_mode_f,
    pub original_mode: lxb_html_tree_insertion_mode_f,
    pub before_append_attr: lxb_html_tree_append_attr_f,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lxb_html_tree_append_attr_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tree_t,
        *mut lxb_dom_attr_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_dom_attr_t = lxb_dom_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub value: *mut lexbor_str_t,
    pub owner: *mut lxb_dom_element_t,
    pub next: *mut lxb_dom_attr_t,
    pub prev: *mut lxb_dom_attr_t,
}
pub type lxb_dom_element_t = lxb_dom_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_element {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub is_value: *mut lexbor_str_t,
    pub first_attr: *mut lxb_dom_attr_t,
    pub last_attr: *mut lxb_dom_attr_t,
    pub attr_id: *mut lxb_dom_attr_t,
    pub attr_class: *mut lxb_dom_attr_t,
    pub style: *mut lexbor_avl_node_t,
    pub list: *mut ::core::ffi::c_void,
    pub custom_state: lxb_dom_element_custom_state_t,
}
pub type lxb_dom_element_custom_state_t = ::core::ffi::c_uint;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM: lxb_dom_element_custom_state_t = 3;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED: lxb_dom_element_custom_state_t = 2;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_FAILED: lxb_dom_element_custom_state_t = 1;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED: lxb_dom_element_custom_state_t = 0;
pub type lexbor_avl_node_t = lexbor_avl_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl_node {
    pub type_0: size_t,
    pub height: ::core::ffi::c_short,
    pub value: *mut ::core::ffi::c_void,
    pub left: *mut lexbor_avl_node_t,
    pub right: *mut lexbor_avl_node_t,
    pub parent: *mut lexbor_avl_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_node_t = lxb_dom_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node {
    pub event_target: lxb_dom_event_target_t,
    pub local_name: uintptr_t,
    pub prefix: uintptr_t,
    pub ns: uintptr_t,
    pub owner_document: *mut lxb_dom_document_t,
    pub next: *mut lxb_dom_node_t,
    pub prev: *mut lxb_dom_node_t,
    pub parent: *mut lxb_dom_node_t,
    pub first_child: *mut lxb_dom_node_t,
    pub last_child: *mut lxb_dom_node_t,
    pub user: *mut ::core::ffi::c_void,
    pub type_0: lxb_dom_node_type_t,
    pub line: size_t,
}
pub type lxb_dom_node_type_t = ::core::ffi::c_uint;
pub const LXB_DOM_NODE_TYPE_LAST_ENTRY: lxb_dom_node_type_t = 15;
pub const LXB_DOM_NODE_TYPE_SHADOW_ROOT: lxb_dom_node_type_t = 14;
pub const LXB_DOM_NODE_TYPE_CHARACTER_DATA: lxb_dom_node_type_t = 13;
pub const LXB_DOM_NODE_TYPE_NOTATION: lxb_dom_node_type_t = 12;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT: lxb_dom_node_type_t = 11;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_TYPE: lxb_dom_node_type_t = 10;
pub const LXB_DOM_NODE_TYPE_DOCUMENT: lxb_dom_node_type_t = 9;
pub const LXB_DOM_NODE_TYPE_COMMENT: lxb_dom_node_type_t = 8;
pub const LXB_DOM_NODE_TYPE_PROCESSING_INSTRUCTION: lxb_dom_node_type_t = 7;
pub const LXB_DOM_NODE_TYPE_ENTITY: lxb_dom_node_type_t = 6;
pub const LXB_DOM_NODE_TYPE_ENTITY_REFERENCE: lxb_dom_node_type_t = 5;
pub const LXB_DOM_NODE_TYPE_CDATA_SECTION: lxb_dom_node_type_t = 4;
pub const LXB_DOM_NODE_TYPE_TEXT: lxb_dom_node_type_t = 3;
pub const LXB_DOM_NODE_TYPE_ATTRIBUTE: lxb_dom_node_type_t = 2;
pub const LXB_DOM_NODE_TYPE_ELEMENT: lxb_dom_node_type_t = 1;
pub const LXB_DOM_NODE_TYPE_UNDEF: lxb_dom_node_type_t = 0;
pub type lxb_dom_document_t = lxb_dom_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document {
    pub node: lxb_dom_node_t,
    pub compat_mode: lxb_dom_document_cmode_t,
    pub type_0: lxb_dom_document_dtype_t,
    pub doctype: *mut lxb_dom_document_type_t,
    pub element: *mut lxb_dom_element_t,
    pub create_interface: lxb_dom_interface_create_f,
    pub clone_interface: lxb_dom_interface_clone_f,
    pub destroy_interface: lxb_dom_interface_destroy_f,
    pub node_cb: *const lxb_dom_document_node_cb_t,
    pub mraw: *mut lexbor_mraw_t,
    pub text: *mut lexbor_mraw_t,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub prefix: *mut lexbor_hash_t,
    pub ns: *mut lexbor_hash_t,
    pub parser: *mut ::core::ffi::c_void,
    pub user: *mut ::core::ffi::c_void,
    pub css: *mut lxb_dom_document_css_t,
    pub tags_inherited: bool,
    pub ns_inherited: bool,
    pub scripting: bool,
}
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lexbor_hash_t = lexbor_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash {
    pub entries: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub table: *mut *mut lexbor_hash_entry_t,
    pub table_size: size_t,
    pub struct_size: size_t,
}
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed_16,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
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
pub struct lxb_dom_document_node_cb_t {
    pub insert: lxb_dom_node_cb_insert_f,
    pub remove: lxb_dom_node_cb_remove_f,
    pub destroy: lxb_dom_node_cb_destroy_f,
    pub set_value: lxb_dom_node_cb_set_value_f,
}
pub type lxb_dom_node_cb_set_value_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t, *const lxb_char_t, size_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_destroy_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_remove_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_insert_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_interface_destroy_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_t = ();
pub type lxb_dom_interface_clone_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_create_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        lxb_tag_id_t,
        lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_type {
    pub node: lxb_dom_node_t,
    pub name: lxb_dom_attr_id_t,
    pub public_id: lexbor_str_t,
    pub system_id: lexbor_str_t,
}
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
pub type lxb_html_tree_insertion_mode_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_t {
    pub begin: *const lxb_char_t,
    pub end: *const lxb_char_t,
    pub line: size_t,
    pub column: size_t,
    pub text_start: *const lxb_char_t,
    pub text_end: *const lxb_char_t,
    pub attr_first: *mut lxb_html_token_attr_t,
    pub attr_last: *mut lxb_html_token_attr_t,
    pub base_element: *mut ::core::ffi::c_void,
    pub null_count: size_t,
    pub tag_id: lxb_tag_id_t,
    pub type_0: lxb_html_token_type_t,
}
pub type lxb_html_token_type_t = ::core::ffi::c_int;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_attr {
    pub name_begin: *const lxb_char_t,
    pub name_end: *const lxb_char_t,
    pub value_begin: *const lxb_char_t,
    pub value_end: *const lxb_char_t,
    pub name: *const lxb_dom_attr_data_t,
    pub value: *mut lxb_char_t,
    pub value_size: size_t,
    pub next: *mut lxb_html_token_attr_t,
    pub prev: *mut lxb_html_token_attr_t,
    pub type_0: lxb_html_token_attr_type_t,
}
pub type lxb_html_token_attr_type_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_pending_table_t {
    pub text_list: *mut lexbor_array_obj_t,
    pub have_non_ws: bool,
}
pub type lxb_html_form_element_t = lxb_html_form_element;
pub type lxb_html_document_t = lxb_html_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document {
    pub dom_document: lxb_dom_document_t,
    pub iframe_srcdoc: *mut ::core::ffi::c_void,
    pub head: *mut lxb_html_head_element_t,
    pub body: *mut lxb_html_body_element_t,
    pub parse_cb: *const lxb_html_document_parse_cb_t,
    pub done: lxb_html_document_done_cb_f,
    pub ready_state: lxb_html_document_ready_state_t,
    pub opt: lxb_html_document_opt_t,
}
pub type lxb_html_document_opt_t = ::core::ffi::c_uint;
pub type lxb_html_document_ready_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_DOCUMENT_READY_STATE_COMPLETE: lxb_html_document_ready_state_t = 3;
pub const LXB_HTML_DOCUMENT_READY_STATE_INTERACTIVE: lxb_html_document_ready_state_t = 2;
pub const LXB_HTML_DOCUMENT_READY_STATE_LOADING: lxb_html_document_ready_state_t = 1;
pub const LXB_HTML_DOCUMENT_READY_STATE_UNDEF: lxb_html_document_ready_state_t = 0;
pub type lxb_html_document_done_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_document_t) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document_parse_cb_t {
    pub script: lxb_html_document_parse_cb_f,
    pub style: lxb_html_document_parse_cb_f,
}
pub type lxb_html_document_parse_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_tokenizer_token_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *mut lxb_html_token_t,
        *mut ::core::ffi::c_void,
    ) -> *mut lxb_html_token_t,
>;
pub type lxb_html_tokenizer_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *const lxb_char_t,
        *const lxb_char_t,
    ) -> *const lxb_char_t,
>;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_17 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_17 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_17 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_17 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_17 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_17 = 193;
pub const LXB_TAG_U: C2RustUnnamed_17 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_17 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_17 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_17 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_17 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_17 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_17 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_17 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_17 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_17 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_17 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_17 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_17 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_17 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_17 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_17 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_17 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_17 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_17 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_17 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_17 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_17 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_17 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_17 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_17 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_17 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_17 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_17 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_17 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_17 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_17 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_17 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_17 = 160;
pub const LXB_TAG_S: C2RustUnnamed_17 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_17 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_17 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_17 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_17 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_17 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_17 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_17 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_17 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_17 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_17 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_17 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_17 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_17 = 146;
pub const LXB_TAG_P: C2RustUnnamed_17 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_17 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_17 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_17 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_17 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_17 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_17 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_17 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_17 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_17 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_17 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_17 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_17 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_17 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_17 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_17 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_17 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_17 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_17 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_17 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_17 = 125;
pub const LXB_TAG_META: C2RustUnnamed_17 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_17 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_17 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_17 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_17 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_17 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_17 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_17 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_17 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_17 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_17 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_17 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_17 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_17 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_17 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_17 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_17 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_17 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_17 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_17 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_17 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_17 = 103;
pub const LXB_TAG_I: C2RustUnnamed_17 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_17 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_17 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_17 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_17 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_17 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_17 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_17 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_17 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_17 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_17 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_17 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_17 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_17 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_17 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_17 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_17 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_17 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_17 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_17 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_17 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_17 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_17 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_17 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_17 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_17 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_17 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_17 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_17 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_17 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_17 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_17 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_17 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_17 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_17 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_17 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_17 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_17 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_17 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_17 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_17 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_17 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_17 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_17 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_17 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_17 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_17 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_17 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_17 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_17 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_17 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_17 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_17 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_17 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_17 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_17 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_17 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_17 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_17 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_17 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_17 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_17 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_17 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_17 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_17 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_17 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_17 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_17 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_17 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_17 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_17 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_17 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_17 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_17 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_17 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_17 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_17 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_17 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_17 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_17 = 23;
pub const LXB_TAG_B: C2RustUnnamed_17 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_17 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_17 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_17 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_17 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_17 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_17 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_17 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_17 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_17 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_17 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_17 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_17 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_17 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_17 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_17 = 7;
pub const LXB_TAG_A: C2RustUnnamed_17 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_17 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_17 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_17 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_17 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_17 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_17 = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_18 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_18 = 7;
pub const LXB_NS_XML: C2RustUnnamed_18 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_18 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_18 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_18 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_18 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_18 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_18 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_fragment {
    pub node: lxb_dom_node_t,
    pub host: *mut lxb_dom_element_t,
}
pub type lxb_dom_document_fragment_t = lxb_dom_document_fragment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_character_data {
    pub node: lxb_dom_node_t,
    pub data: lexbor_str_t,
}
pub type lxb_dom_character_data_t = lxb_dom_character_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_text {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_text_t = lxb_dom_text;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_comment {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_comment_t = lxb_dom_comment;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_19 = 37;
pub const LXB_DOM_ATTR_WIDTH: C2RustUnnamed_19 = 36;
pub const LXB_DOM_ATTR_TYPE: C2RustUnnamed_19 = 35;
pub const LXB_DOM_ATTR_TITLE: C2RustUnnamed_19 = 34;
pub const LXB_DOM_ATTR_SYSTEM: C2RustUnnamed_19 = 33;
pub const LXB_DOM_ATTR_STYLE: C2RustUnnamed_19 = 32;
pub const LXB_DOM_ATTR_SRC: C2RustUnnamed_19 = 31;
pub const LXB_DOM_ATTR_SLOT: C2RustUnnamed_19 = 30;
pub const LXB_DOM_ATTR_SIZE: C2RustUnnamed_19 = 29;
pub const LXB_DOM_ATTR_SELECTED: C2RustUnnamed_19 = 28;
pub const LXB_DOM_ATTR_SCHEME: C2RustUnnamed_19 = 27;
pub const LXB_DOM_ATTR_REQUIRED: C2RustUnnamed_19 = 26;
pub const LXB_DOM_ATTR_READONLY: C2RustUnnamed_19 = 25;
pub const LXB_DOM_ATTR_PUBLIC: C2RustUnnamed_19 = 24;
pub const LXB_DOM_ATTR_POOL: C2RustUnnamed_19 = 23;
pub const LXB_DOM_ATTR_PLACEHOLDER: C2RustUnnamed_19 = 22;
pub const LXB_DOM_ATTR_MULTIPLE: C2RustUnnamed_19 = 21;
pub const LXB_DOM_ATTR_MAXLENGTH: C2RustUnnamed_19 = 20;
pub const LXB_DOM_ATTR_IS: C2RustUnnamed_19 = 19;
pub const LXB_DOM_ATTR_ID: C2RustUnnamed_19 = 18;
pub const LXB_DOM_ATTR_HTTP_EQUIV: C2RustUnnamed_19 = 17;
pub const LXB_DOM_ATTR_HTML: C2RustUnnamed_19 = 16;
pub const LXB_DOM_ATTR_HREF: C2RustUnnamed_19 = 15;
pub const LXB_DOM_ATTR_HOVER: C2RustUnnamed_19 = 14;
pub const LXB_DOM_ATTR_HEIGHT: C2RustUnnamed_19 = 13;
pub const LXB_DOM_ATTR_FOR: C2RustUnnamed_19 = 12;
pub const LXB_DOM_ATTR_FOCUS: C2RustUnnamed_19 = 11;
pub const LXB_DOM_ATTR_FACE: C2RustUnnamed_19 = 10;
pub const LXB_DOM_ATTR_DISABLED: C2RustUnnamed_19 = 9;
pub const LXB_DOM_ATTR_DIR: C2RustUnnamed_19 = 8;
pub const LXB_DOM_ATTR_CONTENT: C2RustUnnamed_19 = 7;
pub const LXB_DOM_ATTR_COLOR: C2RustUnnamed_19 = 6;
pub const LXB_DOM_ATTR_CLASS: C2RustUnnamed_19 = 5;
pub const LXB_DOM_ATTR_CHECKED: C2RustUnnamed_19 = 4;
pub const LXB_DOM_ATTR_CHARSET: C2RustUnnamed_19 = 3;
pub const LXB_DOM_ATTR_ALT: C2RustUnnamed_19 = 2;
pub const LXB_DOM_ATTR_ACTIVE: C2RustUnnamed_19 = 1;
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_19 = 0;
pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_ERROR_LAST_ENTRY: lxb_html_tokenizer_error_id_t = 49;
pub const LXB_HTML_TOKENIZER_ERROR_UNNACHRE: lxb_html_tokenizer_error_id_t = 48;
pub const LXB_HTML_TOKENIZER_ERROR_UNSOINTA: lxb_html_tokenizer_error_id_t = 47;
pub const LXB_HTML_TOKENIZER_ERROR_UNQUMAINOFTANA: lxb_html_tokenizer_error_id_t = 46;
pub const LXB_HTML_TOKENIZER_ERROR_UNNUCH: lxb_html_tokenizer_error_id_t = 45;
pub const LXB_HTML_TOKENIZER_ERROR_UNEQSIBEATNA: lxb_html_tokenizer_error_id_t = 44;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINUNATVA: lxb_html_tokenizer_error_id_t = 43;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINATNA: lxb_html_tokenizer_error_id_t = 42;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHAFDOSYID: lxb_html_tokenizer_error_id_t = 41;
pub const LXB_HTML_TOKENIZER_ERROR_SUININST: lxb_html_tokenizer_error_id_t = 40;
pub const LXB_HTML_TOKENIZER_ERROR_SUCHRE: lxb_html_tokenizer_error_id_t = 39;
pub const LXB_HTML_TOKENIZER_ERROR_NUCHRE: lxb_html_tokenizer_error_id_t = 38;
pub const LXB_HTML_TOKENIZER_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tokenizer_error_id_t = 37;
pub const LXB_HTML_TOKENIZER_ERROR_NOININST: lxb_html_tokenizer_error_id_t = 36;
pub const LXB_HTML_TOKENIZER_ERROR_NOCHRE: lxb_html_tokenizer_error_id_t = 35;
pub const LXB_HTML_TOKENIZER_ERROR_NECO: lxb_html_tokenizer_error_id_t = 34;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID: lxb_html_tokenizer_error_id_t = 33;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEAT: lxb_html_tokenizer_error_id_t = 32;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDONA: lxb_html_tokenizer_error_id_t = 31;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE: lxb_html_tokenizer_error_id_t = 30;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE: lxb_html_tokenizer_error_id_t = 29;
pub const LXB_HTML_TOKENIZER_ERROR_MISEAFCHRE: lxb_html_tokenizer_error_id_t = 28;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID: lxb_html_tokenizer_error_id_t = 27;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID: lxb_html_tokenizer_error_id_t = 26;
pub const LXB_HTML_TOKENIZER_ERROR_MIENTANA: lxb_html_tokenizer_error_id_t = 25;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOSYID: lxb_html_tokenizer_error_id_t = 24;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOPUID: lxb_html_tokenizer_error_id_t = 23;
pub const LXB_HTML_TOKENIZER_ERROR_MIDONA: lxb_html_tokenizer_error_id_t = 22;
pub const LXB_HTML_TOKENIZER_ERROR_MIATVA: lxb_html_tokenizer_error_id_t = 21;
pub const LXB_HTML_TOKENIZER_ERROR_INFICHOFTANA: lxb_html_tokenizer_error_id_t = 20;
pub const LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA: lxb_html_tokenizer_error_id_t = 19;
pub const LXB_HTML_TOKENIZER_ERROR_INOPCO: lxb_html_tokenizer_error_id_t = 18;
pub const LXB_HTML_TOKENIZER_ERROR_INCLCO: lxb_html_tokenizer_error_id_t = 17;
pub const LXB_HTML_TOKENIZER_ERROR_EOINTA: lxb_html_tokenizer_error_id_t = 16;
pub const LXB_HTML_TOKENIZER_ERROR_EOINSCHTCOLITE: lxb_html_tokenizer_error_id_t = 15;
pub const LXB_HTML_TOKENIZER_ERROR_EOINDO: lxb_html_tokenizer_error_id_t = 14;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCO: lxb_html_tokenizer_error_id_t = 13;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCD: lxb_html_tokenizer_error_id_t = 12;
pub const LXB_HTML_TOKENIZER_ERROR_EOBETANA: lxb_html_tokenizer_error_id_t = 11;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWITRSO: lxb_html_tokenizer_error_id_t = 10;
pub const LXB_HTML_TOKENIZER_ERROR_DUAT: lxb_html_tokenizer_error_id_t = 9;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWIAT: lxb_html_tokenizer_error_id_t = 8;
pub const LXB_HTML_TOKENIZER_ERROR_COCHRE: lxb_html_tokenizer_error_id_t = 7;
pub const LXB_HTML_TOKENIZER_ERROR_COCHININST: lxb_html_tokenizer_error_id_t = 6;
pub const LXB_HTML_TOKENIZER_ERROR_CHREOUUNRA: lxb_html_tokenizer_error_id_t = 5;
pub const LXB_HTML_TOKENIZER_ERROR_CDINHTCO: lxb_html_tokenizer_error_id_t = 4;
pub const LXB_HTML_TOKENIZER_ERROR_ABOFDIINNUCHRE: lxb_html_tokenizer_error_id_t = 3;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOSYID: lxb_html_tokenizer_error_id_t = 2;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOPUID: lxb_html_tokenizer_error_id_t = 1;
pub const LXB_HTML_TOKENIZER_ERROR_ABCLOFEMCO: lxb_html_tokenizer_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_html_tokenizer_error_id_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_template_element {
    pub element: lxb_html_element_t,
    pub content: *mut lxb_dom_document_fragment_t,
}
pub type lxb_html_template_element_t = lxb_html_template_element;
pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_RULES_ERROR_LAST_ENTRY: lxb_html_tree_error_id_t = 42;
pub const LXB_HTML_RULES_ERROR_OPPAOPOPINSC: lxb_html_tree_error_id_t = 41;
pub const LXB_HTML_RULES_ERROR_OPPAOPINSC: lxb_html_tree_error_id_t = 40;
pub const LXB_HTML_RULES_ERROR_HRPASEOPOPINSC: lxb_html_tree_error_id_t = 39;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPASE: lxb_html_tree_error_id_t = 38;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPAIN: lxb_html_tree_error_id_t = 37;
pub const LXB_HTML_RULES_ERROR_SEINSC: lxb_html_tree_error_id_t = 36;
pub const LXB_HTML_RULES_ERROR_DOTOFOCOMO: lxb_html_tree_error_id_t = 35;
pub const LXB_HTML_RULES_ERROR_DOTOAFFRMO: lxb_html_tree_error_id_t = 34;
pub const LXB_HTML_RULES_ERROR_DOTOINFRMO: lxb_html_tree_error_id_t = 33;
pub const LXB_HTML_RULES_ERROR_DOTOAFBOMO: lxb_html_tree_error_id_t = 32;
pub const LXB_HTML_RULES_ERROR_DOTOINSEMO: lxb_html_tree_error_id_t = 31;
pub const LXB_HTML_RULES_ERROR_DOTOINTAMO: lxb_html_tree_error_id_t = 30;
pub const LXB_HTML_RULES_ERROR_CHINTATE: lxb_html_tree_error_id_t = 29;
pub const LXB_HTML_RULES_ERROR_UNENOFFI: lxb_html_tree_error_id_t = 28;
pub const LXB_HTML_RULES_ERROR_UNELINACFOST: lxb_html_tree_error_id_t = 27;
pub const LXB_HTML_RULES_ERROR_UNELINSC: lxb_html_tree_error_id_t = 26;
pub const LXB_HTML_RULES_ERROR_MIELINSC: lxb_html_tree_error_id_t = 25;
pub const LXB_HTML_RULES_ERROR_NOBOELINSC: lxb_html_tree_error_id_t = 24;
pub const LXB_HTML_RULES_ERROR_MIELINOPELST: lxb_html_tree_error_id_t = 23;
pub const LXB_HTML_RULES_ERROR_UNELINOPELST: lxb_html_tree_error_id_t = 22;
pub const LXB_HTML_RULES_ERROR_OPELISWR: lxb_html_tree_error_id_t = 21;
pub const LXB_HTML_RULES_ERROR_BAENOPELISWR: lxb_html_tree_error_id_t = 20;
pub const LXB_HTML_RULES_ERROR_DOTOINBOMO: lxb_html_tree_error_id_t = 19;
pub const LXB_HTML_RULES_ERROR_HETOAFHEMO: lxb_html_tree_error_id_t = 18;
pub const LXB_HTML_RULES_ERROR_DOTOAFHEMO: lxb_html_tree_error_id_t = 17;
pub const LXB_HTML_RULES_ERROR_DOTOINHENOMO: lxb_html_tree_error_id_t = 16;
pub const LXB_HTML_RULES_ERROR_TEELISNOCUINHEMO: lxb_html_tree_error_id_t = 15;
pub const LXB_HTML_RULES_ERROR_TECLTOWIOPINHEMO: lxb_html_tree_error_id_t = 14;
pub const LXB_HTML_RULES_ERROR_UNCLTOINHEMO: lxb_html_tree_error_id_t = 13;
pub const LXB_HTML_RULES_ERROR_HETOINHEMO: lxb_html_tree_error_id_t = 12;
pub const LXB_HTML_RULES_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tree_error_id_t = 11;
pub const LXB_HTML_RULES_ERROR_DOTOINHEMO: lxb_html_tree_error_id_t = 10;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHEMO: lxb_html_tree_error_id_t = 9;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHEMO: lxb_html_tree_error_id_t = 8;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHTMO: lxb_html_tree_error_id_t = 7;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHTMO: lxb_html_tree_error_id_t = 6;
pub const LXB_HTML_RULES_ERROR_BADOTOININMO: lxb_html_tree_error_id_t = 5;
pub const LXB_HTML_RULES_ERROR_UNTOININMO: lxb_html_tree_error_id_t = 4;
pub const LXB_HTML_RULES_ERROR_UNCHTO: lxb_html_tree_error_id_t = 3;
pub const LXB_HTML_RULES_ERROR_NUCH: lxb_html_tree_error_id_t = 2;
pub const LXB_HTML_RULES_ERROR_UNCLTO: lxb_html_tree_error_id_t = 1;
pub const LXB_HTML_RULES_ERROR_UNTO: lxb_html_tree_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_error_t {
    pub id: lxb_html_tree_error_id_t,
    pub line: size_t,
    pub column: size_t,
    pub length: size_t,
}
pub type lxb_html_parser_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_PARSER_STATE_ERROR: lxb_html_parser_state_t = 4;
pub const LXB_HTML_PARSER_STATE_FRAGMENT_PROCESS: lxb_html_parser_state_t = 3;
pub const LXB_HTML_PARSER_STATE_END: lxb_html_parser_state_t = 2;
pub const LXB_HTML_PARSER_STATE_PROCESS: lxb_html_parser_state_t = 1;
pub const LXB_HTML_PARSER_STATE_BEGIN: lxb_html_parser_state_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_parser_t {
    pub tkz: *mut lxb_html_tokenizer_t,
    pub tree: *mut lxb_html_tree_t,
    pub original_tree: *mut lxb_html_tree_t,
    pub root: *mut lxb_dom_node_t,
    pub form: *mut lxb_dom_node_t,
    pub state: lxb_html_parser_state_t,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lexbor_libxml2_bridge_status = ::core::ffi::c_uint;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OOM: lexbor_libxml2_bridge_status = 4;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OVERFLOW: lexbor_libxml2_bridge_status = 3;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_FATAL_PARSE: lexbor_libxml2_bridge_status = 2;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_CANNOT_INIT: lexbor_libxml2_bridge_status = 1;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OK: lexbor_libxml2_bridge_status = 0;
pub type lexbor_libxml2_bridge_tokenizer_error_reporter = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut lxb_html_tokenizer_error_t,
        size_t,
    ) -> (),
>;
pub type lexbor_libxml2_bridge_tree_error_reporter = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut lxb_html_tree_error_t,
        size_t,
        size_t,
        size_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_libxml2_bridge_extracted_observations {
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub quirks_mode: php_libxml_quirks_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_libxml2_bridge_parse_context {
    pub tokenizer_error_reporter: lexbor_libxml2_bridge_tokenizer_error_reporter,
    pub tree_error_reporter: lexbor_libxml2_bridge_tree_error_reporter,
    pub observations: lexbor_libxml2_bridge_extracted_observations,
    pub application_data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct work_list_item {
    pub node: *mut lxb_dom_node_t,
    pub current_active_namespace: uintptr_t,
    pub lxml_parent: xmlNodePtr,
    pub lxml_ns: xmlNsPtr,
    pub in_template: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxml_ns {
    pub token: *const php_dom_ns_magic_token,
    pub href: *const ::core::ffi::c_char,
    pub href_len: size_t,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
pub const DOM_XLINK_NS_URI: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<
        [u8; 29],
        [::core::ffi::c_char; 29],
    >(*b"http://www.w3.org/1999/xlink\0")
};
pub const DOM_XML_NS_URI: [::core::ffi::c_char; 37] = unsafe {
    ::core::mem::transmute::<
        [u8; 37],
        [::core::ffi::c_char; 37],
    >(*b"http://www.w3.org/XML/1998/namespace\0")
};
pub const DOM_XMLNS_NS_URI: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<
        [u8; 30],
        [::core::ffi::c_char; 30],
    >(*b"http://www.w3.org/2000/xmlns/\0")
};
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}
#[inline]
unsafe extern "C" fn lxb_dom_attr_value(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*(*attr).value).length;
    }
    return (*(*attr).value).data;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_node_is(
    mut node: *const lxb_dom_node_t,
    mut tag_id: lxb_tag_id_t,
) -> bool {
    return (*node).local_name == tag_id
        && (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[inline]
unsafe extern "C" fn lxb_dom_document_type_name(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    static mut lxb_empty: [lxb_char_t; 1] = unsafe {
        ::core::mem::transmute::<[u8; 1], [lxb_char_t; 1]>(*b"\0")
    };
    data = lxb_dom_attr_data_by_id(
        (*(*doc_type).node.owner_document).attrs,
        (*doc_type).name,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null())
        || (*doc_type).name
            == LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t
    {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return &raw const lxb_empty as *const lxb_char_t;
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_type_public_id(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*doc_type).public_id.length;
    }
    return (*doc_type).public_id.data;
}
#[inline]
unsafe extern "C" fn lxb_dom_document_type_system_id(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*doc_type).system_id.length;
    }
    return (*doc_type).system_id.data;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const USHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__ * 2 as ::core::ffi::c_int
    + 1 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
#[inline]
unsafe extern "C" fn lxb_html_parser_tokenizer(
    mut parser: *mut lxb_html_parser_t,
) -> *mut lxb_html_tokenizer_t {
    return (*parser).tkz;
}
#[inline]
unsafe extern "C" fn lxb_html_parser_tree(
    mut parser: *mut lxb_html_parser_t,
) -> *mut lxb_html_tree_t {
    return (*parser).tree;
}
pub const LXML_INTERNED_STRINGS_SIZE: usize = (::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as usize)
    .wrapping_mul(2 as usize);
unsafe extern "C" fn lexbor_libxml2_bridge_work_list_item_push(
    mut array: *mut lexbor_array_obj_t,
    mut node: *mut lxb_dom_node_t,
    mut current_active_namespace: uintptr_t,
    mut lxml_parent: xmlNodePtr,
    mut lxml_ns: xmlNsPtr,
    mut in_template: bool,
) -> bool {
    let mut item: *mut work_list_item = lexbor_array_obj_push_wo_cls(array)
        as *mut work_list_item;
    if php_zend_type_core::ptr_is_absent(item.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return false_0 != 0;
    }
    (*item).node = node;
    (*item).current_active_namespace = current_active_namespace;
    (*item).lxml_parent = lxml_parent;
    (*item).lxml_ns = lxml_ns;
    (*item).in_template = in_template;
    return true_0 != 0;
}
unsafe extern "C" fn sanitize_line_nr(mut line: size_t) -> ::core::ffi::c_ushort {
    if line > USHRT_MAX as size_t {
        return USHRT_MAX as ::core::ffi::c_ushort;
    }
    return line as ::core::ffi::c_ushort;
}
unsafe extern "C" fn get_libxml_namespace_href(
    mut lexbor_namespace: uintptr_t,
) -> lxml_ns {
    if lexbor_namespace == LXB_NS_SVG as ::core::ffi::c_int as uintptr_t {
        return lxml_ns {
            token: php_dom_ns_is_svg_magic_token,
            href: b"http://www.w3.org/2000/svg\0" as *const u8
                as *const ::core::ffi::c_char,
            href_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        }
    } else if lexbor_namespace == LXB_NS_MATH as ::core::ffi::c_int as uintptr_t {
        return lxml_ns {
            token: php_dom_ns_is_mathml_magic_token,
            href: b"http://www.w3.org/1998/Math/MathML\0" as *const u8
                as *const ::core::ffi::c_char,
            href_len: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
        }
    } else {
        return lxml_ns {
            token: php_dom_ns_is_html_magic_token,
            href: b"http://www.w3.org/1999/xhtml\0" as *const u8
                as *const ::core::ffi::c_char,
            href_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        }
    };
}
#[inline(always)]
unsafe extern "C" fn lexbor_libxml2_bridge_new_text_node_fast(
    mut lxml_doc: xmlDocPtr,
    mut data: *const lxb_char_t,
    mut data_length: size_t,
    mut compact_text_nodes: bool,
) -> xmlNodePtr {
    if php_zend_type_core::value_is_nonzero(compact_text_nodes as ::core::ffi::c_int)
        && data_length < LXML_INTERNED_STRINGS_SIZE
    {
        let mut lxml_text: xmlNodePtr = xmlMalloc
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<xmlNode>() as size_t) as xmlNodePtr;
        if php_zend_type_core::ptr_is_absent(lxml_text.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<xmlNode>();
        }
        memset(
            lxml_text as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<xmlNode>() as size_t,
        );
        (*lxml_text).name = &raw const xmlStringText as *const xmlChar;
        (*lxml_text).type_0 = XML_TEXT_NODE;
        (*lxml_text).doc = lxml_doc as *mut _xmlDoc;
        (*lxml_text).content = &raw mut (*lxml_text).properties as *mut xmlChar;
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            memcpy(
                (*lxml_text).content as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                data_length,
            );
        }
        return lxml_text;
    } else {
        return xmlNewDocTextLen(
            lxml_doc,
            data as *const xmlChar,
            data_length as ::core::ffi::c_int,
        )
    };
}
unsafe extern "C" fn lexbor_libxml2_bridge_convert(
    mut start_node: *mut lxb_dom_node_t,
    mut lxml_doc: xmlDocPtr,
    mut root: xmlNodePtr,
    mut compact_text_nodes: bool,
    mut create_default_ns: bool,
    mut in_template_contents: bool,
    mut private_data: *mut php_dom_private_data,
) -> lexbor_libxml2_bridge_status {
    let mut retval: lexbor_libxml2_bridge_status = LEXBOR_LIBXML2_BRIDGE_STATUS_OK;
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_ns_mapper_from_private(
        private_data,
    );
    let mut html_ns: xmlNsPtr = php_dom_libxml_ns_mapper_ensure_html_ns(
        ns_mapper as *mut php_dom_libxml_ns_mapper,
    );
    let mut xlink_ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut xml_ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut prefixed_xmlns_ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut work_list: lexbor_array_obj_t = lexbor_array_obj_t {
        list: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        length: 0,
        struct_size: 0,
    };
    if (lexbor_array_obj_init(
        &raw mut work_list,
        128 as size_t,
        ::core::mem::size_of::<work_list_item>() as size_t,
    ) != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
    }
    let mut node: *mut lxb_dom_node_t = start_node;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if !lexbor_libxml2_bridge_work_list_item_push(
            &raw mut work_list,
            node,
            LXB_NS__UNDEF as ::core::ffi::c_int as uintptr_t,
            root,
            ::core::ptr::null_mut::<xmlNs>(),
            in_template_contents,
        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            lexbor_array_obj_destroy(&raw mut work_list, false_0 != 0);
            return LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
        }
        node = (*node).prev;
    }
    let mut current_stack_item: *mut work_list_item = ::core::ptr::null_mut::<
        work_list_item,
    >();
    loop {
        current_stack_item = lexbor_array_obj_pop(&raw mut work_list)
            as *mut work_list_item;
        if php_zend_type_core::ptr_is_absent(current_stack_item.is_null()) {
            break;
        }
        let mut node_0: *mut lxb_dom_node_t = (*current_stack_item).node;
        let mut lxml_parent: xmlNodePtr = (*current_stack_item).lxml_parent;
        let mut in_template: bool = (*current_stack_item).in_template;
        if (*node_0).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut element: *mut lxb_dom_element_t = node_0 as *mut lxb_dom_element_t;
            let mut name: *const lxb_char_t = lxb_dom_element_qualified_name(
                element,
                ::core::ptr::null_mut::<size_t>(),
            );
            let mut lxml_element: xmlNodePtr = xmlNewDocNode(
                lxml_doc,
                ::core::ptr::null_mut::<xmlNs>(),
                name as *const xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            if php_zend_type_core::ptr_is_absent(lxml_element.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                break;
            } else {
                xmlAddChild(lxml_parent, lxml_element);
                (*lxml_element).line = sanitize_line_nr((*node_0).line);
                let mut entering_namespace: uintptr_t = (*element).node.ns;
                let mut current_lxml_ns: xmlNsPtr = (*current_stack_item).lxml_ns;
                if php_zend_type_core::value_is_nonzero(create_default_ns as ::core::ffi::c_int)
                    && (entering_namespace
                        != (*current_stack_item).current_active_namespace)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if entering_namespace
                        == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
                    {
                        current_lxml_ns = html_ns;
                    } else {
                        let mut ns: lxml_ns = get_libxml_namespace_href(
                            entering_namespace,
                        );
                        let mut uri: *mut zend_string = zend_string_init(
                            ns.href,
                            ns.href_len,
                            false_0 != 0,
                        ) as *mut zend_string;
                        current_lxml_ns = php_dom_libxml_ns_mapper_get_ns(
                            ns_mapper as *mut php_dom_libxml_ns_mapper,
                            ::core::ptr::null_mut::<zend_string>(),
                            uri,
                        );
                        zend_string_release_ex(uri as *mut zend_string, false_0 != 0);
                        if php_zend_type_core::ptr_is_present(current_lxml_ns.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            (*current_lxml_ns)._private = ns.token
                                as *mut ::core::ffi::c_void;
                        }
                    }
                }
                (*lxml_element).ns = current_lxml_ns as *mut xmlNs;
                let mut lxml_child_parent: xmlNodePtr = lxml_element;
                let mut child_node: *mut lxb_dom_node_t = (*element).node.last_child;
                let mut child_in_template: bool = in_template;
                if lxb_html_tree_node_is(
                    &raw mut (*element).node,
                    LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
                ) {
                    child_in_template = true_0 != 0;
                    if create_default_ns {
                        lxml_child_parent = xmlNewDocFragment(lxml_doc);
                        if php_zend_type_core::ptr_is_absent(lxml_child_parent.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                            break;
                        } else {
                            (*lxml_child_parent).parent = lxml_element as *mut _xmlNode;
                            dom_add_element_ns_hook(private_data, lxml_element);
                            php_dom_add_templated_content(
                                private_data,
                                lxml_element as *const xmlNode,
                                lxml_child_parent,
                            );
                        }
                    }
                    let mut template: *mut lxb_html_template_element_t = &raw mut (*element)
                        .node as *mut lxb_html_template_element_t;
                    if php_zend_type_core::ptr_is_present((*template).content.is_null()) {
                        child_node = (*(*template).content).node.last_child;
                    }
                }
                while php_zend_type_core::ptr_is_present(child_node.is_null()) {
                    if !lexbor_libxml2_bridge_work_list_item_push(
                        &raw mut work_list,
                        child_node,
                        entering_namespace,
                        lxml_child_parent,
                        current_lxml_ns,
                        child_in_template,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                        break;
                    } else {
                        child_node = (*child_node).prev;
                    }
                }
                if (retval as ::core::ffi::c_uint
                    != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int
                        as ::core::ffi::c_uint) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    break;
                }
                let mut last_added_attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
                while php_zend_type_core::ptr_is_present(attr.is_null()) {
                    let mut local_name_length: size_t = 0;
                    let mut value_length: size_t = 0;
                    let mut local_name: *const lxb_char_t = lxb_dom_attr_qualified_name(
                        attr,
                        &raw mut local_name_length,
                    );
                    if php_zend_type_core::value_is_nonzero((*attr).node.prefix) {
                        let mut pos: *const ::core::ffi::c_char = strchr(
                            local_name as *const ::core::ffi::c_char,
                            ':' as i32,
                        );
                        if php_zend_type_core::ptr_is_present(pos.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            local_name = (pos as *const lxb_char_t)
                                .offset(1 as ::core::ffi::c_int as isize);
                        }
                    }
                    let mut value: *const lxb_char_t = lxb_dom_attr_value(
                        attr,
                        &raw mut value_length,
                    );
                    if (local_name_length >= 2147483647 as ::core::ffi::c_int as size_t
                        || value_length >= 2147483647 as ::core::ffi::c_int as size_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OVERFLOW;
                        break;
                    } else {
                        let mut lxml_attr: xmlAttrPtr = xmlMalloc
                            .expect(
                                "non-null function pointer",
                            )(::core::mem::size_of::<xmlAttr>() as size_t) as xmlAttrPtr;
                        if php_zend_type_core::ptr_is_absent(lxml_attr.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                            break;
                        } else {
                            memset(
                                lxml_attr as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                ::core::mem::size_of::<xmlAttr>() as size_t,
                            );
                            (*lxml_attr).type_0 = XML_ATTRIBUTE_NODE;
                            (*lxml_attr).parent = lxml_element as *mut _xmlNode;
                            (*lxml_attr).name = xmlDictLookup(
                                (*lxml_doc).dict as xmlDictPtr,
                                local_name as *const xmlChar,
                                local_name_length as ::core::ffi::c_int,
                            );
                            (*lxml_attr).doc = lxml_doc as *mut _xmlDoc;
                            let mut lxml_text: xmlNodePtr = lexbor_libxml2_bridge_new_text_node_fast(
                                lxml_doc,
                                value,
                                value_length,
                                true_0 != 0,
                            );
                            if php_zend_type_core::ptr_is_absent(lxml_text.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                xmlFreeProp(lxml_attr);
                                retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                                break;
                            } else {
                                (*lxml_attr).last = lxml_text as *mut _xmlNode;
                                (*lxml_attr).children = (*lxml_attr).last;
                                (*lxml_text).parent = lxml_attr as xmlNodePtr
                                    as *mut _xmlNode;
                                if (*attr).node.ns
                                    == LXB_NS_XMLNS as ::core::ffi::c_int as uintptr_t
                                    && (php_zend_type_core::value_is_nonzero((*attr).node.prefix)
                                        || strcmp(
                                            local_name as *const ::core::ffi::c_char,
                                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) == 0 as ::core::ffi::c_int)
                                {
                                    if strcmp(
                                        local_name as *const ::core::ffi::c_char,
                                        b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) != 0 as ::core::ffi::c_int
                                    {
                                        if php_zend_type_core::ptr_is_absent(prefixed_xmlns_ns.is_null()) {
                                            prefixed_xmlns_ns = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
                                                ns_mapper as *mut php_dom_libxml_ns_mapper,
                                                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                                                DOM_XMLNS_NS_URI.as_ptr(),
                                            );
                                        }
                                        (*lxml_attr).ns = prefixed_xmlns_ns as *mut xmlNs;
                                    } else {
                                        (*lxml_attr).ns = php_dom_libxml_ns_mapper_ensure_prefixless_xmlns_ns(
                                            ns_mapper as *mut php_dom_libxml_ns_mapper,
                                        ) as *mut xmlNs;
                                    }
                                    (*(*lxml_attr).ns)._private = php_dom_ns_is_xmlns_magic_token
                                        as *mut ::core::ffi::c_void;
                                } else if php_zend_type_core::value_is_nonzero((*attr).node.prefix)
                                    && (*attr).node.ns
                                        == LXB_NS_XLINK as ::core::ffi::c_int as uintptr_t
                                {
                                    if php_zend_type_core::ptr_is_absent(xlink_ns.is_null()) {
                                        xlink_ns = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
                                            ns_mapper as *mut php_dom_libxml_ns_mapper,
                                            b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
                                            DOM_XLINK_NS_URI.as_ptr(),
                                        );
                                        (*xlink_ns)._private = php_dom_ns_is_xlink_magic_token
                                            as *mut ::core::ffi::c_void;
                                    }
                                    (*lxml_attr).ns = xlink_ns as *mut xmlNs;
                                } else if php_zend_type_core::value_is_nonzero((*attr).node.prefix)
                                    && (*attr).node.ns
                                        == LXB_NS_XML as ::core::ffi::c_int as uintptr_t
                                {
                                    if php_zend_type_core::ptr_is_absent(xml_ns.is_null()) {
                                        xml_ns = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
                                            ns_mapper as *mut php_dom_libxml_ns_mapper,
                                            b"xml\0" as *const u8 as *const ::core::ffi::c_char,
                                            DOM_XML_NS_URI.as_ptr(),
                                        );
                                        (*xml_ns)._private = php_dom_ns_is_xml_magic_token
                                            as *mut ::core::ffi::c_void;
                                    }
                                    (*lxml_attr).ns = xml_ns as *mut xmlNs;
                                }
                                if php_zend_type_core::ptr_is_absent(last_added_attr.is_null()) {
                                    (*lxml_element).properties = lxml_attr as *mut _xmlAttr;
                                } else {
                                    (*last_added_attr).next = lxml_attr as *mut _xmlAttr;
                                    (*lxml_attr).prev = last_added_attr as *mut _xmlAttr;
                                }
                                last_added_attr = lxml_attr;
                                if local_name_length == 2 as size_t
                                    && *local_name.offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == 'i' as i32
                                    && *local_name.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == 'd' as i32
                                    && php_zend_type_core::ptr_is_absent((*lxml_attr).ns.is_null())
                                {
                                    if php_zend_type_core::value_is_nonzero(in_template as ::core::ffi::c_int)
                                        || xmlAddID(
                                                ::core::ptr::null_mut::<xmlValidCtxt>(),
                                                lxml_doc,
                                                value as *const xmlChar,
                                                lxml_attr,
                                            )
                                            .is_null()
                                    {
                                        (*lxml_attr).atype = XML_ATTRIBUTE_ID;
                                    }
                                }
                                attr = (*attr).next;
                            }
                        }
                    }
                }
            }
        } else if (*node_0).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut text: *mut lxb_dom_text_t = node_0 as *mut lxb_dom_text_t;
            let mut data: *const lxb_char_t = (*text).char_data.data.data;
            let mut data_length: size_t = (*text).char_data.data.length;
            if (data_length >= 2147483647 as ::core::ffi::c_int as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OVERFLOW;
                break;
            } else {
                let mut lxml_text_0: xmlNodePtr = lexbor_libxml2_bridge_new_text_node_fast(
                    lxml_doc,
                    data,
                    data_length,
                    compact_text_nodes,
                );
                if php_zend_type_core::ptr_is_absent(lxml_text_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                    break;
                } else {
                    xmlAddChild(lxml_parent, lxml_text_0);
                    if (*node_0).line >= USHRT_MAX as size_t {
                        (*lxml_text_0).line = USHRT_MAX as ::core::ffi::c_ushort;
                        (*lxml_text_0).psvi = (*node_0).line as ptrdiff_t
                            as *mut ::core::ffi::c_void;
                    } else {
                        (*lxml_text_0).line = (*node_0).line as ::core::ffi::c_ushort;
                    }
                }
            }
        } else if (*node_0).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_DOCUMENT_TYPE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            let mut doctype: *mut lxb_dom_document_type_t = node_0
                as *mut lxb_dom_document_type_t;
            let mut name_0: *const lxb_char_t = lxb_dom_document_type_name(
                doctype,
                ::core::ptr::null_mut::<size_t>(),
            );
            let mut public_id_len: size_t = 0;
            let mut system_id_len: size_t = 0;
            let mut public_id: *const lxb_char_t = lxb_dom_document_type_public_id(
                doctype,
                &raw mut public_id_len,
            );
            let mut system_id: *const lxb_char_t = lxb_dom_document_type_system_id(
                doctype,
                &raw mut system_id_len,
            );
            let mut lxml_dtd: xmlDtdPtr = xmlCreateIntSubset(
                lxml_doc,
                name_0 as *const xmlChar,
                if php_zend_type_core::value_is_nonzero(public_id_len) {
                    public_id as *const xmlChar
                } else {
                    ::core::ptr::null::<xmlChar>()
                },
                if php_zend_type_core::value_is_nonzero(system_id_len) {
                    system_id as *const xmlChar
                } else {
                    ::core::ptr::null::<xmlChar>()
                },
            );
            if !(php_zend_type_core::ptr_is_absent(lxml_dtd.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
                continue;
            }
            retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
            break;
        } else {
            if !((*node_0).type_0 as ::core::ffi::c_uint
                == LXB_DOM_NODE_TYPE_COMMENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint)
            {
                continue;
            }
            let mut comment: *mut lxb_dom_comment_t = node_0 as *mut lxb_dom_comment_t;
            let mut lxml_comment: xmlNodePtr = xmlNewDocComment(
                lxml_doc,
                (*comment).char_data.data.data,
            );
            if php_zend_type_core::ptr_is_absent(lxml_comment.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                retval = LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
                break;
            } else {
                xmlAddChild(lxml_parent, lxml_comment);
                (*lxml_comment).line = sanitize_line_nr((*node_0).line);
            }
        }
    }
    lexbor_array_obj_destroy(&raw mut work_list, false_0 != 0);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_parse_context_init(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
) {
    memset(
        ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_libxml2_bridge_parse_context>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_parse_set_error_callbacks(
    mut ctx: *mut lexbor_libxml2_bridge_parse_context,
    mut tokenizer_error_reporter: lexbor_libxml2_bridge_tokenizer_error_reporter,
    mut tree_error_reporter: lexbor_libxml2_bridge_tree_error_reporter,
) {
    (*ctx).tokenizer_error_reporter = tokenizer_error_reporter;
    (*ctx).tree_error_reporter = tree_error_reporter;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_convert_document(
    mut document: *mut lxb_html_document_t,
    mut doc_out: *mut xmlDocPtr,
    mut compact_text_nodes: bool,
    mut create_default_ns: bool,
    mut private_data: *mut php_dom_private_data,
) -> lexbor_libxml2_bridge_status {
    let mut lxml_doc: xmlDocPtr = php_dom_create_html_doc();
    if php_zend_type_core::ptr_is_absent(lxml_doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
    }
    let mut status: lexbor_libxml2_bridge_status = lexbor_libxml2_bridge_convert(
        (*(document as *mut lxb_dom_node_t)).last_child,
        lxml_doc,
        lxml_doc as xmlNodePtr,
        compact_text_nodes,
        create_default_ns,
        false_0 != 0,
        private_data,
    );
    if status as ::core::ffi::c_uint
        != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_remove_templated_content_in_subtree(
            private_data,
            lxml_doc as xmlNodePtr,
        );
        xmlFreeDoc(lxml_doc);
        return status;
    }
    *doc_out = lxml_doc;
    return LEXBOR_LIBXML2_BRIDGE_STATUS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_convert_fragment(
    mut start_node: *mut lxb_dom_node_t,
    mut lxml_doc: xmlDocPtr,
    mut fragment_out: *mut xmlNodePtr,
    mut compact_text_nodes: bool,
    mut create_default_ns: bool,
    mut in_template_contents: bool,
    mut private_data: *mut php_dom_private_data,
) -> lexbor_libxml2_bridge_status {
    let mut fragment: xmlNodePtr = xmlNewDocFragment(lxml_doc);
    if php_zend_type_core::ptr_is_absent(fragment.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return LEXBOR_LIBXML2_BRIDGE_STATUS_OOM;
    }
    let mut status: lexbor_libxml2_bridge_status = lexbor_libxml2_bridge_convert(
        start_node,
        lxml_doc,
        fragment,
        compact_text_nodes,
        create_default_ns,
        in_template_contents,
        private_data,
    );
    if status as ::core::ffi::c_uint
        != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_remove_templated_content_in_subtree(private_data, fragment);
        xmlFreeNode(fragment);
        return status;
    }
    *fragment_out = fragment;
    return LEXBOR_LIBXML2_BRIDGE_STATUS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_report_errors(
    mut ctx: *const lexbor_libxml2_bridge_parse_context,
    mut parser: *mut lxb_html_parser_t,
    mut input_html: *const lxb_char_t,
    mut chunk_offset: size_t,
    mut error_index_offset_tokenizer: *mut size_t,
    mut error_index_offset_tree: *mut size_t,
) {
    let mut error: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut parse_errors: *mut lexbor_array_obj_t = (*lxb_html_parser_tokenizer(parser))
        .parse_errors;
    let mut index: size_t = *error_index_offset_tokenizer;
    loop {
        error = lexbor_array_obj_get(parse_errors, index);
        if php_zend_type_core::ptr_is_absent(error.is_null()) {
            break;
        }
        let mut token_error: *mut lxb_html_tokenizer_error_t = error
            as *mut lxb_html_tokenizer_error_t;
        if (*ctx).tokenizer_error_reporter.is_some() {
            (*ctx)
                .tokenizer_error_reporter
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                token_error,
                ((*token_error).pos.offset_from(input_html) as ::core::ffi::c_long
                    as size_t)
                    .wrapping_add(chunk_offset),
            );
        }
        index = index.wrapping_add(1);
    }
    *error_index_offset_tokenizer = index;
    parse_errors = (*lxb_html_parser_tree(parser)).parse_errors;
    index = *error_index_offset_tree;
    loop {
        error = lexbor_array_obj_get(parse_errors, index);
        if php_zend_type_core::ptr_is_absent(error.is_null()) {
            break;
        }
        let mut tree_error: *mut lxb_html_tree_error_t = error
            as *mut lxb_html_tree_error_t;
        if (*ctx).tree_error_reporter.is_some() {
            (*ctx)
                .tree_error_reporter
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                tree_error,
                (*tree_error).line.wrapping_add(1 as size_t),
                (*tree_error).column.wrapping_add(1 as size_t),
                (*tree_error).length,
            );
        }
        index = index.wrapping_add(1);
    }
    *error_index_offset_tree = index;
}
unsafe extern "C" fn dom_translate_quirks_mode(
    mut quirks_mode: lxb_dom_document_cmode_t,
) -> php_libxml_quirks_mode {
    match quirks_mode as ::core::ffi::c_uint {
        0 => return PHP_LIBXML_NO_QUIRKS,
        2 => return PHP_LIBXML_LIMITED_QUIRKS,
        1 => return PHP_LIBXML_QUIRKS,
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_libxml2_bridge_copy_observations(
    mut tree: *mut lxb_html_tree_t,
    mut observations: *mut lexbor_libxml2_bridge_extracted_observations,
) {
    (*observations).has_explicit_html_tag = (*tree).has_explicit_html_tag;
    (*observations).has_explicit_head_tag = (*tree).has_explicit_head_tag;
    (*observations).has_explicit_body_tag = (*tree).has_explicit_body_tag;
    (*observations).quirks_mode = dom_translate_quirks_mode(
        (*((*tree).document as *mut lxb_dom_document_t)).compat_mode,
    );
}
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
