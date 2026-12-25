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
pub struct _xmlBuf {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UConverter {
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
#[repr(C)]
pub struct _xmlStartTag {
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
pub struct lxb_dom_document_css {
    _private: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_type {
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
#[repr(C)]
pub struct _xmlSaveCtxt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn dom_locate_a_namespace(
        node: *const xmlNode,
        prefix: *const zend_string,
    ) -> *const ::core::ffi::c_char;
    fn dom_mark_namespaces_as_attributes_too(
        ns_mapper: *mut php_dom_libxml_ns_mapper,
        doc: xmlDocPtr,
    );
    fn dom_remove_all_children(nodep: xmlNodePtr);
    fn php_dom_pre_insert(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
        insertion_point: xmlNodePtr,
    ) -> bool;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlOutputBufferCreateIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoder: xmlCharEncodingHandlerPtr,
    ) -> xmlOutputBufferPtr;
    fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlAddChildList(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr);
    fn xmlFindCharEncodingHandler(
        name: *const ::core::ffi::c_char,
    ) -> xmlCharEncodingHandlerPtr;
    fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> ::core::ffi::c_int;
    fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
    fn xmlCreatePushParserCtxt(
        sax: xmlSAXHandlerPtr,
        user_data: *mut ::core::ffi::c_void,
        chunk: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        filename: *const ::core::ffi::c_char,
    ) -> xmlParserCtxtPtr;
    fn xmlParseChunk(
        ctxt: xmlParserCtxtPtr,
        chunk: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        terminate: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlCtxtUseOptions(
        ctxt: xmlParserCtxtPtr,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlDictCreate() -> xmlDictPtr;
    fn xmlDictSetLimit(dict: xmlDictPtr, limit: size_t) -> size_t;
    fn xmlDictFree(dict: xmlDictPtr);
    fn xmlSwitchToEncoding(
        ctxt: xmlParserCtxtPtr,
        handler: xmlCharEncodingHandlerPtr,
    ) -> ::core::ffi::c_int;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn php_dom_ensure_templated_content(
        private_data: *mut php_dom_private_data,
        template_node: xmlNodePtr,
    ) -> xmlNodePtr;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_get_ns_mapper(object: *mut dom_object) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn php_dom_get_in_scope_ns(
        ns_mapper: *mut php_dom_libxml_ns_mapper,
        node: *const xmlNode,
        ignore_elements: bool,
    ) -> php_dom_in_scope_ns;
    fn php_dom_in_scope_ns_destroy(in_scope_ns: *mut php_dom_in_scope_ns);
    fn dom_xml_serialize(
        ctx: xmlSaveCtxtPtr,
        out: xmlOutputBufferPtr,
        node: xmlNodePtr,
        format: bool,
        require_well_formed: bool,
        private_data: *mut php_dom_private_data,
    ) -> ::core::ffi::c_int;
    fn dom_html5_serialize(
        ctx: *mut dom_html5_serialize_context,
        node: *const xmlNode,
    ) -> zend_result;
    fn lxb_dom_element_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_element_t;
    fn lxb_encoding_decode_utf_8_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_data(encoding: lxb_encoding_t) -> *const lxb_encoding_data_t;
    fn lxb_html_document_create() -> *mut lxb_html_document_t;
    fn lxb_html_document_destroy(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_document_t;
    fn lxb_html_document_parse_fragment_chunk_begin(
        document: *mut lxb_html_document_t,
        element: *mut lxb_dom_element_t,
    ) -> lxb_status_t;
    fn lxb_html_document_parse_fragment_chunk(
        document: *mut lxb_html_document_t,
        html: *const lxb_char_t,
        size: size_t,
    ) -> lxb_status_t;
    fn lxb_html_document_parse_fragment_chunk_end(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_tag_data_by_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        len: size_t,
    ) -> *const lxb_tag_data_t;
    fn lxb_ns_data_by_link(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_data_t;
    fn xmlSaveToIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlSaveCtxtPtr;
    fn xmlSaveClose(ctxt: xmlSaveCtxtPtr) -> ::core::ffi::c_int;
    fn lexbor_libxml2_bridge_convert_fragment(
        start_node: *mut lxb_dom_node_t,
        lxml_doc: xmlDocPtr,
        fragment_out: *mut xmlNodePtr,
        compact_text_nodes: bool,
        create_default_ns: bool,
        in_template_contents: bool,
        private_data: *mut php_dom_private_data,
    ) -> lexbor_libxml2_bridge_status;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int8_t = __int8_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
pub type xmlChar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub readcallback: xmlInputReadCallback,
    pub closecallback: xmlInputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub raw: xmlBufPtr,
    pub compressed: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub rawconsumed: ::core::ffi::c_ulong,
}
pub type xmlBufPtr = *mut xmlBuf;
pub type xmlBuf = _xmlBuf;
pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlCharEncodingHandler {
    pub name: *mut ::core::ffi::c_char,
    pub input: xmlCharEncodingInputFunc,
    pub output: xmlCharEncodingOutputFunc,
    pub iconv_in: iconv_t,
    pub iconv_out: iconv_t,
    pub uconv_in: *mut uconv_t,
    pub uconv_out: *mut uconv_t,
}
pub type uconv_t = _uconv_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _uconv_t {
    pub uconv: *mut UConverter,
    pub utf8: *mut UConverter,
    pub pivot_buf: [UChar; 1024],
    pub pivot_source: *mut UChar,
    pub pivot_target: *mut UChar,
}
pub type UChar = uint16_t;
pub type iconv_t = *mut ::core::ffi::c_void;
pub type xmlCharEncodingOutputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlCharEncodingInputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlInputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlInputReadCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlParserInputBuffer = _xmlParserInputBuffer;
pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlOutputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub writecallback: xmlOutputWriteCallback,
    pub closecallback: xmlOutputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub conv: xmlBufPtr,
    pub written: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
}
pub type xmlOutputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlOutputWriteCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlOutputBuffer = _xmlOutputBuffer;
pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInput {
    pub buf: xmlParserInputBufferPtr,
    pub filename: *const ::core::ffi::c_char,
    pub directory: *const ::core::ffi::c_char,
    pub base: *const xmlChar,
    pub cur: *const xmlChar,
    pub end: *const xmlChar,
    pub length: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub col: ::core::ffi::c_int,
    pub consumed: ::core::ffi::c_ulong,
    pub free: xmlParserInputDeallocate,
    pub encoding: *const xmlChar,
    pub version: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
    pub parentConsumed: ::core::ffi::c_ulong,
    pub entity: xmlEntityPtr,
}
pub type xmlEntityPtr = *mut xmlEntity;
pub type xmlEntity = _xmlEntity;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEntity {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDtd,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub orig: *mut xmlChar,
    pub content: *mut xmlChar,
    pub length: ::core::ffi::c_int,
    pub etype: xmlEntityType,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub nexte: *mut _xmlEntity,
    pub URI: *const xmlChar,
    pub owner: ::core::ffi::c_int,
    pub checked: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub expandedSize: ::core::ffi::c_ulong,
}
pub type xmlEntityType = ::core::ffi::c_uint;
pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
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
pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
pub type xmlParserInput = _xmlParserInput;
pub type xmlParserInputPtr = *mut xmlParserInput;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserCtxt {
    pub sax: *mut _xmlSAXHandler,
    pub userData: *mut ::core::ffi::c_void,
    pub myDoc: xmlDocPtr,
    pub wellFormed: ::core::ffi::c_int,
    pub replaceEntities: ::core::ffi::c_int,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub html: ::core::ffi::c_int,
    pub input: xmlParserInputPtr,
    pub inputNr: ::core::ffi::c_int,
    pub inputMax: ::core::ffi::c_int,
    pub inputTab: *mut xmlParserInputPtr,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub record_info: ::core::ffi::c_int,
    pub node_seq: xmlParserNodeInfoSeq,
    pub errNo: ::core::ffi::c_int,
    pub hasExternalSubset: ::core::ffi::c_int,
    pub hasPErefs: ::core::ffi::c_int,
    pub external: ::core::ffi::c_int,
    pub valid: ::core::ffi::c_int,
    pub validate: ::core::ffi::c_int,
    pub vctxt: xmlValidCtxt,
    pub instate: xmlParserInputState,
    pub token: ::core::ffi::c_int,
    pub directory: *mut ::core::ffi::c_char,
    pub name: *const xmlChar,
    pub nameNr: ::core::ffi::c_int,
    pub nameMax: ::core::ffi::c_int,
    pub nameTab: *mut *const xmlChar,
    pub nbChars: ::core::ffi::c_long,
    pub checkIndex: ::core::ffi::c_long,
    pub keepBlanks: ::core::ffi::c_int,
    pub disableSAX: ::core::ffi::c_int,
    pub inSubset: ::core::ffi::c_int,
    pub intSubName: *const xmlChar,
    pub extSubURI: *mut xmlChar,
    pub extSubSystem: *mut xmlChar,
    pub space: *mut ::core::ffi::c_int,
    pub spaceNr: ::core::ffi::c_int,
    pub spaceMax: ::core::ffi::c_int,
    pub spaceTab: *mut ::core::ffi::c_int,
    pub depth: ::core::ffi::c_int,
    pub entity: xmlParserInputPtr,
    pub charset: ::core::ffi::c_int,
    pub nodelen: ::core::ffi::c_int,
    pub nodemem: ::core::ffi::c_int,
    pub pedantic: ::core::ffi::c_int,
    pub _private: *mut ::core::ffi::c_void,
    pub loadsubset: ::core::ffi::c_int,
    pub linenumbers: ::core::ffi::c_int,
    pub catalogs: *mut ::core::ffi::c_void,
    pub recovery: ::core::ffi::c_int,
    pub progressive: ::core::ffi::c_int,
    pub dict: xmlDictPtr,
    pub atts: *mut *const xmlChar,
    pub maxatts: ::core::ffi::c_int,
    pub docdict: ::core::ffi::c_int,
    pub str_xml: *const xmlChar,
    pub str_xmlns: *const xmlChar,
    pub str_xml_ns: *const xmlChar,
    pub sax2: ::core::ffi::c_int,
    pub nsNr: ::core::ffi::c_int,
    pub nsMax: ::core::ffi::c_int,
    pub nsTab: *mut *const xmlChar,
    pub attallocs: *mut ::core::ffi::c_int,
    pub pushTab: *mut xmlStartTag,
    pub attsDefault: xmlHashTablePtr,
    pub attsSpecial: xmlHashTablePtr,
    pub nsWellFormed: ::core::ffi::c_int,
    pub options: ::core::ffi::c_int,
    pub dictNames: ::core::ffi::c_int,
    pub freeElemsNr: ::core::ffi::c_int,
    pub freeElems: xmlNodePtr,
    pub freeAttrsNr: ::core::ffi::c_int,
    pub freeAttrs: xmlAttrPtr,
    pub lastError: xmlError,
    pub parseMode: xmlParserMode,
    pub nbentities: ::core::ffi::c_ulong,
    pub sizeentities: ::core::ffi::c_ulong,
    pub nodeInfo: *mut xmlParserNodeInfo,
    pub nodeInfoNr: ::core::ffi::c_int,
    pub nodeInfoMax: ::core::ffi::c_int,
    pub nodeInfoTab: *mut xmlParserNodeInfo,
    pub input_id: ::core::ffi::c_int,
    pub sizeentcopy: ::core::ffi::c_ulong,
}
pub type xmlParserNodeInfo = _xmlParserNodeInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfo {
    pub node: *const _xmlNode,
    pub begin_pos: ::core::ffi::c_ulong,
    pub begin_line: ::core::ffi::c_ulong,
    pub end_pos: ::core::ffi::c_ulong,
    pub end_line: ::core::ffi::c_ulong,
}
pub type xmlParserMode = ::core::ffi::c_uint;
pub const XML_PARSE_READER: xmlParserMode = 5;
pub const XML_PARSE_PUSH_SAX: xmlParserMode = 4;
pub const XML_PARSE_PUSH_DOM: xmlParserMode = 3;
pub const XML_PARSE_SAX: xmlParserMode = 2;
pub const XML_PARSE_DOM: xmlParserMode = 1;
pub const XML_PARSE_UNKNOWN: xmlParserMode = 0;
pub type xmlError = _xmlError;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlError {
    pub domain: ::core::ffi::c_int,
    pub code: ::core::ffi::c_int,
    pub message: *mut ::core::ffi::c_char,
    pub level: xmlErrorLevel,
    pub file: *mut ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
    pub str1: *mut ::core::ffi::c_char,
    pub str2: *mut ::core::ffi::c_char,
    pub str3: *mut ::core::ffi::c_char,
    pub int1: ::core::ffi::c_int,
    pub int2: ::core::ffi::c_int,
    pub ctxt: *mut ::core::ffi::c_void,
    pub node: *mut ::core::ffi::c_void,
}
pub type xmlErrorLevel = ::core::ffi::c_uint;
pub const XML_ERR_FATAL: xmlErrorLevel = 3;
pub const XML_ERR_ERROR: xmlErrorLevel = 2;
pub const XML_ERR_WARNING: xmlErrorLevel = 1;
pub const XML_ERR_NONE: xmlErrorLevel = 0;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlStartTag = _xmlStartTag;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlParserInputState = ::core::ffi::c_int;
pub const XML_PARSER_PUBLIC_LITERAL: xmlParserInputState = 16;
pub const XML_PARSER_IGNORE: xmlParserInputState = 15;
pub const XML_PARSER_EPILOG: xmlParserInputState = 14;
pub const XML_PARSER_SYSTEM_LITERAL: xmlParserInputState = 13;
pub const XML_PARSER_ATTRIBUTE_VALUE: xmlParserInputState = 12;
pub const XML_PARSER_ENTITY_VALUE: xmlParserInputState = 11;
pub const XML_PARSER_ENTITY_DECL: xmlParserInputState = 10;
pub const XML_PARSER_END_TAG: xmlParserInputState = 9;
pub const XML_PARSER_CDATA_SECTION: xmlParserInputState = 8;
pub const XML_PARSER_CONTENT: xmlParserInputState = 7;
pub const XML_PARSER_START_TAG: xmlParserInputState = 6;
pub const XML_PARSER_COMMENT: xmlParserInputState = 5;
pub const XML_PARSER_PROLOG: xmlParserInputState = 4;
pub const XML_PARSER_DTD: xmlParserInputState = 3;
pub const XML_PARSER_PI: xmlParserInputState = 2;
pub const XML_PARSER_MISC: xmlParserInputState = 1;
pub const XML_PARSER_START: xmlParserInputState = 0;
pub const XML_PARSER_EOF: xmlParserInputState = -1;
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
pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfoSeq {
    pub maximum: ::core::ffi::c_ulong,
    pub length: ::core::ffi::c_ulong,
    pub buffer: *mut xmlParserNodeInfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXHandler {
    pub internalSubset: internalSubsetSAXFunc,
    pub isStandalone: isStandaloneSAXFunc,
    pub hasInternalSubset: hasInternalSubsetSAXFunc,
    pub hasExternalSubset: hasExternalSubsetSAXFunc,
    pub resolveEntity: resolveEntitySAXFunc,
    pub getEntity: getEntitySAXFunc,
    pub entityDecl: entityDeclSAXFunc,
    pub notationDecl: notationDeclSAXFunc,
    pub attributeDecl: attributeDeclSAXFunc,
    pub elementDecl: elementDeclSAXFunc,
    pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
    pub setDocumentLocator: setDocumentLocatorSAXFunc,
    pub startDocument: startDocumentSAXFunc,
    pub endDocument: endDocumentSAXFunc,
    pub startElement: startElementSAXFunc,
    pub endElement: endElementSAXFunc,
    pub reference: referenceSAXFunc,
    pub characters: charactersSAXFunc,
    pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
    pub processingInstruction: processingInstructionSAXFunc,
    pub comment: commentSAXFunc,
    pub warning: warningSAXFunc,
    pub error: errorSAXFunc,
    pub fatalError: fatalErrorSAXFunc,
    pub getParameterEntity: getParameterEntitySAXFunc,
    pub cdataBlock: cdataBlockSAXFunc,
    pub externalSubset: externalSubsetSAXFunc,
    pub initialized: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
    pub startElementNs: startElementNsSAX2Func,
    pub endElementNs: endElementNsSAX2Func,
    pub serror: xmlStructuredErrorFunc,
}
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type endElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type startElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        *mut *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut *const xmlChar,
    ) -> (),
>;
pub type externalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type cdataBlockSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type getParameterEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type fatalErrorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type errorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type warningSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type commentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type processingInstructionSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
>;
pub type ignorableWhitespaceSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type charactersSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type referenceSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type endElementSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type startElementSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *mut *const xmlChar,
    ) -> (),
>;
pub type endDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type startDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type setDocumentLocatorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlSAXLocatorPtr) -> (),
>;
pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
pub type xmlSAXLocator = _xmlSAXLocator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXLocator {
    pub getPublicId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getSystemId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getLineNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
    pub getColumnNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
}
pub type unparsedEntityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type elementDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        xmlElementContentPtr,
    ) -> (),
>;
pub type xmlElementContentPtr = *mut xmlElementContent;
pub type xmlElementContent = _xmlElementContent;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlElementContent {
    pub type_0: xmlElementContentType,
    pub ocur: xmlElementContentOccur,
    pub name: *const xmlChar,
    pub c1: *mut _xmlElementContent,
    pub c2: *mut _xmlElementContent,
    pub parent: *mut _xmlElementContent,
    pub prefix: *const xmlChar,
}
pub type xmlElementContentOccur = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_PLUS: xmlElementContentOccur = 4;
pub const XML_ELEMENT_CONTENT_MULT: xmlElementContentOccur = 3;
pub const XML_ELEMENT_CONTENT_OPT: xmlElementContentOccur = 2;
pub const XML_ELEMENT_CONTENT_ONCE: xmlElementContentOccur = 1;
pub type xmlElementContentType = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_OR: xmlElementContentType = 4;
pub const XML_ELEMENT_CONTENT_SEQ: xmlElementContentType = 3;
pub const XML_ELEMENT_CONTENT_ELEMENT: xmlElementContentType = 2;
pub const XML_ELEMENT_CONTENT_PCDATA: xmlElementContentType = 1;
pub type attributeDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *const xmlChar,
        xmlEnumerationPtr,
    ) -> (),
>;
pub type xmlEnumerationPtr = *mut xmlEnumeration;
pub type xmlEnumeration = _xmlEnumeration;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEnumeration {
    pub next: *mut _xmlEnumeration,
    pub name: *const xmlChar,
}
pub type notationDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type entityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        *const xmlChar,
        *const xmlChar,
        *mut xmlChar,
    ) -> (),
>;
pub type getEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type resolveEntitySAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlParserInputPtr,
>;
pub type hasExternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type hasInternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type isStandaloneSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type internalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type xmlParserCtxt = _xmlParserCtxt;
pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
pub type xmlSAXHandler = _xmlSAXHandler;
pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
pub type xmlNsPtr = *mut xmlNs;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const XML_PARSE_BIG_LINES: C2RustUnnamed_15 = 4194304;
pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_15 = 2097152;
pub const XML_PARSE_OLDSAX: C2RustUnnamed_15 = 1048576;
pub const XML_PARSE_HUGE: C2RustUnnamed_15 = 524288;
pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_15 = 262144;
pub const XML_PARSE_OLD10: C2RustUnnamed_15 = 131072;
pub const XML_PARSE_COMPACT: C2RustUnnamed_15 = 65536;
pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_15 = 32768;
pub const XML_PARSE_NOCDATA: C2RustUnnamed_15 = 16384;
pub const XML_PARSE_NSCLEAN: C2RustUnnamed_15 = 8192;
pub const XML_PARSE_NODICT: C2RustUnnamed_15 = 4096;
pub const XML_PARSE_NONET: C2RustUnnamed_15 = 2048;
pub const XML_PARSE_XINCLUDE: C2RustUnnamed_15 = 1024;
pub const XML_PARSE_SAX1: C2RustUnnamed_15 = 512;
pub const XML_PARSE_NOBLANKS: C2RustUnnamed_15 = 256;
pub const XML_PARSE_PEDANTIC: C2RustUnnamed_15 = 128;
pub const XML_PARSE_NOWARNING: C2RustUnnamed_15 = 64;
pub const XML_PARSE_NOERROR: C2RustUnnamed_15 = 32;
pub const XML_PARSE_DTDVALID: C2RustUnnamed_15 = 16;
pub const XML_PARSE_DTDATTR: C2RustUnnamed_15 = 8;
pub const XML_PARSE_DTDLOAD: C2RustUnnamed_15 = 4;
pub const XML_PARSE_NOENT: C2RustUnnamed_15 = 2;
pub const XML_PARSE_RECOVER: C2RustUnnamed_15 = 1;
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
pub type lxb_status_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document_parse_cb_t {
    pub script: lxb_html_document_parse_cb_f,
    pub style: lxb_html_document_parse_cb_f,
}
pub type lxb_html_document_parse_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_dom_node_t) -> lxb_status_t,
>;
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
pub type lxb_char_t = ::core::ffi::c_uchar;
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
pub type lxb_tag_id_t = uintptr_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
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
pub type lxb_html_tokenizer_t = lxb_html_tokenizer;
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
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OK: lexbor_libxml2_bridge_status = 0;
pub type lexbor_libxml2_bridge_status = ::core::ffi::c_uint;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OOM: lexbor_libxml2_bridge_status = 4;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_OVERFLOW: lexbor_libxml2_bridge_status = 3;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_FATAL_PARSE: lexbor_libxml2_bridge_status = 2;
pub const LEXBOR_LIBXML2_BRIDGE_STATUS_CANNOT_INIT: lexbor_libxml2_bridge_status = 1;
pub const LXB_STATUS_OK: C2RustUnnamed_18 = 0;
pub const LXB_ENCODING_REPLACEMENT_SIZE: C2RustUnnamed_22 = 3;
pub type lxb_codepoint_t = uint32_t;
pub const LXB_ENCODING_MAX_CODEPOINT: C2RustUnnamed_22 = 1114111;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_decode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_codepoint_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_codepoint_t,
    pub replace_len: size_t,
    pub codepoint: lxb_codepoint_t,
    pub second_codepoint: lxb_codepoint_t,
    pub prepend: bool,
    pub have_error: bool,
    pub status: lxb_status_t,
    pub u: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub utf_8: lxb_encoding_ctx_utf_8_t,
    pub gb18030: lxb_encoding_ctx_gb18030_t,
    pub lead: ::core::ffi::c_uint,
    pub euc_jp: lxb_encoding_ctx_euc_jp_t,
    pub iso_2022_jp: lxb_encoding_ctx_2022_jp_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_2022_jp_t {
    pub lead: lxb_char_t,
    pub prepand: lxb_char_t,
    pub state: ::core::ffi::c_uint,
    pub out_state: ::core::ffi::c_uint,
    pub out_flag: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_euc_jp_t {
    pub lead: lxb_char_t,
    pub is_jis0212: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_gb18030_t {
    pub first: lxb_char_t,
    pub second: lxb_char_t,
    pub third: lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_utf_8_t {
    pub need: ::core::ffi::c_uint,
    pub lower: lxb_char_t,
    pub upper: lxb_char_t,
}
pub type lxb_encoding_data_t = lxb_encoding_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_data {
    pub encoding: lxb_encoding_t,
    pub encode: lxb_encoding_encode_f,
    pub decode: lxb_encoding_decode_f,
    pub encode_single: lxb_encoding_encode_single_f,
    pub decode_single: lxb_encoding_decode_single_f,
    pub name: *mut lxb_char_t,
}
pub type lxb_encoding_decode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_codepoint_t,
>;
pub type lxb_encoding_encode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *mut lxb_char_t,
        *const lxb_char_t,
        lxb_codepoint_t,
    ) -> int8_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_encode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_char_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_char_t,
    pub replace_len: size_t,
    pub state: ::core::ffi::c_uint,
}
pub type lxb_encoding_decode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_status_t,
>;
pub type lxb_encoding_encode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *const lxb_codepoint_t,
        *const lxb_codepoint_t,
    ) -> lxb_status_t,
>;
pub type lxb_encoding_t = ::core::ffi::c_uint;
pub const LXB_ENCODING_LAST_ENTRY: lxb_encoding_t = 43;
pub const LXB_ENCODING_X_USER_DEFINED: lxb_encoding_t = 42;
pub const LXB_ENCODING_X_MAC_CYRILLIC: lxb_encoding_t = 41;
pub const LXB_ENCODING_WINDOWS_874: lxb_encoding_t = 40;
pub const LXB_ENCODING_WINDOWS_1258: lxb_encoding_t = 39;
pub const LXB_ENCODING_WINDOWS_1257: lxb_encoding_t = 38;
pub const LXB_ENCODING_WINDOWS_1256: lxb_encoding_t = 37;
pub const LXB_ENCODING_WINDOWS_1255: lxb_encoding_t = 36;
pub const LXB_ENCODING_WINDOWS_1254: lxb_encoding_t = 35;
pub const LXB_ENCODING_WINDOWS_1253: lxb_encoding_t = 34;
pub const LXB_ENCODING_WINDOWS_1252: lxb_encoding_t = 33;
pub const LXB_ENCODING_WINDOWS_1251: lxb_encoding_t = 32;
pub const LXB_ENCODING_WINDOWS_1250: lxb_encoding_t = 31;
pub const LXB_ENCODING_REPLACEMENT: lxb_encoding_t = 30;
pub const LXB_ENCODING_MACINTOSH: lxb_encoding_t = 29;
pub const LXB_ENCODING_GB18030: lxb_encoding_t = 28;
pub const LXB_ENCODING_UTF_8: lxb_encoding_t = 27;
pub const LXB_ENCODING_UTF_16LE: lxb_encoding_t = 26;
pub const LXB_ENCODING_UTF_16BE: lxb_encoding_t = 25;
pub const LXB_ENCODING_SHIFT_JIS: lxb_encoding_t = 24;
pub const LXB_ENCODING_KOI8_U: lxb_encoding_t = 23;
pub const LXB_ENCODING_KOI8_R: lxb_encoding_t = 22;
pub const LXB_ENCODING_ISO_8859_8_I: lxb_encoding_t = 21;
pub const LXB_ENCODING_ISO_8859_8: lxb_encoding_t = 20;
pub const LXB_ENCODING_ISO_8859_7: lxb_encoding_t = 19;
pub const LXB_ENCODING_ISO_8859_6: lxb_encoding_t = 18;
pub const LXB_ENCODING_ISO_8859_5: lxb_encoding_t = 17;
pub const LXB_ENCODING_ISO_8859_4: lxb_encoding_t = 16;
pub const LXB_ENCODING_ISO_8859_3: lxb_encoding_t = 15;
pub const LXB_ENCODING_ISO_8859_2: lxb_encoding_t = 14;
pub const LXB_ENCODING_ISO_8859_16: lxb_encoding_t = 13;
pub const LXB_ENCODING_ISO_8859_15: lxb_encoding_t = 12;
pub const LXB_ENCODING_ISO_8859_14: lxb_encoding_t = 11;
pub const LXB_ENCODING_ISO_8859_13: lxb_encoding_t = 10;
pub const LXB_ENCODING_ISO_8859_10: lxb_encoding_t = 9;
pub const LXB_ENCODING_ISO_2022_JP: lxb_encoding_t = 8;
pub const LXB_ENCODING_IBM866: lxb_encoding_t = 7;
pub const LXB_ENCODING_GBK: lxb_encoding_t = 6;
pub const LXB_ENCODING_EUC_KR: lxb_encoding_t = 5;
pub const LXB_ENCODING_EUC_JP: lxb_encoding_t = 4;
pub const LXB_ENCODING_BIG5: lxb_encoding_t = 3;
pub const LXB_ENCODING_UNDEFINED: lxb_encoding_t = 2;
pub const LXB_ENCODING_AUTO: lxb_encoding_t = 1;
pub const LXB_ENCODING_DEFAULT: lxb_encoding_t = 0;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed_18 = 9;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_data_t {
    pub entry: lexbor_hash_entry_t,
    pub ns_id: lxb_ns_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub const LXB_NS__UNDEF: C2RustUnnamed_20 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_tag_data_t {
    pub entry: lexbor_hash_entry_t,
    pub tag_id: lxb_tag_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub const LXB_TAG__UNDEF: C2RustUnnamed_19 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_in_scope_ns {
    pub list: *mut xmlNsPtr,
    pub count: size_t,
    pub origin_is_ns_compat: bool,
}
pub type xmlSaveCtxtPtr = *mut xmlSaveCtxt;
pub type xmlSaveCtxt = _xmlSaveCtxt;
pub const XML_SAVE_AS_XML: C2RustUnnamed_21 = 32;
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
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed_18 = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed_18 = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed_18 = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed_18 = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed_18 = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed_18 = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed_18 = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed_18 = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed_18 = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed_18 = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed_18 = 10;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed_18 = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed_18 = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed_18 = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed_18 = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed_18 = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed_18 = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed_18 = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed_18 = 1;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_19 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_19 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_19 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_19 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_19 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_19 = 193;
pub const LXB_TAG_U: C2RustUnnamed_19 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_19 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_19 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_19 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_19 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_19 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_19 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_19 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_19 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_19 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_19 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_19 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_19 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_19 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_19 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_19 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_19 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_19 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_19 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_19 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_19 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_19 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_19 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_19 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_19 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_19 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_19 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_19 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_19 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_19 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_19 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_19 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_19 = 160;
pub const LXB_TAG_S: C2RustUnnamed_19 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_19 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_19 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_19 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_19 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_19 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_19 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_19 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_19 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_19 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_19 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_19 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_19 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_19 = 146;
pub const LXB_TAG_P: C2RustUnnamed_19 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_19 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_19 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_19 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_19 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_19 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_19 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_19 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_19 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_19 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_19 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_19 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_19 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_19 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_19 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_19 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_19 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_19 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_19 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_19 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_19 = 125;
pub const LXB_TAG_META: C2RustUnnamed_19 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_19 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_19 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_19 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_19 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_19 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_19 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_19 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_19 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_19 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_19 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_19 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_19 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_19 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_19 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_19 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_19 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_19 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_19 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_19 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_19 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_19 = 103;
pub const LXB_TAG_I: C2RustUnnamed_19 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_19 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_19 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_19 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_19 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_19 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_19 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_19 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_19 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_19 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_19 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_19 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_19 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_19 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_19 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_19 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_19 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_19 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_19 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_19 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_19 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_19 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_19 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_19 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_19 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_19 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_19 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_19 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_19 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_19 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_19 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_19 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_19 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_19 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_19 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_19 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_19 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_19 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_19 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_19 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_19 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_19 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_19 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_19 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_19 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_19 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_19 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_19 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_19 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_19 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_19 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_19 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_19 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_19 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_19 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_19 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_19 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_19 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_19 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_19 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_19 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_19 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_19 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_19 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_19 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_19 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_19 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_19 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_19 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_19 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_19 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_19 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_19 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_19 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_19 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_19 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_19 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_19 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_19 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_19 = 23;
pub const LXB_TAG_B: C2RustUnnamed_19 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_19 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_19 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_19 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_19 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_19 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_19 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_19 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_19 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_19 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_19 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_19 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_19 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_19 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_19 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_19 = 7;
pub const LXB_TAG_A: C2RustUnnamed_19 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_19 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_19 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_19 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_19 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_19 = 1;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_20 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_20 = 7;
pub const LXB_NS_XML: C2RustUnnamed_20 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_20 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_20 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_20 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_20 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_20 = 1;
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const XML_SAVE_WSNONSIG: C2RustUnnamed_21 = 128;
pub const XML_SAVE_AS_HTML: C2RustUnnamed_21 = 64;
pub const XML_SAVE_XHTML: C2RustUnnamed_21 = 16;
pub const XML_SAVE_NO_XHTML: C2RustUnnamed_21 = 8;
pub const XML_SAVE_NO_EMPTY: C2RustUnnamed_21 = 4;
pub const XML_SAVE_NO_DECL: C2RustUnnamed_21 = 2;
pub const XML_SAVE_FORMAT: C2RustUnnamed_21 = 1;
pub type C2RustUnnamed_22 = ::core::ffi::c_uint;
pub const LXB_ENCODING_ERROR_CODEPOINT: C2RustUnnamed_22 = 2097151;
pub const LXB_ENCODING_REPLACEMENT_CODEPOINT: C2RustUnnamed_22 = 65533;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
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
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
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
pub const XML_MAX_DICTIONARY_LIMIT: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn php_libxml_sanitize_parse_ctxt_options(mut ctxt: xmlParserCtxtPtr) {
    (*ctxt).loadsubset = 0 as ::core::ffi::c_int;
    (*ctxt).validate = 0 as ::core::ffi::c_int;
    (*ctxt).pedantic = 0 as ::core::ffi::c_int;
    (*ctxt).replaceEntities = 0 as ::core::ffi::c_int;
    (*ctxt).linenumbers = 0 as ::core::ffi::c_int;
    (*ctxt).keepBlanks = 1 as ::core::ffi::c_int;
    (*ctxt).options = 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 16149848969199850203;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 16149848969199850203;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        16149848969199850203 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc(
            (*str).s as *mut zend_string,
            (*(*str).s).len,
            persistent,
        ) as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn php_dom_get_private_data(
    mut intern: *mut dom_object,
) -> *mut php_dom_private_data {
    return (*(*intern).document).private_data as *mut php_dom_private_data;
}
unsafe extern "C" fn dom_inner_html_write_string(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
) -> zend_result {
    let mut output: *mut smart_str = application_data as *mut smart_str;
    smart_str_appends(output, buf);
    return SUCCESS;
}
unsafe extern "C" fn dom_inner_html_write_string_len(
    mut application_data: *mut ::core::ffi::c_void,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut output: *mut smart_str = application_data as *mut smart_str;
    smart_str_appendl(output, buf, len);
    return SUCCESS;
}
unsafe extern "C" fn dom_write_smart_str(
    mut context: *mut ::core::ffi::c_void,
    mut buffer: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut str: *mut smart_str = context as *mut smart_str;
    smart_str_appendl(str, buffer, len as size_t);
    return len;
}
unsafe extern "C" fn dom_element_html_fragment_serialize(
    mut obj: *mut dom_object,
    mut node: xmlNodePtr,
) -> *mut zend_string {
    let mut context_document: *const xmlDoc = (*node).doc;
    if (*context_document).type_0 as ::core::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut output: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut ctx: dom_html5_serialize_context = dom_html5_serialize_context {
            write_string: None,
            write_string_len: None,
            application_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            private_data: ::core::ptr::null_mut::<php_dom_private_data>(),
        };
        ctx.private_data = php_dom_get_private_data(obj) as *mut php_dom_private_data;
        ctx.application_data = &raw mut output as *mut ::core::ffi::c_void;
        ctx.write_string = Some(
            dom_inner_html_write_string
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
            >;
        ctx.write_string_len = Some(
            dom_inner_html_write_string_len
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
            >;
        dom_html5_serialize(&raw mut ctx, node as *const xmlNode);
        return smart_str_extract(&raw mut output);
    } else {
        let mut status: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        let mut str: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut ctxt: xmlSaveCtxtPtr = xmlSaveToIO(
            Some(
                dom_write_smart_str
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            None,
            &raw mut str as *mut ::core::ffi::c_void,
            b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
            XML_SAVE_AS_XML as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_present(ctxt.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut handler: xmlCharEncodingHandlerPtr = xmlFindCharEncodingHandler(
                b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut out: xmlOutputBufferPtr = xmlOutputBufferCreateIO(
                Some(
                    dom_write_smart_str
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_char,
                            ::core::ffi::c_int,
                        ) -> ::core::ffi::c_int,
                ),
                None,
                &raw mut str as *mut ::core::ffi::c_void,
                handler,
            );
            if php_zend_type_core::ptr_is_present(out.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut private_data: *mut php_dom_private_data = php_dom_get_private_data(
                    obj,
                ) as *mut php_dom_private_data;
                let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
                status = 0 as ::core::ffi::c_int;
                while php_zend_type_core::ptr_is_present(child.is_null()) && status == 0 as ::core::ffi::c_int {
                    status = dom_xml_serialize(
                        ctxt,
                        out,
                        child,
                        false_0 != 0,
                        true_0 != 0,
                        private_data,
                    );
                    child = (*child).next as xmlNodePtr;
                }
                status |= xmlOutputBufferFlush(out);
                status |= xmlOutputBufferClose(out);
            }
            status |= xmlSaveClose(ctxt);
            xmlCharEncCloseFunc(handler as *mut xmlCharEncodingHandler);
        }
        if (status < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            smart_str_free_ex(&raw mut str, false_0 != 0);
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                php_dom_throw_error_with_message(
                    SYNTAX_ERR,
                    b"The resulting XML serialization is not well-formed\0" as *const u8
                        as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
            }
            return ::core::ptr::null_mut::<zend_string>();
        }
        return smart_str_extract(&raw mut str);
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_inner_html_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut node: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut serialization: *mut zend_string = dom_element_html_fragment_serialize(
        obj,
        node as xmlNodePtr,
    );
    if php_zend_type_core::ptr_is_absent(serialization.is_null()) {
        return FAILURE;
    }
    let mut __z: *mut zval = retval;
    let mut __s: *mut zend_string = serialization;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn dom_html_fragment_lexbor_parse(
    mut document: *mut lxb_html_document_t,
    mut element: *mut lxb_dom_element_t,
    mut input: *const zend_string,
) -> *mut lxb_dom_node_t {
    let mut status: lxb_status_t = lxb_html_document_parse_fragment_chunk_begin(
        document,
        element,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    let mut encoding_data: *const lxb_encoding_data_t = lxb_encoding_data(
        LXB_ENCODING_UTF_8,
    );
    let mut decode: lxb_encoding_decode_t = lxb_encoding_decode_t {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        buffer_out: ::core::ptr::null_mut::<lxb_codepoint_t>(),
        buffer_length: 0,
        buffer_used: 0,
        replace_to: ::core::ptr::null::<lxb_codepoint_t>(),
        replace_len: 0,
        codepoint: 0,
        second_codepoint: 0,
        prepend: false,
        have_error: false,
        status: 0,
        u: C2RustUnnamed_17 {
            utf_8: lxb_encoding_ctx_utf_8_t {
                need: 0,
                lower: 0,
                upper: 0,
            },
        },
    };
    lxb_encoding_decode_init_single(&raw mut decode, encoding_data);
    let mut buf_ref: *const lxb_char_t = &raw const (*input).val
        as *const ::core::ffi::c_char as *const lxb_char_t;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*input).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t) {
        status = lxb_html_document_parse_fragment_chunk(document, buf_ref, (*input).len);
        if (status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    } else {
        let mut buf_end: *const lxb_char_t = buf_ref.offset((*input).len as isize);
        let mut last_output: *const lxb_char_t = buf_ref;
        while buf_ref < buf_end {
            if decode.u.utf_8.need == 0 as ::core::ffi::c_uint
                && (*buf_ref as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
            {
                buf_ref = buf_ref.offset(1);
            } else {
                let mut buf_ref_backup: *const lxb_char_t = buf_ref;
                let mut codepoint: lxb_codepoint_t = lxb_encoding_decode_utf_8_single(
                    &raw mut decode,
                    &raw mut buf_ref,
                    buf_end,
                );
                if (codepoint
                    > LXB_ENCODING_MAX_CODEPOINT as ::core::ffi::c_int
                        as lxb_codepoint_t) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    status = lxb_html_document_parse_fragment_chunk(
                        document,
                        last_output,
                        buf_ref_backup.offset_from(last_output) as ::core::ffi::c_long
                            as size_t,
                    );
                    if (status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return ::core::ptr::null_mut::<lxb_dom_node_t>();
                    }
                    status = lxb_html_document_parse_fragment_chunk(
                        document,
                        LXB_ENCODING_REPLACEMENT_BYTES,
                        LXB_ENCODING_REPLACEMENT_SIZE as ::core::ffi::c_int as size_t,
                    );
                    if (status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return ::core::ptr::null_mut::<lxb_dom_node_t>();
                    }
                    last_output = buf_ref;
                }
            }
        }
        if buf_ref != last_output {
            status = lxb_html_document_parse_fragment_chunk(
                document,
                last_output,
                buf_ref.offset_from(last_output) as ::core::ffi::c_long as size_t,
            );
            if (status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<lxb_dom_node_t>();
            }
        }
    }
    return lxb_html_document_parse_fragment_chunk_end(document);
}
unsafe extern "C" fn dom_translate_quirks_mode(
    mut quirks_mode: php_libxml_quirks_mode,
) -> lxb_dom_document_cmode_t {
    match quirks_mode as ::core::ffi::c_uint {
        0 => return LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS,
        2 => return LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS,
        1 => return LXB_DOM_DOCUMENT_CMODE_QUIRKS,
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn dom_html_fragment_parsing_algorithm(
    mut obj: *mut dom_object,
    mut context_node: xmlNodePtr,
    mut input: *const zend_string,
    mut quirks_mode: php_libxml_quirks_mode,
    mut is_template: bool,
) -> xmlNodePtr {
    let mut document: *mut lxb_html_document_t = lxb_html_document_create();
    (*document).dom_document.compat_mode = dom_translate_quirks_mode(quirks_mode);
    let mut element: *mut lxb_dom_element_t = lxb_dom_element_interface_create(
        &raw mut (*document).dom_document,
    );
    let mut tag_data: *const lxb_tag_data_t = lxb_tag_data_by_name(
        (*document).dom_document.tags,
        (*context_node).name as *mut lxb_char_t,
        xmlStrlen((*context_node).name) as size_t,
    );
    (*element).node.local_name = (if php_zend_type_core::ptr_is_absent(tag_data.is_null()) {
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t
    } else {
        (*tag_data).tag_id
    }) as uintptr_t;
    let mut ns_uri: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut ns_uri_len: size_t = 0;
    if php_zend_type_core::ptr_is_absent((*context_node).ns.is_null()) || (*(*context_node).ns).href.is_null() {
        ns_uri = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        ns_uri_len = 0 as size_t;
    } else {
        ns_uri = (*(*context_node).ns).href as *const lxb_char_t;
        ns_uri_len = xmlStrlen(ns_uri as *const xmlChar) as size_t;
    }
    let mut ns_data: *const lxb_ns_data_t = lxb_ns_data_by_link(
        (*document).dom_document.ns,
        ns_uri,
        ns_uri_len,
    );
    (*element).node.ns = (if php_zend_type_core::ptr_is_absent(ns_data.is_null()) {
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t
    } else {
        (*ns_data).ns_id
    }) as uintptr_t;
    let mut node: *mut lxb_dom_node_t = dom_html_fragment_lexbor_parse(
        document,
        element,
        input,
    );
    let mut fragment: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*(*context_node).doc).dict.is_null() {
            (*(*context_node).doc).dict = xmlDictCreate() as *mut _xmlDict;
            xmlDictSetLimit(
                (*(*context_node).doc).dict as xmlDictPtr,
                XML_MAX_DICTIONARY_LIMIT as size_t,
            );
        }
        let mut status: lexbor_libxml2_bridge_status = lexbor_libxml2_bridge_convert_fragment(
            (*node).last_child,
            (*context_node).doc as xmlDocPtr,
            &raw mut fragment,
            true_0 != 0,
            true_0 != 0,
            is_template,
            php_dom_get_private_data(obj),
        );
        if (status as ::core::ffi::c_uint
            != LEXBOR_LIBXML2_BRIDGE_STATUS_OK as ::core::ffi::c_int
                as ::core::ffi::c_uint) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        }
    } else {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
    }
    lxb_html_document_destroy(document);
    return fragment;
}
unsafe extern "C" fn dom_xml_parser_tag_name(
    mut context_node: *const xmlNode,
    mut parser: xmlParserCtxtPtr,
) {
    if php_zend_type_core::ptr_is_present((*context_node).ns.is_null()) && !(*(*context_node).ns).prefix.is_null() {
        xmlParseChunk(
            parser,
            (*(*context_node).ns).prefix as *const ::core::ffi::c_char,
            xmlStrlen((*(*context_node).ns).prefix),
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            b":\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    xmlParseChunk(
        parser,
        (*context_node).name as *const ::core::ffi::c_char,
        xmlStrlen((*context_node).name),
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn dom_xml_fragment_parsing_algorithm_parse(
    mut ns_mapper: *mut php_dom_libxml_ns_mapper,
    mut context_node: *const xmlNode,
    mut input: *const zend_string,
    mut parser: xmlParserCtxtPtr,
) {
    xmlParseChunk(
        parser,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    dom_xml_parser_tag_name(context_node, parser);
    let mut in_scope_ns: php_dom_in_scope_ns = php_dom_get_in_scope_ns(
        ns_mapper as *mut php_dom_libxml_ns_mapper,
        context_node,
        true_0 != 0,
    );
    let mut i: size_t = 0 as size_t;
    while i < in_scope_ns.count {
        let mut ns: *const xmlNs = *in_scope_ns.list.offset(i as isize) as *const xmlNs;
        xmlParseChunk(
            parser,
            b" xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            (*ns).prefix as *const ::core::ffi::c_char,
            xmlStrlen((*ns).prefix),
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            (*ns).href as *const ::core::ffi::c_char,
            xmlStrlen((*ns).href),
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        i = i.wrapping_add(1);
    }
    php_dom_in_scope_ns_destroy(&raw mut in_scope_ns);
    let mut default_ns: *const ::core::ffi::c_char = dom_locate_a_namespace(
        context_node,
        ::core::ptr::null::<zend_string>(),
    );
    if php_zend_type_core::ptr_is_present(default_ns.is_null()) {
        xmlParseChunk(
            parser,
            b" xmlns=\"\0" as *const u8 as *const ::core::ffi::c_char,
            8 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            default_ns,
            strlen(default_ns) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xmlParseChunk(
            parser,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    xmlParseChunk(
        parser,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xmlParseChunk(
        parser,
        &raw const (*input).val as *const ::core::ffi::c_char,
        (*input).len as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xmlParseChunk(
        parser,
        b"</\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    dom_xml_parser_tag_name(context_node, parser);
    xmlParseChunk(
        parser,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn dom_xml_fragment_parsing_algorithm(
    mut obj: *mut dom_object,
    mut context_node: *const xmlNode,
    mut input: *const zend_string,
) -> xmlNodePtr {
    let mut parser: xmlParserCtxtPtr = xmlCreatePushParserCtxt(
        ::core::ptr::null_mut::<xmlSAXHandler>(),
        NULL_0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(parser.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return ::core::ptr::null_mut::<xmlNode>();
    }
    xmlDictFree((*parser).dict);
    if (*(*context_node).doc).dict.is_null() {
        (*(*context_node).doc).dict = xmlDictCreate() as *mut _xmlDict;
        xmlDictSetLimit(
            (*(*context_node).doc).dict as xmlDictPtr,
            XML_MAX_DICTIONARY_LIMIT as size_t,
        );
    }
    (*parser).dict = (*(*context_node).doc).dict as xmlDictPtr;
    php_libxml_sanitize_parse_ctxt_options(parser);
    xmlCtxtUseOptions(
        parser,
        XML_PARSE_IGNORE_ENC as ::core::ffi::c_int
            | XML_PARSE_NOERROR as ::core::ffi::c_int
            | XML_PARSE_NOWARNING as ::core::ffi::c_int,
    );
    let mut encoding: xmlCharEncodingHandlerPtr = xmlFindCharEncodingHandler(
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
    );
    xmlSwitchToEncoding(parser, encoding);
    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(obj)
        as *mut php_dom_libxml_ns_mapper;
    dom_xml_fragment_parsing_algorithm_parse(ns_mapper, context_node, input, parser);
    if php_zend_type_core::value_is_zero((*parser).wellFormed) || php_zend_type_core::value_is_zero((*parser).nsWellFormed) {
        (*parser).dict = ::core::ptr::null_mut::<xmlDict>();
        xmlFreeDoc((*parser).myDoc);
        xmlFreeParserCtxt(parser);
        php_dom_throw_error_with_message(
            SYNTAX_ERR,
            b"XML fragment is not well-formed\0" as *const u8
                as *const ::core::ffi::c_char,
            true_0 != 0,
        );
        return ::core::ptr::null_mut::<xmlNode>();
    }
    let mut doc: xmlDocPtr = (*parser).myDoc;
    xmlFreeParserCtxt(parser);
    if php_zend_type_core::ptr_is_present(doc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*doc).dict = ::core::ptr::null_mut::<_xmlDict>();
        let mut document_element: xmlNodePtr = (*doc).children as xmlNodePtr;
        if php_zend_type_core::ptr_is_absent(document_element.is_null()) || php_zend_type_core::ptr_is_present((*document_element).next.is_null()) {
            xmlFreeDoc(doc);
            php_dom_throw_error_with_message(
                SYNTAX_ERR,
                b"XML fragment is not well-formed\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return ::core::ptr::null_mut::<xmlNode>();
        }
        let mut fragment: xmlNodePtr = xmlNewDocFragment(
            (*context_node).doc as xmlDocPtr,
        );
        if php_zend_type_core::ptr_is_present(fragment.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut child: xmlNodePtr = (*document_element).children as xmlNodePtr;
            xmlSetTreeDoc(document_element, (*context_node).doc as xmlDocPtr);
            xmlAddChildList(fragment, child);
            dom_mark_namespaces_as_attributes_too(
                ns_mapper as *mut php_dom_libxml_ns_mapper,
                doc,
            );
            (*document_element).children = ::core::ptr::null_mut::<_xmlNode>();
            (*document_element).last = ::core::ptr::null_mut::<_xmlNode>();
        }
        xmlFreeDoc(doc);
        return fragment;
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn dom_parse_fragment_ex(
    mut obj: *mut dom_object,
    mut context_node: xmlNodePtr,
    mut input: *const zend_string,
    mut is_template: bool,
) -> xmlNodePtr {
    if (*(*context_node).doc).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return dom_xml_fragment_parsing_algorithm(
            obj,
            context_node as *const xmlNode,
            input,
        )
    } else {
        return dom_html_fragment_parsing_algorithm(
            obj,
            context_node,
            input,
            (*(*obj).document).quirks_mode(),
            is_template,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_parse_fragment(
    mut obj: *mut dom_object,
    mut context_node: xmlNodePtr,
    mut input: *const zend_string,
) -> xmlNodePtr {
    return dom_parse_fragment_ex(obj, context_node, input, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_inner_html_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut context_node: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(context_node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut is_template: bool = php_dom_ns_is_fast(
        context_node as *const xmlNode,
        php_dom_ns_is_html_magic_token,
    ) as ::core::ffi::c_int != 0
        && xmlStrEqual(
            (*context_node).name,
            b"template\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ) != 0;
    let mut fragment: xmlNodePtr = dom_parse_fragment_ex(
        obj,
        context_node as xmlNodePtr,
        (*newval).value.str_0,
        is_template,
    );
    if php_zend_type_core::ptr_is_absent(fragment.is_null()) {
        return FAILURE;
    }
    if is_template {
        context_node = php_dom_ensure_templated_content(
            php_dom_get_private_data(obj) as *mut php_dom_private_data,
            context_node as xmlNodePtr,
        ) as xmlNodePtr;
        if php_zend_type_core::ptr_is_absent(context_node.is_null()) {
            xmlFreeNode(fragment);
            return FAILURE;
        }
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    dom_remove_all_children(context_node as xmlNodePtr);
    return (if php_dom_pre_insert(
        (*obj).document,
        fragment,
        context_node as xmlNodePtr,
        ::core::ptr::null_mut::<xmlNode>(),
    ) as ::core::ffi::c_int != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_outer_html_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut this: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(this.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut element: xmlNode = _xmlNode {
        _private: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_0: 0 as xmlElementType,
        name: ::core::ptr::null::<xmlChar>(),
        children: ::core::ptr::null_mut::<_xmlNode>(),
        last: ::core::ptr::null_mut::<_xmlNode>(),
        parent: ::core::ptr::null_mut::<_xmlNode>(),
        next: ::core::ptr::null_mut::<_xmlNode>(),
        prev: ::core::ptr::null_mut::<_xmlNode>(),
        doc: ::core::ptr::null_mut::<_xmlDoc>(),
        ns: ::core::ptr::null_mut::<xmlNs>(),
        content: ::core::ptr::null_mut::<xmlChar>(),
        properties: ::core::ptr::null_mut::<_xmlAttr>(),
        nsDef: ::core::ptr::null_mut::<xmlNs>(),
        psvi: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        line: 0,
        extra: 0,
    };
    memset(
        &raw mut element as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    element.type_0 = XML_DOCUMENT_FRAG_NODE;
    element.last = this as *mut _xmlNode;
    element.children = element.last;
    element.doc = (*this).doc;
    let mut old_parent: xmlNodePtr = (*this).parent as xmlNodePtr;
    let mut old_next: xmlNodePtr = (*this).next as xmlNodePtr;
    (*this).parent = &raw mut element as *mut _xmlNode;
    (*this).next = ::core::ptr::null_mut::<_xmlNode>();
    let mut serialization: *mut zend_string = dom_element_html_fragment_serialize(
        obj,
        &raw mut element,
    );
    (*this).parent = old_parent as *mut _xmlNode;
    (*this).next = old_next as *mut _xmlNode;
    if php_zend_type_core::ptr_is_absent(serialization.is_null()) {
        return FAILURE;
    }
    let mut __z: *mut zval = retval;
    let mut __s: *mut zend_string = serialization;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_element_outer_html_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut this: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(this.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut parent: xmlNodePtr = (*this).parent as xmlNodePtr;
    let mut created_parent: bool = false_0 != 0;
    if php_zend_type_core::ptr_is_absent(parent.is_null()) {
        return SUCCESS;
    }
    if (*parent).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*parent).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(INVALID_MODIFICATION_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*parent).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut html_ns: xmlNsPtr = php_dom_libxml_ns_mapper_ensure_html_ns(
            php_dom_get_ns_mapper(obj),
        );
        parent = xmlNewDocNode(
            (*parent).doc as xmlDocPtr,
            html_ns,
            b"body\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        created_parent = true_0 != 0;
        if php_zend_type_core::ptr_is_absent(parent.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return FAILURE;
        }
    }
    let mut fragment: xmlNodePtr = dom_parse_fragment(
        obj,
        parent,
        (*newval).value.str_0,
    );
    if php_zend_type_core::ptr_is_absent(fragment.is_null()) {
        if created_parent {
            xmlFreeNode(parent);
        }
        return FAILURE;
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    if !php_dom_pre_insert(
        (*obj).document,
        fragment,
        (*this).parent as xmlNodePtr,
        this as xmlNodePtr,
    ) {
        xmlFreeNode(fragment);
        if created_parent {
            xmlFreeNode(parent);
        }
        return FAILURE;
    }
    xmlUnlinkNode(this as xmlNodePtr);
    if created_parent {
        xmlFreeNode(parent);
    }
    return SUCCESS;
}
pub const LXB_ENCODING_REPLACEMENT_BYTES: *mut lxb_char_t = b"\xEF\xBF\xBD\0"
    as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
#[inline]
unsafe extern "C" fn lxb_encoding_decode_init_single(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        decode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_decode_t>() as size_t,
    );
    (*decode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
