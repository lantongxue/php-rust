// Round 499: `zend_call_stack_position` (Zend/zend_call_stack.h static
// inline) failed to translate in this TU; same faithful stand-in as
// ext_mbstring_mbstring.rs (address of a stack slot).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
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
pub struct _xmlXPathCompExpr {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
    _private: [u8; 0],
}
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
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
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_str_toupper(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn dom_get_strict_error(document: *mut php_libxml_ref_obj) -> bool;
    fn dom_reconcile_ns(doc: xmlDocPtr, nodep: xmlNodePtr);
    fn dom_reconcile_ns_list(doc: xmlDocPtr, nodep: xmlNodePtr, last: xmlNodePtr);
    fn php_dom_normalize_legacy(nodep: xmlNodePtr);
    fn php_dom_normalize_modern(nodep: xmlNodePtr);
    fn dom_hierarchy(parent: xmlNodePtr, child: xmlNodePtr) -> ::core::ffi::c_int;
    fn dom_has_feature(feature: *mut zend_string, version: *mut zend_string) -> bool;
    fn dom_node_is_read_only(node: *const xmlNode) -> bool;
    fn dom_node_children_valid(node: *const xmlNode) -> bool;
    fn php_dom_get_content_into_zval(
        nodep: *const xmlNode,
        target: *mut zval,
        default_is_null: bool,
    );
    fn php_dom_has_sibling_following_node(
        node: xmlNodePtr,
        type_0: xmlElementType,
    ) -> bool;
    fn php_dom_has_sibling_preceding_node(
        node: xmlNodePtr,
        type_0: xmlElementType,
    ) -> bool;
    fn php_dom_update_document_after_clone(
        original: *mut dom_object,
        original_node: xmlNodePtr,
        clone: *mut dom_object,
        cloned_node: xmlNodePtr,
    );
    fn php_dom_instantiate_object_helper(
        return_value: *mut zval,
        ce: *mut zend_class_entry,
        obj: xmlNodePtr,
        parent: *mut dom_object,
    ) -> *mut dom_object;
    fn dom_attr_value_will_change(obj: *mut dom_object, attrp: xmlAttrPtr);
    fn php_dom_create_nullable_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_clone_node(
        ns_mapper: *mut php_dom_libxml_ns_mapper,
        node: xmlNodePtr,
        doc: xmlDocPtr,
        recursive: bool,
    ) -> xmlNodePtr;
    fn dom_relink_ns_decls(links: *mut HashTable, root: xmlNodePtr);
    fn dom_unlink_ns_decls(links: *mut HashTable);
    fn dom_remove_all_children(nodep: xmlNodePtr);
    fn php_dom_fragment_insertion_hierarchy_check_replace(
        parent: xmlNodePtr,
        node: xmlNodePtr,
        child: xmlNodePtr,
    ) -> bool;
    fn php_dom_node_append(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
    );
    fn php_dom_pre_insert(
        document: *mut php_libxml_ref_obj,
        node: xmlNodePtr,
        parent: xmlNodePtr,
        insertion_point: xmlNodePtr,
    ) -> bool;
    fn php_dom_pre_insert_is_parent_invalid(parent: xmlNodePtr) -> bool;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlAllocOutputBuffer(encoder: xmlCharEncodingHandlerPtr) -> xmlOutputBufferPtr;
    fn xmlOutputBufferCreateFilename(
        URI: *const ::core::ffi::c_char,
        encoder: xmlCharEncodingHandlerPtr,
        compression: ::core::ffi::c_int,
    ) -> xmlOutputBufferPtr;
    fn xmlOutputBufferGetContent(out: xmlOutputBufferPtr) -> *const xmlChar;
    fn xmlOutputBufferGetSize(out: xmlOutputBufferPtr) -> size_t;
    fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlNewDocTextLen(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlNewTextLen(content: *const xmlChar, len: ::core::ffi::c_int) -> xmlNodePtr;
    fn xmlGetLineNo(node: *const xmlNode) -> ::core::ffi::c_long;
    fn xmlGetNodePath(node: *const xmlNode) -> *mut xmlChar;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlReplaceNode(old: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlAddPrevSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSearchNsByHref(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        href: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSetNs(node: xmlNodePtr, ns: xmlNsPtr);
    fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar);
    fn xmlNodeSetContentLen(
        cur: xmlNodePtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    );
    fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
    fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
    static mut xmlFree: xmlFreeFunc;
    fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
    fn xmlXPathNewContext(doc: xmlDocPtr) -> xmlXPathContextPtr;
    fn xmlXPathFreeContext(ctxt: xmlXPathContextPtr);
    fn xmlXPathEvalExpression(
        str: *const xmlChar,
        ctxt: xmlXPathContextPtr,
    ) -> xmlXPathObjectPtr;
    fn xmlC14NDocSaveTo(
        doc: xmlDocPtr,
        nodes: xmlNodeSetPtr,
        mode: ::core::ffi::c_int,
        inclusive_ns_prefixes: *mut *mut xmlChar,
        with_comments: ::core::ffi::c_int,
        buf: xmlOutputBufferPtr,
    ) -> ::core::ffi::c_int;
    fn xmlC14NExecute(
        doc: xmlDocPtr,
        is_visible_callback: xmlC14NIsVisibleCallback,
        user_data: *mut ::core::ffi::c_void,
        mode: ::core::ffi::c_int,
        inclusive_ns_prefixes: *mut *mut xmlChar,
        with_comments: ::core::ffi::c_int,
        buf: xmlOutputBufferPtr,
    ) -> ::core::ffi::c_int;
    fn xmlXPathRegisterNs(
        ctxt: xmlXPathContextPtr,
        prefix: *const xmlChar,
        ns_uri: *const xmlChar,
    ) -> ::core::ffi::c_int;
    fn php_libxml_node_free_resource(node: xmlNodePtr);
    static mut dom_node_class_entry: *mut zend_class_entry;
    fn php_dom_object_get_data(obj: xmlNodePtr) -> *mut dom_object;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn php_dom_libxml_private_data_header(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_libxml_private_data_header;
    fn php_dom_ns_mapper_from_private(
        private_data: *mut php_dom_private_data,
    ) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_private_data_create() -> *mut php_dom_private_data;
    fn php_dom_private_data_destroy(data: *mut php_dom_private_data);
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut dom_modern_node_class_entry: *mut zend_class_entry;
    static mut dom_html_document_class_entry: *mut zend_class_entry;
    static mut dom_xml_document_class_entry: *mut zend_class_entry;
    static mut dom_nodelist_class_entry: *mut zend_class_entry;
    static mut dom_modern_nodelist_class_entry: *mut zend_class_entry;
    static mut dom_namednodemap_class_entry: *mut zend_class_entry;
    static mut dom_modern_namednodemap_class_entry: *mut zend_class_entry;
    static mut dom_namespace_node_class_entry: *mut zend_class_entry;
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
    static php_dom_obj_map_attributes: php_dom_obj_map_handler;
    static php_dom_obj_map_child_nodes: php_dom_obj_map_handler;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_reconcile_attribute_namespace_after_insertion(attrp: xmlAttrPtr);
    fn php_dom_ns_is_fast_ex(
        ns: xmlNsPtr,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
    fn php_dom_ns_is_html_and_document_is_html(nodep: *const xmlNode) -> bool;
}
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
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type xmlChar = ::core::ffi::c_uchar;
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
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathContext {
    pub doc: xmlDocPtr,
    pub node: xmlNodePtr,
    pub nb_variables_unused: ::core::ffi::c_int,
    pub max_variables_unused: ::core::ffi::c_int,
    pub varHash: xmlHashTablePtr,
    pub nb_types: ::core::ffi::c_int,
    pub max_types: ::core::ffi::c_int,
    pub types: xmlXPathTypePtr,
    pub nb_funcs_unused: ::core::ffi::c_int,
    pub max_funcs_unused: ::core::ffi::c_int,
    pub funcHash: xmlHashTablePtr,
    pub nb_axis: ::core::ffi::c_int,
    pub max_axis: ::core::ffi::c_int,
    pub axis: xmlXPathAxisPtr,
    pub namespaces: *mut xmlNsPtr,
    pub nsNr: ::core::ffi::c_int,
    pub user: *mut ::core::ffi::c_void,
    pub contextSize: ::core::ffi::c_int,
    pub proximityPosition: ::core::ffi::c_int,
    pub xptr: ::core::ffi::c_int,
    pub here: xmlNodePtr,
    pub origin: xmlNodePtr,
    pub nsHash: xmlHashTablePtr,
    pub varLookupFunc: xmlXPathVariableLookupFunc,
    pub varLookupData: *mut ::core::ffi::c_void,
    pub extra: *mut ::core::ffi::c_void,
    pub function: *const xmlChar,
    pub functionURI: *const xmlChar,
    pub funcLookupFunc: xmlXPathFuncLookupFunc,
    pub funcLookupData: *mut ::core::ffi::c_void,
    pub tmpNsList: *mut xmlNsPtr,
    pub tmpNsNr: ::core::ffi::c_int,
    pub userData: *mut ::core::ffi::c_void,
    pub error: xmlStructuredErrorFunc,
    pub lastError: xmlError,
    pub debugNode: xmlNodePtr,
    pub dict: xmlDictPtr,
    pub flags: ::core::ffi::c_int,
    pub cache: *mut ::core::ffi::c_void,
    pub opLimit: ::core::ffi::c_ulong,
    pub opCount: ::core::ffi::c_ulong,
    pub depth: ::core::ffi::c_int,
}
pub type xmlXPathFuncLookupFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlXPathFunction,
>;
pub type xmlXPathFunction = Option<
    unsafe extern "C" fn(xmlXPathParserContextPtr, ::core::ffi::c_int) -> (),
>;
pub type xmlXPathParserContextPtr = *mut xmlXPathParserContext;
pub type xmlXPathParserContext = _xmlXPathParserContext;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathParserContext {
    pub cur: *const xmlChar,
    pub base: *const xmlChar,
    pub error: ::core::ffi::c_int,
    pub context: xmlXPathContextPtr,
    pub value: xmlXPathObjectPtr,
    pub valueNr: ::core::ffi::c_int,
    pub valueMax: ::core::ffi::c_int,
    pub valueTab: *mut xmlXPathObjectPtr,
    pub comp: xmlXPathCompExprPtr,
    pub xptr: ::core::ffi::c_int,
    pub ancestor: xmlNodePtr,
    pub valueFrame: ::core::ffi::c_int,
}
pub type xmlXPathCompExprPtr = *mut xmlXPathCompExpr;
pub type xmlXPathCompExpr = _xmlXPathCompExpr;
pub type xmlXPathObjectPtr = *mut xmlXPathObject;
pub type xmlXPathObject = _xmlXPathObject;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathObject {
    pub type_0: xmlXPathObjectType,
    pub nodesetval: xmlNodeSetPtr,
    pub boolval: ::core::ffi::c_int,
    pub floatval: ::core::ffi::c_double,
    pub stringval: *mut xmlChar,
    pub user: *mut ::core::ffi::c_void,
    pub index: ::core::ffi::c_int,
    pub user2: *mut ::core::ffi::c_void,
    pub index2: ::core::ffi::c_int,
}
pub type xmlNodeSetPtr = *mut xmlNodeSet;
pub type xmlNodeSet = _xmlNodeSet;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNodeSet {
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
}
pub type xmlXPathObjectType = ::core::ffi::c_uint;
pub const XPATH_XSLT_TREE: xmlXPathObjectType = 9;
pub const XPATH_USERS: xmlXPathObjectType = 8;
pub const XPATH_LOCATIONSET: xmlXPathObjectType = 7;
pub const XPATH_RANGE: xmlXPathObjectType = 6;
pub const XPATH_POINT: xmlXPathObjectType = 5;
pub const XPATH_STRING: xmlXPathObjectType = 4;
pub const XPATH_NUMBER: xmlXPathObjectType = 3;
pub const XPATH_BOOLEAN: xmlXPathObjectType = 2;
pub const XPATH_NODESET: xmlXPathObjectType = 1;
pub const XPATH_UNDEFINED: xmlXPathObjectType = 0;
pub type xmlXPathContextPtr = *mut xmlXPathContext;
pub type xmlXPathContext = _xmlXPathContext;
pub type xmlXPathVariableLookupFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlXPathObjectPtr,
>;
pub type xmlXPathAxisPtr = *mut xmlXPathAxis;
pub type xmlXPathAxis = _xmlXPathAxis;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathAxis {
    pub name: *const xmlChar,
    pub func: xmlXPathAxisFunc,
}
pub type xmlXPathAxisFunc = Option<
    unsafe extern "C" fn(
        xmlXPathParserContextPtr,
        xmlXPathObjectPtr,
    ) -> xmlXPathObjectPtr,
>;
pub type xmlXPathTypePtr = *mut xmlXPathType;
pub type xmlXPathType = _xmlXPathType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathType {
    pub name: *const xmlChar,
    pub func: xmlXPathConvertFunc,
}
pub type xmlXPathConvertFunc = Option<
    unsafe extern "C" fn(xmlXPathObjectPtr, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type xmlC14NIsVisibleCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        xmlNodePtr,
        xmlNodePtr,
    ) -> ::core::ffi::c_int,
>;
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
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_deref(
    mut ht: *const HashTable,
    mut str: *mut zend_string,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_find(ht, str);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
unsafe extern "C" fn zend_call_stack_overflowed(
    mut stack_limit: *mut ::core::ffi::c_void,
) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_node(mut node: *const xmlNode) -> bool {
    let mut _private: *mut php_libxml_node_ptr = (*node)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_present(_private.is_null()) {
        let mut object_private: *mut php_libxml_node_object = (*_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present((*object_private).document.is_null()) {
            return php_dom_follow_spec_doc_ref((*object_private).document);
        }
    }
    return false_0 != 0;
}
pub const XML_XML_NAMESPACE: *const xmlChar = b"http://www.w3.org/XML/1998/namespace\0"
    as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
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
unsafe extern "C" fn php_dom_get_private_data(
    mut intern: *mut dom_object,
) -> *mut php_dom_private_data {
    return (*(*intern).document).private_data as *mut php_dom_private_data;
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
#[no_mangle]
pub unsafe extern "C" fn dom_node_concatenated_name_helper(
    mut name_len: size_t,
    mut name: *const ::core::ffi::c_char,
    mut prefix_len: size_t,
    mut prefix: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut str: *mut zend_string = zend_string_safe_alloc(
        1 as size_t,
        name_len,
        prefix_len.wrapping_add(1 as size_t),
        false_0 != 0,
    ) as *mut zend_string;
    memcpy(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        prefix as *const ::core::ffi::c_void,
        prefix_len,
    );
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(prefix_len as isize) = ':'
        as i32 as ::core::ffi::c_char;
    memcpy(
        (&raw mut (*str).val as *mut ::core::ffi::c_char)
            .offset(prefix_len as isize)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        name as *const ::core::ffi::c_void,
        name_len.wrapping_add(1 as size_t),
    );
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_get_node_name_attribute_or_element(
    mut nodep: *const xmlNode,
    mut uppercase: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name_len: size_t = strlen((*nodep).name as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*nodep).ns.is_null()) && !(*(*nodep).ns).prefix.is_null() {
        ret = dom_node_concatenated_name_helper(
            name_len,
            (*nodep).name as *const ::core::ffi::c_char,
            strlen((*(*nodep).ns).prefix as *const ::core::ffi::c_char),
            (*(*nodep).ns).prefix as *const ::core::ffi::c_char,
        );
    } else {
        ret = zend_string_init(
            (*nodep).name as *const ::core::ffi::c_char,
            name_len,
            false_0 != 0,
        ) as *mut zend_string;
    }
    if uppercase {
        zend_str_toupper(&raw mut (*ret).val as *mut ::core::ffi::c_char, (*ret).len);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_is_node_connected(mut node: *const xmlNode) -> bool {
    loop {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).type_0 as ::core::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return true_0 != 0;
        }
        node = (*node).parent;
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            break;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_node_name_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut uppercase: bool = false_0 != 0;
    let mut current_block_92: u64;
    match (*nodep).type_0 as ::core::ffi::c_uint {
        1 => {
            uppercase = php_zend_type_core::value_is_nonzero(php_dom_follow_spec_intern(obj) as ::core::ffi::c_int)
                && php_dom_ns_is_html_and_document_is_html(nodep as *const xmlNode)
                    as ::core::ffi::c_int != 0;
            current_block_92 = 3585469336312763142;
        }
        2 => {
            current_block_92 = 3585469336312763142;
        }
        18 => {
            let mut ns: xmlNsPtr = (*nodep).ns as xmlNsPtr;
            if php_zend_type_core::ptr_is_present(ns.is_null()) && php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
                let mut str: *mut zend_string = dom_node_concatenated_name_helper(
                    strlen((*ns).prefix as *const ::core::ffi::c_char),
                    (*ns).prefix as *const ::core::ffi::c_char,
                    strlen(b"xmlns\0" as *const u8 as *const ::core::ffi::c_char),
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                );
                let mut __z_0: *mut zval = retval;
                let mut __s_0: *mut zend_string = str;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut _s: *const ::core::ffi::c_char = (*nodep).name
                    as *const ::core::ffi::c_char;
                let mut __z_1: *mut zval = retval;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
            current_block_92 = 2904036176499606090;
        }
        10 | 14 => {
            if php_zend_type_core::ptr_is_present((*nodep).name.is_null()) {
                let mut _s_0: *const ::core::ffi::c_char = (*nodep).name
                    as *const ::core::ffi::c_char;
                let mut __z_2: *mut zval = retval;
                let mut __s_2: *mut zend_string = zend_string_init(
                    _s_0,
                    strlen(_s_0),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut __z_3: *mut zval = retval;
                let mut __s_3: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            }
            current_block_92 = 2904036176499606090;
        }
        7 | 17 | 5 | 12 => {
            let mut _s_1: *const ::core::ffi::c_char = (*nodep).name
                as *const ::core::ffi::c_char;
            let mut __z_4: *mut zval = retval;
            let mut __s_4: *mut zend_string = zend_string_init(
                _s_1,
                strlen(_s_1),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_4).value.str_0 = __s_4 as *mut zend_string;
            (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        4 => {
            let mut _s_2: *const ::core::ffi::c_char = b"#cdata-section\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_5: *mut zval = retval;
            let mut __s_5: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_5).value.str_0 = __s_5 as *mut zend_string;
            (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        8 => {
            let mut _s_3: *const ::core::ffi::c_char = b"#comment\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_6: *mut zval = retval;
            let mut __s_6: *mut zend_string = zend_string_init(
                _s_3,
                strlen(_s_3),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_6).value.str_0 = __s_6 as *mut zend_string;
            (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        13 | 9 => {
            let mut _s_4: *const ::core::ffi::c_char = b"#document\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_7: *mut zval = retval;
            let mut __s_7: *mut zend_string = zend_string_init(
                _s_4,
                strlen(_s_4),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_7).value.str_0 = __s_7 as *mut zend_string;
            (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        11 => {
            let mut _s_5: *const ::core::ffi::c_char = b"#document-fragment\0"
                as *const u8 as *const ::core::ffi::c_char;
            let mut __z_8: *mut zval = retval;
            let mut __s_8: *mut zend_string = zend_string_init(
                _s_5,
                strlen(_s_5),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_8).value.str_0 = __s_8 as *mut zend_string;
            (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        3 => {
            let mut _s_6: *const ::core::ffi::c_char = b"#text\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_9: *mut zval = retval;
            let mut __s_9: *mut zend_string = zend_string_init(
                _s_6,
                strlen(_s_6),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_9).value.str_0 = __s_9 as *mut zend_string;
            (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
            current_block_92 = 2904036176499606090;
        }
        _ => {
            unreachable!();
        }
    }
    match current_block_92 {
        3585469336312763142 => {
            let mut __z: *mut zval = retval;
            let mut __s: *mut zend_string = dom_node_get_node_name_attribute_or_element(
                nodep as *const xmlNode,
                uppercase,
            );
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_node_value_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut current_block_27: u64;
    match (*nodep).type_0 as ::core::ffi::c_uint {
        1 => {
            if php_dom_follow_spec_intern(obj) {
                (*retval).u1.type_info = IS_NULL as uint32_t;
                current_block_27 = 2891135413264362348;
            } else {
                current_block_27 = 10625389567734979864;
            }
        }
        2 | 3 | 8 | 4 | 7 => {
            current_block_27 = 10625389567734979864;
        }
        18 => {
            let mut str: *mut ::core::ffi::c_char = xmlNodeGetContent((*nodep).children)
                as *mut ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(str.is_null()) {
                let mut _s: *const ::core::ffi::c_char = str;
                let mut __z: *mut zval = retval;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(str as *mut ::core::ffi::c_void);
            } else {
                (*retval).u1.type_info = IS_NULL as uint32_t;
            }
            current_block_27 = 2891135413264362348;
        }
        _ => {
            (*retval).u1.type_info = IS_NULL as uint32_t;
            current_block_27 = 2891135413264362348;
        }
    }
    match current_block_27 {
        10625389567734979864 => {
            php_dom_get_content_into_zval(nodep as *const xmlNode, retval, true_0 != 0);
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_node_value_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut str: *mut zend_string = if zval_get_type(newval) as ::core::ffi::c_int
        == IS_NULL
    {
        zend_empty_string as *mut zend_string
    } else {
        (*newval).value.str_0 as *mut zend_string
    };
    let mut current_block_11: u64;
    match (*nodep).type_0 as ::core::ffi::c_uint {
        2 => {
            dom_attr_value_will_change(obj, nodep as xmlAttrPtr);
            if php_dom_follow_spec_intern(obj) {
                dom_remove_all_children(nodep as xmlNodePtr);
                xmlAddChild(
                    nodep as xmlNodePtr,
                    xmlNewTextLen(
                        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut xmlChar,
                        (*str).len as ::core::ffi::c_int,
                    ),
                );
                current_block_11 = 10599921512955367680;
            } else {
                current_block_11 = 6932035006424397317;
            }
        }
        1 => {
            current_block_11 = 6932035006424397317;
        }
        3 | 8 | 4 | 7 => {
            current_block_11 = 17305771389239681861;
        }
        _ => {
            current_block_11 = 10599921512955367680;
        }
    }
    match current_block_11 {
        6932035006424397317 => {
            dom_remove_all_children(nodep as xmlNodePtr);
            current_block_11 = 17305771389239681861;
        }
        _ => {}
    }
    match current_block_11 {
        17305771389239681861 => {
            xmlNodeSetContentLen(
                nodep as xmlNodePtr,
                &raw mut (*str).val as *mut ::core::ffi::c_char as *mut xmlChar,
                (*str).len as ::core::ffi::c_int,
            );
        }
        _ => {}
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_node_type_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = retval;
        (*__z).value.lval = XML_DOCUMENT_TYPE_NODE as ::core::ffi::c_int as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        let mut __z_0: *mut zval = retval;
        (*__z_0).value.lval = (*nodep).type_0 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_node_parent_get(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
    mut only_element: bool,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut nodeparent: xmlNodePtr = (*nodep).parent as xmlNodePtr;
    if php_zend_type_core::ptr_is_absent(nodeparent.is_null())
        || php_zend_type_core::value_is_nonzero(only_element as ::core::ffi::c_int)
            && (*nodeparent).type_0 as ::core::ffi::c_uint
                != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*retval).u1.type_info = IS_NULL as uint32_t;
        return SUCCESS;
    }
    php_dom_create_object(nodeparent, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_parent_node_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_node_parent_get(obj, retval, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_parent_element_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    return dom_node_parent_get(obj, retval, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_child_nodes_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    object_init_ex(retval, dom_get_nodelist_ce(false_0 != 0));
    let mut intern: *mut dom_object = php_dom_obj_from_obj(
        (*retval).value.obj as *mut zend_object,
    );
    php_dom_create_obj_map(
        obj,
        intern,
        ::core::ptr::null_mut::<xmlHashTable>(),
        ::core::ptr::null_mut::<zend_string>(),
        ::core::ptr::null_mut::<zend_string>(),
        &raw const php_dom_obj_map_child_nodes,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_node_child_nodes_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    object_init_ex(retval, dom_get_nodelist_ce(true_0 != 0));
    let mut intern: *mut dom_object = php_dom_obj_from_obj(
        (*retval).value.obj as *mut zend_object,
    );
    php_dom_create_obj_map(
        obj,
        intern,
        ::core::ptr::null_mut::<xmlHashTable>(),
        ::core::ptr::null_mut::<zend_string>(),
        ::core::ptr::null_mut::<zend_string>(),
        &raw const php_dom_obj_map_child_nodes,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_first_child_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut first: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if dom_node_children_valid(nodep as *const xmlNode) {
        first = (*nodep).children as xmlNodePtr;
    }
    php_dom_create_nullable_object(first, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_last_child_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut last: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if dom_node_children_valid(nodep as *const xmlNode) {
        last = (*nodep).last as xmlNodePtr;
    }
    php_dom_create_nullable_object(last, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_previous_sibling_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut prevsib: xmlNodePtr = (*nodep).prev as xmlNodePtr;
    php_dom_create_nullable_object(prevsib, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_next_sibling_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut nextsib: xmlNodePtr = (*nodep).next as xmlNodePtr;
    php_dom_create_nullable_object(nextsib, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_previous_element_sibling_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut prevsib: xmlNodePtr = (*nodep).prev as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(prevsib.is_null())
        && (*prevsib).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        prevsib = (*prevsib).prev as xmlNodePtr;
    }
    php_dom_create_nullable_object(prevsib, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_next_element_sibling_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut nextsib: xmlNodePtr = (*nodep).next as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(nextsib.is_null())
        && (*nextsib).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        nextsib = (*nextsib).next as xmlNodePtr;
    }
    php_dom_create_nullable_object(nextsib, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_attributes_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        object_init_ex(retval, dom_get_namednodemap_ce(php_dom_follow_spec_intern(obj)));
        let mut intern: *mut dom_object = php_dom_obj_from_obj(
            (*retval).value.obj as *mut zend_object,
        );
        php_dom_create_obj_map(
            obj,
            intern,
            ::core::ptr::null_mut::<xmlHashTable>(),
            ::core::ptr::null_mut::<zend_string>(),
            ::core::ptr::null_mut::<zend_string>(),
            &raw const php_dom_obj_map_attributes,
        );
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_is_connected_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    (*retval).u1.type_info = (if php_dom_is_node_connected(nodep as *const xmlNode)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_owner_document_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*retval).u1.type_info = IS_NULL as uint32_t;
        return SUCCESS;
    }
    let mut docp: xmlDocPtr = (*nodep).doc as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        return FAILURE;
    }
    php_dom_create_object(docp as xmlNodePtr, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_namespace_uri_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    match (*nodep).type_0 as ::core::ffi::c_uint {
        1 | 2 | 18 => {
            if php_zend_type_core::ptr_is_present((*nodep).ns.is_null()) {
                str = (*(*nodep).ns).href as *const ::core::ffi::c_char;
            }
        }
        _ => {
            str = ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut _s: *const ::core::ffi::c_char = str;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_prefix_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    match (*nodep).type_0 as ::core::ffi::c_uint {
        1 | 2 | 18 => {
            let mut ns: xmlNsPtr = (*nodep).ns as xmlNsPtr;
            if php_zend_type_core::ptr_is_present(ns.is_null()) && php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
                str = (*ns).prefix as *mut ::core::ffi::c_char;
            }
        }
        _ => {
            str = ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        let mut _s: *const ::core::ffi::c_char = str;
        let mut __z_0: *mut zval = retval;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_node_prefix_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut ns: xmlNsPtr = (*nodep).ns as xmlNsPtr;
    if php_zend_type_core::ptr_is_present(ns.is_null()) && php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
        let mut _s: *const ::core::ffi::c_char = (*ns).prefix
            as *const ::core::ffi::c_char;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_prefix_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut prefix_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut nsnode: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut curns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut strURI: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut current_block_38: u64;
    match (*nodep).type_0 as ::core::ffi::c_uint {
        1 => {
            nsnode = nodep as *mut xmlNode;
            current_block_38 = 2125148929761870112;
        }
        2 => {
            current_block_38 = 2125148929761870112;
        }
        _ => {
            current_block_38 = 9520865839495247062;
        }
    }
    match current_block_38 {
        2125148929761870112 => {
            if php_zend_type_core::ptr_is_absent(nsnode.is_null()) {
                nsnode = (*nodep).parent as *mut xmlNode;
                if php_zend_type_core::ptr_is_absent(nsnode.is_null()) {
                    nsnode = xmlDocGetRootElement((*nodep).doc) as *mut xmlNode;
                }
            }
            prefix_str = (*newval).value.str_0 as *mut zend_string;
            prefix = &raw mut (*prefix_str).val as *mut ::core::ffi::c_char;
            if *prefix as ::core::ffi::c_int == '\0' as i32 {
                prefix = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            if php_zend_type_core::ptr_is_present(nsnode.is_null()) && php_zend_type_core::ptr_is_present((*nodep).ns.is_null())
                && xmlStrEqual((*(*nodep).ns).prefix, prefix as *mut xmlChar) == 0
            {
                strURI = (*(*nodep).ns).href as *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(strURI.is_null())
                    || zend_string_equals_cstr(
                        prefix_str,
                        b"xml\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int != 0
                        && strcmp(strURI, XML_XML_NAMESPACE as *mut ::core::ffi::c_char)
                            != 0
                    || (*nodep).type_0 as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                        && zend_string_equals_cstr(
                            prefix_str,
                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as ::core::ffi::c_int != 0
                        && strcmp(strURI, DOM_XMLNS_NS_URI.as_ptr()) != 0
                    || (*nodep).type_0 as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                        && strcmp(
                            (*nodep).name as *mut ::core::ffi::c_char,
                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                {
                    php_dom_throw_error(
                        NAMESPACE_ERR,
                        dom_get_strict_error((*obj).document),
                    );
                    return FAILURE;
                } else {
                    curns = (*nsnode).nsDef as xmlNsPtr;
                    while php_zend_type_core::ptr_is_present(curns.is_null()) {
                        if xmlStrEqual(prefix as *mut xmlChar, (*curns).prefix) != 0
                            && xmlStrEqual((*(*nodep).ns).href, (*curns).href) != 0
                        {
                            ns = curns;
                            break;
                        } else {
                            curns = (*curns).next as xmlNsPtr;
                        }
                    }
                    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                        ns = xmlNewNs(
                            nsnode as xmlNodePtr,
                            (*(*nodep).ns).href,
                            prefix as *mut xmlChar,
                        );
                        if php_zend_type_core::ptr_is_absent(ns.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            php_dom_throw_error(NAMESPACE_ERR, true_0 != 0);
                            return FAILURE;
                        }
                    }
                }
                xmlSetNs(nodep as xmlNodePtr, ns);
            }
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_local_name_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_NAMESPACE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut _s: *const ::core::ffi::c_char = (*nodep).name
            as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_base_uri_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut baseuri: *mut xmlChar = xmlNodeGetBase(
        (*nodep).doc,
        nodep as *const xmlNode,
    );
    if php_zend_type_core::ptr_is_present(baseuri.is_null()) {
        let mut _s: *const ::core::ffi::c_char = baseuri as *const ::core::ffi::c_char;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        xmlFree.expect("non-null function pointer")(baseuri as *mut ::core::ffi::c_void);
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_modern_node_base_uri_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut baseuri: *mut xmlChar = xmlNodeGetBase(
        (*nodep).doc,
        nodep as *const xmlNode,
    );
    if php_zend_type_core::ptr_is_present(baseuri.is_null()) {
        let mut _s: *const ::core::ffi::c_char = baseuri as *const ::core::ffi::c_char;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        xmlFree.expect("non-null function pointer")(baseuri as *mut ::core::ffi::c_void);
    } else if php_zend_type_core::ptr_is_present((*nodep).doc.is_null()) && !(*(*nodep).doc).URL.is_null() {
        let mut _s_0: *const ::core::ffi::c_char = (*(*nodep).doc).URL
            as *const ::core::ffi::c_char;
        let mut __z_0: *mut zval = retval;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut _s_1: *const ::core::ffi::c_char = b"about:blank\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z_1: *mut zval = retval;
        let mut __s_1: *mut zend_string = zend_string_init(
            _s_1,
            strlen(_s_1),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_skip_text_content(
    mut obj: *mut dom_object,
    mut nodep: xmlNodePtr,
) -> bool {
    if php_dom_follow_spec_intern(obj) {
        let mut type_0: ::core::ffi::c_int = (*nodep).type_0 as ::core::ffi::c_int;
        if type_0 != XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int
            && type_0 != XML_ELEMENT_NODE as ::core::ffi::c_int
            && type_0 != XML_ATTRIBUTE_NODE as ::core::ffi::c_int
            && type_0 != XML_TEXT_NODE as ::core::ffi::c_int
            && type_0 != XML_CDATA_SECTION_NODE as ::core::ffi::c_int
            && type_0 != XML_COMMENT_NODE as ::core::ffi::c_int
            && type_0 != XML_PI_NODE as ::core::ffi::c_int
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_text_content_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if dom_skip_text_content(obj, nodep as xmlNodePtr) {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    } else {
        php_dom_get_content_into_zval(nodep as *const xmlNode, retval, false_0 != 0);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_node_text_content_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut nodep: xmlNodePtr = dom_object_get_node(obj);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    php_libxml_invalidate_node_list_cache((*obj).document);
    let mut xmlChars: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut len: size_t = 0;
    if zval_get_type(newval) as ::core::ffi::c_int == IS_NULL {
        xmlChars = b"\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
        len = 0 as size_t;
    } else {
        xmlChars = &raw mut (*(*newval).value.str_0).val as *mut ::core::ffi::c_char
            as *const xmlChar;
        len = (*(*newval).value.str_0).len;
    }
    let mut type_0: ::core::ffi::c_int = (*nodep).type_0 as ::core::ffi::c_int;
    if type_0 == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int
        || type_0 == XML_ELEMENT_NODE as ::core::ffi::c_int
        || type_0 == XML_ATTRIBUTE_NODE as ::core::ffi::c_int
    {
        dom_remove_all_children(nodep as xmlNodePtr);
        let mut textNode: *mut xmlNode = xmlNewDocTextLen(
            (*nodep).doc as xmlDocPtr,
            xmlChars,
            len as ::core::ffi::c_int,
        ) as *mut xmlNode;
        xmlAddChild(nodep as xmlNodePtr, textNode as xmlNodePtr);
    } else {
        xmlNodeSetContent(nodep as xmlNodePtr, xmlChars);
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_set_document_ref_obj_single(
    mut node: xmlNodePtr,
    mut document: *mut php_libxml_ref_obj,
) -> bool {
    let mut childobj: *mut dom_object = php_dom_object_get_data(node);
    if php_zend_type_core::ptr_is_absent(childobj.is_null()) {
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent((*childobj).document.is_null()) {
        (*childobj).document = document;
        (*document).refcount = (*document).refcount.wrapping_add(1);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn dom_set_document_ref_pointers_attr(
    mut attr: xmlAttrPtr,
    mut document: *mut php_libxml_ref_obj,
) {
    dom_set_document_ref_obj_single(attr as xmlNodePtr, document);
    let mut attr_child: xmlNodePtr = (*attr).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(attr_child.is_null()) {
        dom_set_document_ref_obj_single(attr_child, document);
        attr_child = (*attr_child).next as xmlNodePtr;
    }
}
unsafe extern "C" fn dom_set_document_ref_pointers_node(
    mut node: xmlNodePtr,
    mut document: *mut php_libxml_ref_obj,
) -> bool {
    if !dom_set_document_ref_obj_single(node, document) {
        return false_0 != 0;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            dom_set_document_ref_pointers_attr(attr, document);
            attr = (*attr).next as xmlAttrPtr;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn dom_set_document_ref_pointers(
    mut node: xmlNodePtr,
    mut document: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_absent(document.is_null()) {
        return;
    }
    if !dom_set_document_ref_pointers_node(node, document) {
        return;
    }
    let mut base: xmlNodePtr = node;
    node = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null())
        && php_zend_type_core::value_is_nonzero(dom_set_document_ref_pointers_node(node, document) as ::core::ffi::c_int)
    {
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
}
unsafe extern "C" fn dom_insert_fragment(
    mut nodep: xmlNodePtr,
    mut prevsib: xmlNodePtr,
    mut nextsib: xmlNodePtr,
    mut fragment: xmlNodePtr,
    mut intern: *mut dom_object,
) -> xmlNodePtr {
    let mut newchild: xmlNodePtr = (*fragment).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(newchild.is_null()) {
        if php_zend_type_core::ptr_is_absent(prevsib.is_null()) {
            (*nodep).children = newchild as *mut _xmlNode;
        } else {
            (*prevsib).next = newchild as *mut _xmlNode;
        }
        (*newchild).prev = prevsib as *mut _xmlNode;
        if php_zend_type_core::ptr_is_absent(nextsib.is_null()) {
            (*nodep).last = (*fragment).last;
        } else {
            (*(*fragment).last).next = nextsib as *mut _xmlNode;
            (*nextsib).prev = (*fragment).last;
        }
        let mut node: xmlNodePtr = newchild;
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            (*node).parent = nodep as *mut _xmlNode;
            if node == (*fragment).last {
                break;
            }
            node = (*node).next as xmlNodePtr;
        }
        (*fragment).children = ::core::ptr::null_mut::<_xmlNode>();
        (*fragment).last = ::core::ptr::null_mut::<_xmlNode>();
    }
    return newchild;
}
unsafe extern "C" fn dom_node_check_legacy_insertion_validity(
    mut parentp: xmlNodePtr,
    mut child: xmlNodePtr,
    mut stricterror: bool,
    mut warn_empty_fragment: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(dom_node_is_read_only(parentp as *const xmlNode) as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_present((*child).parent.is_null())
            && php_zend_type_core::value_is_nonzero(dom_node_is_read_only((*child).parent) as ::core::ffi::c_int)
    {
        php_dom_throw_error(NO_MODIFICATION_ALLOWED_ERR, stricterror);
        return false_0 != 0;
    }
    if dom_hierarchy(parentp, child) == FAILURE as ::core::ffi::c_int {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, stricterror);
        return false_0 != 0;
    }
    if (*child).doc != (*parentp).doc && php_zend_type_core::ptr_is_present((*child).doc.is_null()) {
        php_dom_throw_error(WRONG_DOCUMENT_ERR, stricterror);
        return false_0 != 0;
    }
    if php_zend_type_core::value_is_nonzero(warn_empty_fragment as ::core::ffi::c_int)
        && (*child).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_absent((*child).children.is_null())
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Document Fragment is empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if (*parentp).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*child).type_0 as ::core::ffi::c_uint
            != XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*child).type_0 as ::core::ffi::c_uint
            != XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, stricterror);
        return false_0 != 0;
    }
    if (*child).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*parentp).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, stricterror);
        return false_0 != 0;
    }
    if (*child).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*child).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, stricterror);
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn dom_node_insert_before_legacy(
    mut return_value: *mut zval,
    mut ref_0: *mut zval,
    mut intern: *mut dom_object,
    mut childobj: *mut dom_object,
    mut parentp: xmlNodePtr,
    mut child: xmlNodePtr,
) {
    let mut current_block: u64;
    if !dom_node_children_valid(parentp as *const xmlNode) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut new_child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut stricterror: bool = dom_get_strict_error((*intern).document);
    if !dom_node_check_legacy_insertion_validity(
        parentp,
        child,
        stricterror,
        true_0 != 0,
    ) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut refp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
        let mut refpobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
        refpobj = php_dom_obj_from_obj((*ref_0).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*refpobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*refpobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        refp = (*((*refpobj).ptr as *mut php_libxml_node_ptr)).node;
        if (*refp).parent != parentp {
            php_dom_throw_error(NOT_FOUND_ERR, stricterror);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if refp == child {
            refp = (*child).next as xmlNodePtr;
        }
    }
    if php_zend_type_core::ptr_is_absent((*child).doc.is_null()) && php_zend_type_core::ptr_is_present((*parentp).doc.is_null()) {
        xmlSetTreeDoc(child, (*parentp).doc as xmlDocPtr);
        dom_set_document_ref_pointers(child, (*intern).document);
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    if php_zend_type_core::ptr_is_present(refp.is_null()) {
        if php_zend_type_core::ptr_is_present((*child).parent.is_null()) {
            xmlUnlinkNode(child);
        }
        if (*child).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && ((*refp).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || php_zend_type_core::ptr_is_present((*refp).prev.is_null())
                    && (*(*refp).prev).type_0 as ::core::ffi::c_uint
                        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            new_child = child;
            (*new_child).parent = (*refp).parent;
            (*new_child).next = refp as *mut _xmlNode;
            (*new_child).prev = (*refp).prev;
            (*refp).prev = new_child as *mut _xmlNode;
            if php_zend_type_core::ptr_is_present((*new_child).prev.is_null()) {
                (*(*new_child).prev).next = new_child as *mut _xmlNode;
            }
            if php_zend_type_core::ptr_is_present((*new_child).parent.is_null()) {
                if (*(*new_child).parent).children == refp {
                    (*(*new_child).parent).children = new_child as *mut _xmlNode;
                }
            }
            current_block = 5265702136860997526;
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut lastattr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            if php_zend_type_core::ptr_is_absent((*child).ns.is_null()) {
                lastattr = xmlHasNsProp(
                    (*refp).parent,
                    (*child).name,
                    ::core::ptr::null::<xmlChar>(),
                );
            } else {
                lastattr = xmlHasNsProp(
                    (*refp).parent,
                    (*child).name,
                    (*(*child).ns).href,
                );
            }
            if php_zend_type_core::ptr_is_present(lastattr.is_null())
                && (*lastattr).type_0 as ::core::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if lastattr != child as xmlAttrPtr {
                    xmlUnlinkNode(lastattr as xmlNodePtr);
                    php_libxml_node_free_resource(lastattr as xmlNodePtr);
                } else {
                    php_dom_create_object(child, return_value, intern);
                    return;
                }
            }
            new_child = xmlAddPrevSibling(refp, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 5369820724401935856;
            } else {
                current_block = 5265702136860997526;
            }
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut last: xmlNodePtr = (*child).last as xmlNodePtr;
            new_child = dom_insert_fragment(
                parentp,
                (*refp).prev as xmlNodePtr,
                refp,
                child,
                intern,
            );
            dom_reconcile_ns_list((*parentp).doc as xmlDocPtr, new_child, last);
            current_block = 5265702136860997526;
        } else {
            new_child = xmlAddPrevSibling(refp, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 5369820724401935856;
            } else {
                dom_reconcile_ns((*parentp).doc as xmlDocPtr, new_child);
                current_block = 5265702136860997526;
            }
        }
    } else {
        if php_zend_type_core::ptr_is_present((*child).parent.is_null()) {
            xmlUnlinkNode(child);
        }
        if (*child).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*parentp).last.is_null())
            && (*(*parentp).last).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*child).parent = parentp as *mut _xmlNode;
            new_child = child;
            if php_zend_type_core::ptr_is_absent((*parentp).children.is_null()) {
                (*parentp).children = child as *mut _xmlNode;
                (*parentp).last = child as *mut _xmlNode;
            } else {
                child = (*parentp).last as xmlNodePtr;
                (*child).next = new_child as *mut _xmlNode;
                (*new_child).prev = child as *mut _xmlNode;
                (*parentp).last = new_child as *mut _xmlNode;
            }
            current_block = 5265702136860997526;
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut lastattr_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            if php_zend_type_core::ptr_is_absent((*child).ns.is_null()) {
                lastattr_0 = xmlHasNsProp(
                    parentp as *const xmlNode,
                    (*child).name,
                    ::core::ptr::null::<xmlChar>(),
                );
            } else {
                lastattr_0 = xmlHasNsProp(
                    parentp as *const xmlNode,
                    (*child).name,
                    (*(*child).ns).href,
                );
            }
            if php_zend_type_core::ptr_is_present(lastattr_0.is_null())
                && (*lastattr_0).type_0 as ::core::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if lastattr_0 != child as xmlAttrPtr {
                    xmlUnlinkNode(lastattr_0 as xmlNodePtr);
                    php_libxml_node_free_resource(lastattr_0 as xmlNodePtr);
                } else {
                    php_dom_create_object(child, return_value, intern);
                    return;
                }
            }
            new_child = xmlAddChild(parentp, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 5369820724401935856;
            } else {
                current_block = 5265702136860997526;
            }
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut last_0: xmlNodePtr = (*child).last as xmlNodePtr;
            new_child = dom_insert_fragment(
                parentp,
                (*parentp).last as xmlNodePtr,
                ::core::ptr::null_mut::<xmlNode>(),
                child,
                intern,
            );
            dom_reconcile_ns_list((*parentp).doc as xmlDocPtr, new_child, last_0);
            current_block = 5265702136860997526;
        } else {
            new_child = xmlAddChild(parentp, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 5369820724401935856;
            } else {
                dom_reconcile_ns((*parentp).doc as xmlDocPtr, new_child);
                current_block = 5265702136860997526;
            }
        }
    }
    match current_block {
        5369820724401935856 => {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot add newnode as the previous sibling of refnode\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        _ => {
            php_dom_create_object(new_child, return_value, intern);
            return;
        }
    };
}
unsafe extern "C" fn dom_node_insert_before_modern(
    mut return_value: *mut zval,
    mut ref_0: *mut zval,
    mut intern: *mut dom_object,
    mut parentp: xmlNodePtr,
    mut child: xmlNodePtr,
) {
    let mut refp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut refobjp: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if php_dom_pre_insert_is_parent_invalid(parentp) {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, true_0 != 0);
        return;
    }
    if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
        refobjp = php_dom_obj_from_obj((*ref_0).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*refobjp).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*refobjp).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        refp = (*((*refobjp).ptr as *mut php_libxml_node_ptr)).node;
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    php_dom_pre_insert((*intern).document, child, parentp, refp);
    php_dom_create_object(child, return_value, intern);
}
unsafe extern "C" fn dom_node_insert_before(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ref_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut parentp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut childobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        dom_get_node_ce(modern),
        &raw mut ref_0,
        dom_get_node_ce(modern),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    parentp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    childobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*childobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*childobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    child = (*((*childobj).ptr as *mut php_libxml_node_ptr)).node;
    if modern {
        dom_node_insert_before_modern(return_value, ref_0, intern, parentp, child);
    } else {
        dom_node_insert_before_legacy(
            return_value,
            ref_0,
            intern,
            childobj,
            parentp,
            child,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_insertBefore(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_insert_before(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_insertBefore(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_insert_before(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn dom_replace_node_validity_checks(
    mut parent: xmlNodePtr,
    mut node: xmlNodePtr,
    mut child: xmlNodePtr,
) -> zend_result {
    if php_dom_pre_insert_is_parent_invalid(parent) {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, true_0 != 0);
        return FAILURE;
    }
    if dom_hierarchy(parent, node) != SUCCESS as ::core::ffi::c_int {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*child).parent != parent {
        php_dom_throw_error(NOT_FOUND_ERR, true_0 != 0);
        return FAILURE;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        != XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_COMMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_PI_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut parent_is_document: bool = (*parent).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*parent).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint;
    if php_zend_type_core::value_is_nonzero(parent_is_document as ::core::ffi::c_int)
        && ((*node).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).type_0 as ::core::ffi::c_uint
                == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        php_dom_throw_error_with_message(
            HIERARCHY_REQUEST_ERR,
            b"Cannot insert text as a child of a document\0" as *const u8
                as *const ::core::ffi::c_char,
            true_0 != 0,
        );
        return FAILURE;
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
        return FAILURE;
    }
    if parent_is_document {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !php_dom_fragment_insertion_hierarchy_check_replace(parent, node, child) {
                return FAILURE;
            }
        } else if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if xmlDocGetRootElement(parent as xmlDocPtr as *const xmlDoc) != child {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"Cannot have more than one element child in a document\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                return FAILURE;
            }
            if php_dom_has_sibling_following_node(child, XML_DTD_NODE) {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"Document types must be the first child in a document\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                return FAILURE;
            }
        } else if (*node).type_0 as ::core::ffi::c_uint
            == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut doc: xmlDocPtr = parent as xmlDocPtr;
            if (*doc).intSubset != child as xmlDtdPtr
                || php_dom_has_sibling_preceding_node(child, XML_ELEMENT_NODE)
                    as ::core::ffi::c_int != 0
            {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"Document types must be the first child in a document\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    true_0 != 0,
                );
                return FAILURE;
            }
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_node_replace_child(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newnode: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut oldnode: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newchild: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut oldchild: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut newchildobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut oldchildobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut newnode,
        dom_get_node_ce(modern),
        &raw mut oldnode,
        dom_get_node_ce(modern),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    newchildobj = php_dom_obj_from_obj((*newnode).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*newchildobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*newchildobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    newchild = (*((*newchildobj).ptr as *mut php_libxml_node_ptr)).node;
    oldchildobj = php_dom_obj_from_obj((*oldnode).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*oldchildobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*oldchildobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    oldchild = (*((*oldchildobj).ptr as *mut php_libxml_node_ptr)).node;
    let mut stricterror: bool = dom_get_strict_error((*intern).document);
    if (*newchild).doc != (*nodep).doc && php_zend_type_core::ptr_is_present((*newchild).doc.is_null()) {
        php_dom_throw_error(WRONG_DOCUMENT_ERR, stricterror);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if modern {
        if dom_replace_node_validity_checks(nodep, newchild, oldchild)
            as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
        {
            return;
        }
    } else {
        if !dom_node_children_valid(nodep as *const xmlNode) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if php_zend_type_core::ptr_is_absent((*nodep).children.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if !dom_node_check_legacy_insertion_validity(
            nodep,
            newchild,
            stricterror,
            false_0 != 0,
        ) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if ((*oldchild).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int
            != ((*newchild).type_0 as ::core::ffi::c_uint
                == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int
        {
            php_dom_throw_error(HIERARCHY_REQUEST_ERR, stricterror);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if (*oldchild).parent != nodep {
            php_dom_throw_error(NOT_FOUND_ERR, stricterror);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if php_zend_type_core::ptr_is_absent((*newchild).doc.is_null()) && php_zend_type_core::ptr_is_present((*nodep).doc.is_null()) {
        xmlSetTreeDoc(newchild, (*nodep).doc as xmlDocPtr);
        dom_set_document_ref_pointers(newchild, (*intern).document);
    }
    if (*newchild).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut prevsib: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        let mut nextsib: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        prevsib = (*oldchild).prev as xmlNodePtr;
        nextsib = (*oldchild).next as xmlNodePtr;
        xmlUnlinkNode(oldchild);
        let mut last: xmlNodePtr = (*newchild).last as xmlNodePtr;
        newchild = dom_insert_fragment(nodep, prevsib, nextsib, newchild, intern);
        if php_zend_type_core::ptr_is_present(newchild.is_null()) && !modern {
            dom_reconcile_ns_list((*nodep).doc as xmlDocPtr, newchild, last);
        }
    } else if oldchild != newchild {
        let mut intSubset: xmlDtdPtr = xmlGetIntSubset((*nodep).doc);
        let mut replacedoctype: bool = intSubset == oldchild as *mut xmlDtd;
        xmlReplaceNode(oldchild, newchild);
        if !modern {
            dom_reconcile_ns((*nodep).doc as xmlDocPtr, newchild);
        }
        if (*newchild).type_0 as ::core::ffi::c_uint
            == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::value_is_nonzero(replacedoctype as ::core::ffi::c_int)
                || nodep == (*nodep).doc as xmlNodePtr
                    && (*(*nodep).doc).intSubset.is_null()
            {
                (*(*nodep).doc).intSubset = newchild as *mut xmlDtd as *mut _xmlDtd;
            }
        } else if replacedoctype {
            (*(*nodep).doc).intSubset = ::core::ptr::null_mut::<_xmlDtd>();
        }
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    php_dom_create_object(oldchild, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_replaceChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_replace_child(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_replaceChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_replace_child(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn dom_node_remove_child(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node_ce: *mut zend_class_entry,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut childobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    node_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(node_ce.is_null()) {
                        _error = &raw mut (*(*node_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    childobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*childobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*childobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    child = (*((*childobj).ptr as *mut php_libxml_node_ptr)).node;
    let mut stricterror: bool = dom_get_strict_error((*intern).document);
    if php_zend_type_core::ptr_is_absent((*nodep).children.is_null()) || (*child).parent != nodep {
        php_dom_throw_error(NOT_FOUND_ERR, stricterror);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(dom_node_is_read_only(nodep as *const xmlNode) as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_present((*child).parent.is_null())
            && php_zend_type_core::value_is_nonzero(dom_node_is_read_only((*child).parent) as ::core::ffi::c_int)
    {
        php_dom_throw_error(NO_MODIFICATION_ALLOWED_ERR, stricterror);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    xmlUnlinkNode(child);
    php_libxml_invalidate_node_list_cache((*intern).document);
    php_dom_create_object(child, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_removeChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_remove_child(execute_data, return_value, dom_node_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_removeChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_remove_child(execute_data, return_value, dom_modern_node_class_entry);
}
unsafe extern "C" fn dom_node_append_child_legacy(
    mut return_value: *mut zval,
    mut intern: *mut dom_object,
    mut childobj: *mut dom_object,
    mut nodep: xmlNodePtr,
    mut child: xmlNodePtr,
) {
    let mut current_block: u64;
    let mut new_child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if !dom_node_children_valid(nodep as *const xmlNode) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut stricterror: bool = dom_get_strict_error((*intern).document);
    if !dom_node_check_legacy_insertion_validity(
        nodep,
        child,
        stricterror,
        true_0 != 0,
    ) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent((*child).doc.is_null()) && php_zend_type_core::ptr_is_present((*nodep).doc.is_null()) {
        xmlSetTreeDoc(child, (*nodep).doc as xmlDocPtr);
        dom_set_document_ref_pointers(child, (*intern).document);
    }
    if php_zend_type_core::ptr_is_present((*child).parent.is_null()) {
        xmlUnlinkNode(child);
    }
    if (*child).type_0 as ::core::ffi::c_uint
        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).last.is_null())
        && (*(*nodep).last).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*child).parent = nodep as *mut _xmlNode;
        new_child = child;
        if php_zend_type_core::ptr_is_absent((*nodep).children.is_null()) {
            (*nodep).children = child as *mut _xmlNode;
            (*nodep).last = child as *mut _xmlNode;
        } else {
            child = (*nodep).last as xmlNodePtr;
            (*child).next = new_child as *mut _xmlNode;
            (*new_child).prev = child as *mut _xmlNode;
            (*nodep).last = new_child as *mut _xmlNode;
        }
    } else {
        if (*child).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut lastattr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            if php_zend_type_core::ptr_is_absent((*child).ns.is_null()) {
                lastattr = xmlHasNsProp(
                    nodep as *const xmlNode,
                    (*child).name,
                    ::core::ptr::null::<xmlChar>(),
                );
            } else {
                lastattr = xmlHasNsProp(
                    nodep as *const xmlNode,
                    (*child).name,
                    (*(*child).ns).href,
                );
            }
            if php_zend_type_core::ptr_is_present(lastattr.is_null())
                && (*lastattr).type_0 as ::core::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if lastattr != child as xmlAttrPtr {
                    xmlUnlinkNode(lastattr as xmlNodePtr);
                    php_libxml_node_free_resource(lastattr as xmlNodePtr);
                }
            }
            new_child = xmlAddChild(nodep, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 1940287908633038921;
            } else {
                php_dom_reconcile_attribute_namespace_after_insertion(
                    new_child as xmlAttrPtr,
                );
                current_block = 6072622540298447352;
            }
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut last: xmlNodePtr = (*child).last as xmlNodePtr;
            new_child = dom_insert_fragment(
                nodep,
                (*nodep).last as xmlNodePtr,
                ::core::ptr::null_mut::<xmlNode>(),
                child,
                intern,
            );
            dom_reconcile_ns_list((*nodep).doc as xmlDocPtr, new_child, last);
            current_block = 6072622540298447352;
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !(*(*nodep).doc).intSubset.is_null() {
                php_dom_throw_error_with_message(
                    HIERARCHY_REQUEST_ERR,
                    b"A document may only contain one document type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    stricterror,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            new_child = xmlAddChild(nodep, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 1940287908633038921;
            } else {
                (*(*nodep).doc).intSubset = new_child as xmlDtdPtr as *mut _xmlDtd;
                current_block = 6072622540298447352;
            }
        } else {
            new_child = xmlAddChild(nodep, child);
            if php_zend_type_core::ptr_is_absent(new_child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block = 1940287908633038921;
            } else {
                dom_reconcile_ns((*nodep).doc as xmlDocPtr, new_child);
                current_block = 6072622540298447352;
            }
        }
        match current_block {
            6072622540298447352 => {}
            _ => {
                php_dom_throw_error(INVALID_STATE_ERR, stricterror);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    php_dom_create_object(new_child, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_appendChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut childobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    dom_node_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_node_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_node_class_entry).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    childobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*childobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*childobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    child = (*((*childobj).ptr as *mut php_libxml_node_ptr)).node;
    dom_node_append_child_legacy(return_value, intern, childobj, nodep, child);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_appendChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut childobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    dom_modern_node_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_modern_node_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_modern_node_class_entry).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    childobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*childobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*childobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    child = (*((*childobj).ptr as *mut php_libxml_node_ptr)).node;
    if php_dom_pre_insert_is_parent_invalid(nodep) {
        php_dom_throw_error(HIERARCHY_REQUEST_ERR, true_0 != 0);
        return;
    }
    php_libxml_invalidate_node_list_cache((*intern).document);
    php_dom_node_append((*intern).document, child, nodep);
    php_dom_create_object(child, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_hasChildNodes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    (*return_value).u1.type_info = (if dom_node_children_valid(nodep)
        as ::core::ffi::c_int != 0 && php_zend_type_core::ptr_is_present((*nodep).children.is_null())
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_cloneNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut recursive,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    n = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    let mut private_data: *mut php_dom_private_data = ::core::ptr::null_mut::<
        php_dom_private_data,
    >();
    let mut clone_document: bool = (*n).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*n).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint;
    if php_dom_follow_spec_intern(intern) {
        if clone_document {
            private_data = php_dom_private_data_create();
        } else {
            private_data = php_dom_get_private_data(intern) as *mut php_dom_private_data;
        }
    }
    node = dom_clone_node(
        php_dom_ns_mapper_from_private(private_data) as *mut php_dom_libxml_ns_mapper,
        n as xmlNodePtr,
        (*n).doc as xmlDocPtr,
        recursive,
    ) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        if php_zend_type_core::value_is_nonzero(clone_document as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(private_data.is_null()) {
            php_dom_private_data_destroy(private_data);
        }
        if instanceof_function((*intern).std.ce, dom_modern_node_class_entry) {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if clone_document {
        let mut new_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
        if php_zend_type_core::ptr_is_present(private_data.is_null()) {
            let mut ce: *mut zend_class_entry = if (*n).type_0 as ::core::ffi::c_uint
                == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                dom_xml_document_class_entry
            } else {
                dom_html_document_class_entry
            };
            new_intern = php_dom_instantiate_object_helper(
                return_value,
                ce,
                node as xmlNodePtr,
                ::core::ptr::null_mut::<dom_object>(),
            );
        } else {
            php_dom_create_object(
                node as xmlNodePtr,
                return_value,
                ::core::ptr::null_mut::<dom_object>(),
            );
            new_intern = php_dom_obj_from_obj(
                (*return_value).value.obj as *mut zend_object,
            );
        }
        php_dom_update_document_after_clone(
            intern,
            n as xmlNodePtr,
            new_intern,
            node as xmlNodePtr,
        );
        (*(*new_intern).document).private_data = php_dom_libxml_private_data_header(
            private_data,
        ) as *mut php_libxml_private_data_header;
    } else {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*n).ns.is_null()) && php_zend_type_core::ptr_is_absent((*node).ns.is_null())
        {
            (*node).ns = (*n).ns;
        }
        php_dom_create_object(node as xmlNodePtr, return_value, intern);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_normalize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    if php_dom_follow_spec_intern(intern) {
        php_dom_normalize_modern(nodep as xmlNodePtr);
    } else {
        php_dom_normalize_legacy(nodep as xmlNodePtr);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_isSupported(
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
pub unsafe extern "C" fn zim_DOMNode_hasAttributes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    (*return_value).u1.type_info = (if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).properties.is_null())
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn dom_node_is_same_node(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodeotherp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeotherobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    nodeotherobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*nodeotherobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*nodeotherobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodeotherp = (*((*nodeotherobj).ptr as *mut php_libxml_node_ptr)).node;
    if nodep == nodeotherp {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_isSameNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 1924505913685386279;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            1924505913685386279 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    dom_node_class_entry,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_node_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_node_class_entry).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    dom_node_is_same_node(execute_data, return_value, node);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_isSameNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 1924505913685386279;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            1924505913685386279 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    dom_modern_node_class_entry,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_modern_node_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_modern_node_class_entry).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    dom_node_is_same_node(execute_data, return_value, node);
}
unsafe extern "C" fn php_dom_node_is_content_equal(
    mut this: *const xmlNode,
    mut other: *const xmlNode,
) -> bool {
    let mut this_content: *mut xmlChar = xmlNodeGetContent(this);
    let mut other_content: *mut xmlChar = xmlNodeGetContent(other);
    let mut result: bool = xmlStrEqual(this_content, other_content) != 0;
    xmlFree
        .expect("non-null function pointer")(this_content as *mut ::core::ffi::c_void);
    xmlFree
        .expect("non-null function pointer")(other_content as *mut ::core::ffi::c_void);
    return result;
}
unsafe extern "C" fn php_dom_node_is_ns_uri_equal(
    mut this: *const xmlNode,
    mut other: *const xmlNode,
) -> bool {
    let mut this_ns: *const xmlChar = if php_zend_type_core::ptr_is_present((*this).ns.is_null()) {
        (*(*this).ns).href
    } else {
        ::core::ptr::null::<xmlChar>()
    };
    let mut other_ns: *const xmlChar = if php_zend_type_core::ptr_is_present((*other).ns.is_null()) {
        (*(*other).ns).href
    } else {
        ::core::ptr::null::<xmlChar>()
    };
    return xmlStrEqual(this_ns, other_ns) != 0;
}
unsafe extern "C" fn php_dom_node_is_ns_prefix_equal(
    mut this: *const xmlNode,
    mut other: *const xmlNode,
) -> bool {
    let mut this_ns: *const xmlChar = if php_zend_type_core::ptr_is_present((*this).ns.is_null()) {
        (*(*this).ns).prefix
    } else {
        ::core::ptr::null::<xmlChar>()
    };
    let mut other_ns: *const xmlChar = if php_zend_type_core::ptr_is_present((*other).ns.is_null()) {
        (*(*other).ns).prefix
    } else {
        ::core::ptr::null::<xmlChar>()
    };
    return xmlStrEqual(this_ns, other_ns) != 0;
}
unsafe extern "C" fn php_dom_node_count_list_size_xmlNode(
    mut node: *const xmlNode,
) -> size_t {
    let mut counter: size_t = 0 as size_t;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        counter = counter.wrapping_add(1);
        node = (*node).next;
    }
    return counter;
}
unsafe extern "C" fn php_dom_node_count_list_size_xmlNs(
    mut node: *const xmlNs,
) -> size_t {
    let mut counter: size_t = 0 as size_t;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        counter = counter.wrapping_add(1);
        node = (*node).next;
    }
    return counter;
}
unsafe extern "C" fn php_dom_node_list_equality_check_ordered_xmlNode(
    mut list1: *const xmlNode,
    mut list2: *const xmlNode,
    mut spec_compliant: bool,
) -> bool {
    let mut count: size_t = php_dom_node_count_list_size_xmlNode(list1);
    if count != php_dom_node_count_list_size_xmlNode(list2) {
        return false_0 != 0;
    }
    let mut i: size_t = 0 as size_t;
    while i < count {
        if !php_dom_node_is_equal_node(list1, list2, spec_compliant) {
            return false_0 != 0;
        }
        list1 = (*list1).next;
        list2 = (*list2).next;
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_dom_node_list_equality_check_unordered_xmlNode(
    mut list1: *const xmlNode,
    mut list2: *const xmlNode,
    mut spec_compliant: bool,
) -> bool {
    let mut count: size_t = php_dom_node_count_list_size_xmlNode(list1);
    if count != php_dom_node_count_list_size_xmlNode(list2) {
        return false_0 != 0;
    }
    let mut n1: *const xmlNode = list1;
    while php_zend_type_core::ptr_is_present(n1.is_null()) {
        let mut found: bool = false_0 != 0;
        let mut n2: *const xmlNode = list2;
        while php_zend_type_core::ptr_is_present(n2.is_null()) && !found {
            if php_dom_node_is_equal_node(n1, n2, spec_compliant) {
                found = true_0 != 0;
            }
            n2 = (*n2).next;
        }
        if !found {
            return false_0 != 0;
        }
        n1 = (*n1).next;
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_dom_node_list_equality_check_unordered_xmlNs(
    mut list1: *const xmlNs,
    mut list2: *const xmlNs,
    mut spec_compliant: bool,
) -> bool {
    let mut count: size_t = php_dom_node_count_list_size_xmlNs(list1);
    if count != php_dom_node_count_list_size_xmlNs(list2) {
        return false_0 != 0;
    }
    let mut n1: *const xmlNs = list1;
    while php_zend_type_core::ptr_is_present(n1.is_null()) {
        let mut found: bool = false_0 != 0;
        let mut n2: *const xmlNs = list2;
        while php_zend_type_core::ptr_is_present(n2.is_null()) && !found {
            if php_dom_node_is_equal_node(
                n1 as *const xmlNode,
                n2 as *const xmlNode,
                spec_compliant,
            ) {
                found = true_0 != 0;
            }
            n2 = (*n2).next;
        }
        if !found {
            return false_0 != 0;
        }
        n1 = (*n1).next;
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_dom_is_equal_attr(
    mut this_attr: *const xmlAttr,
    mut other_attr: *const xmlAttr,
) -> bool {
    return xmlStrEqual((*this_attr).name, (*other_attr).name) != 0
        && php_dom_node_is_ns_uri_equal(
            this_attr as *const xmlNode,
            other_attr as *const xmlNode,
        ) as ::core::ffi::c_int != 0
        && php_dom_node_is_content_equal(
            this_attr as *const xmlNode,
            other_attr as *const xmlNode,
        ) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn php_dom_node_is_equal_node_check_stack_limit() -> bool {
    return zend_call_stack_overflowed(executor_globals.stack_limit);
}
unsafe extern "C" fn php_dom_node_is_equal_node(
    mut this: *const xmlNode,
    mut other: *const xmlNode,
    mut spec_compliant: bool,
) -> bool {
    if php_dom_node_is_equal_node_check_stack_limit() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Maximum call stack size reached.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return false_0 != 0;
    }
    if (*this).type_0 as ::core::ffi::c_uint != (*other).type_0 as ::core::ffi::c_uint {
        return false_0 != 0;
    }
    if (*this).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return xmlStrEqual((*this).name, (*other).name) != 0
            && php_zend_type_core::value_is_nonzero(php_dom_node_is_ns_prefix_equal(this, other) as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(php_dom_node_is_ns_uri_equal(this, other) as ::core::ffi::c_int)
            && php_dom_node_list_equality_check_unordered_xmlNode(
                (*this).properties as *const xmlNode,
                (*other).properties as *const xmlNode,
                spec_compliant,
            ) as ::core::ffi::c_int != 0
            && (php_zend_type_core::value_is_nonzero(spec_compliant as ::core::ffi::c_int)
                || php_dom_node_list_equality_check_unordered_xmlNs(
                    (*this).nsDef,
                    (*other).nsDef,
                    false_0 != 0,
                ) as ::core::ffi::c_int != 0)
            && php_dom_node_list_equality_check_ordered_xmlNode(
                (*this).children,
                (*other).children,
                spec_compliant,
            ) as ::core::ffi::c_int != 0
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut this_dtd: *const xmlDtd = this as *const xmlDtd;
        let mut other_dtd: *const xmlDtd = other as *const xmlDtd;
        return xmlStrEqual((*this_dtd).name, (*other_dtd).name) != 0
            && xmlStrEqual((*this_dtd).ExternalID, (*other_dtd).ExternalID) != 0
            && xmlStrEqual((*this_dtd).SystemID, (*other_dtd).SystemID) != 0;
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_PI_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return xmlStrEqual((*this).name, (*other).name) != 0
            && xmlStrEqual((*this).content, (*other).content) != 0
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_COMMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return xmlStrEqual((*this).content, (*other).content) != 0
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut this_attr: *const xmlAttr = this as *const xmlAttr;
        let mut other_attr: *const xmlAttr = other as *const xmlAttr;
        return php_dom_is_equal_attr(this_attr, other_attr);
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return xmlStrEqual((*this).name, (*other).name) != 0
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_ENTITY_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_NOTATION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut this_entity: *const xmlEntity = this as *const xmlEntity;
        let mut other_entity: *const xmlEntity = other as *const xmlEntity;
        return (*this_entity).etype as ::core::ffi::c_uint
            == (*other_entity).etype as ::core::ffi::c_uint
            && xmlStrEqual((*this_entity).name, (*other_entity).name) != 0
            && xmlStrEqual((*this_entity).ExternalID, (*other_entity).ExternalID) != 0
            && xmlStrEqual((*this_entity).SystemID, (*other_entity).SystemID) != 0
            && php_zend_type_core::value_is_nonzero(php_dom_node_is_content_equal(this, other) as ::core::ffi::c_int);
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_NAMESPACE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut this_ns: *const xmlNs = this as *const xmlNs;
        let mut other_ns: *const xmlNs = other as *const xmlNs;
        return xmlStrEqual((*this_ns).prefix, (*other_ns).prefix) != 0
            && xmlStrEqual((*this_ns).href, (*other_ns).href) != 0;
    } else if (*this).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*this).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return php_dom_node_list_equality_check_ordered_xmlNode(
            (*this).children,
            (*other).children,
            spec_compliant,
        )
    }
    return false_0 != 0;
}
unsafe extern "C" fn dom_node_is_equal_node_common(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut otherp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut result: bool = false;
    id = &raw mut (*execute_data).This;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 14945149239039849694;
            } else {
                current_block_44 = 4495394744059808450;
            }
        } else {
            current_block_44 = 4495394744059808450;
        }
        match current_block_44 {
            14945149239039849694 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node,
                    dom_get_node_ce(modern),
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if !dom_get_node_ce(modern).is_null() {
                        _error = &raw mut (*(*(dom_get_node_ce
                            as unsafe extern "C" fn(
                                bool,
                            ) -> *mut zend_class_entry)(modern))
                            .name)
                            .val as *mut ::core::ffi::c_char;
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    intern = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    otherp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if nodep == otherp {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) || php_zend_type_core::ptr_is_absent(otherp.is_null()) {
        (*return_value).u1.type_info = (if php_zend_type_core::ptr_is_absent(nodep.is_null()) && php_zend_type_core::ptr_is_absent(otherp.is_null()) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    }
    result = php_dom_node_is_equal_node(
        nodep as *const xmlNode,
        otherp as *const xmlNode,
        modern,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(result as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_isEqualNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_is_equal_node_common(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_isEqualNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_is_equal_node_common(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn dom_locate_a_namespace_prefix(
    mut elem: xmlNodePtr,
    mut uri: *const ::core::ffi::c_char,
) -> *const xmlChar {
    if php_zend_type_core::ptr_is_absent(elem.is_null())
        || (*elem).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<xmlChar>();
    }
    loop {
        if php_zend_type_core::ptr_is_present((*elem).ns.is_null()) && !(*(*elem).ns).prefix.is_null()
            && xmlStrEqual((*(*elem).ns).href, uri as *mut xmlChar) != 0
        {
            return (*(*elem).ns).prefix;
        }
        let mut attr: xmlAttrPtr = (*elem).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) && php_zend_type_core::ptr_is_present((*attr).children.is_null())
                && xmlStrEqual(
                    (*(*attr).ns).prefix,
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ) != 0
                && xmlStrEqual((*(*attr).children).content, uri as *mut xmlChar) != 0
            {
                return (*attr).name;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
        elem = (*elem).parent as xmlNodePtr;
        if !(php_zend_type_core::ptr_is_present(elem.is_null())
            && (*elem).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            break;
        }
    }
    return ::core::ptr::null::<xmlChar>();
}
unsafe extern "C" fn dom_node_lookup_prefix(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut lookupp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut uri_len: size_t = 0 as size_t;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        (if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
            b"s!\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"s\0" as *const u8 as *const ::core::ffi::c_char
        }),
        &raw mut uri,
        &raw mut uri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_zend_type_core::value_is_positive(uri_len) {
        match (*nodep).type_0 as ::core::ffi::c_uint {
            1 => {
                lookupp = nodep;
            }
            9 | 13 => {
                lookupp = xmlDocGetRootElement(nodep as xmlDocPtr as *const xmlDoc);
            }
            6 | 12 | 11 | 10 | 14 => {
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
            _ => {
                lookupp = (*nodep).parent as xmlNodePtr;
            }
        }
        if php_zend_type_core::ptr_is_present(lookupp.is_null()) {
            if modern {
                let mut result: *const ::core::ffi::c_char = dom_locate_a_namespace_prefix(
                    lookupp,
                    uri,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(result.is_null()) {
                    let mut _s: *const ::core::ffi::c_char = result;
                    let mut __z: *mut zval = return_value;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
            } else {
                nsptr = xmlSearchNsByHref(
                    (*lookupp).doc as xmlDocPtr,
                    lookupp,
                    uri as *mut xmlChar,
                );
                if php_zend_type_core::ptr_is_present(nsptr.is_null()) && php_zend_type_core::ptr_is_present((*nsptr).prefix.is_null()) {
                    let mut _s_0: *const ::core::ffi::c_char = (*nsptr).prefix
                        as *const ::core::ffi::c_char;
                    let mut __z_0: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
            }
        }
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_lookupPrefix(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_lookup_prefix(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_lookupPrefix(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_lookup_prefix(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn dom_locate_a_namespace(
    mut node: *const xmlNode,
    mut prefix: *const zend_string,
) -> *const ::core::ffi::c_char {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(prefix.is_null()) {
            if (*prefix).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw const (*prefix).val as *const ::core::ffi::c_char,
                    (*prefix).len,
                    b"xml\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                return DOM_XML_NS_URI.as_ptr();
            }
            if (*prefix).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw const (*prefix).val as *const ::core::ffi::c_char,
                    (*prefix).len,
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                return DOM_XMLNS_NS_URI.as_ptr();
            }
        }
        loop {
            if php_zend_type_core::ptr_is_present((*node).ns.is_null())
                && xmlStrEqual(
                    (*(*node).ns).prefix,
                    (if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                        &raw const (*prefix).val as *const ::core::ffi::c_char
                    } else {
                        ::core::ptr::null::<::core::ffi::c_char>()
                    }) as *mut xmlChar,
                ) != 0
            {
                return (*(*node).ns).href as *const ::core::ffi::c_char;
            }
            let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                if !(php_zend_type_core::ptr_is_absent((*attr).ns.is_null())
                    || !php_dom_ns_is_fast_ex(
                        (*attr).ns as xmlNsPtr,
                        php_dom_ns_is_xmlns_magic_token,
                    ))
                {
                    if php_zend_type_core::ptr_is_present(prefix.is_null())
                        && xmlStrEqual(
                            (*(*attr).ns).prefix,
                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0
                        && xmlStrEqual(
                            (*attr).name,
                            &raw const (*prefix).val as *const ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0
                        || php_zend_type_core::ptr_is_absent(prefix.is_null()) && (*(*attr).ns).prefix.is_null()
                            && xmlStrEqual(
                                (*attr).name,
                                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut xmlChar,
                            ) != 0
                    {
                        if php_zend_type_core::ptr_is_present((*attr).children.is_null())
                            && *(*(*attr).children)
                                .content
                                .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int != '\0' as i32
                        {
                            return (*(*attr).children).content
                                as *const ::core::ffi::c_char
                        } else {
                            return ::core::ptr::null::<::core::ffi::c_char>()
                        }
                    }
                }
                attr = (*attr).next as xmlAttrPtr;
            }
            if php_zend_type_core::ptr_is_absent((*node).parent.is_null())
                || (*(*node).parent).type_0 as ::core::ffi::c_uint
                    != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            node = (*node).parent;
        }
    } else if (*node).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = xmlDocGetRootElement(node as xmlDocPtr as *const xmlDoc)
            as *const xmlNode;
        if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        return dom_locate_a_namespace(node, prefix);
    } else if (*node).type_0 as ::core::ffi::c_uint
        == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<::core::ffi::c_char>()
    } else {
        if php_zend_type_core::ptr_is_absent((*node).parent.is_null())
            || (*(*node).parent).type_0 as ::core::ffi::c_uint
                != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        return dom_locate_a_namespace((*node).parent, prefix);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_isDefaultNamespace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut uri_len: size_t = 0 as size_t;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 10399321362245223758;
            } else {
                current_block_41 = 15089075282327824602;
            }
        } else {
            current_block_41 = 15089075282327824602;
        }
        match current_block_41 {
            10399321362245223758 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut uri,
                    &raw mut uri_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_zend_type_core::value_is_positive(uri_len) {
        if (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*nodep).type_0 as ::core::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            nodep = xmlDocGetRootElement(nodep as xmlDocPtr as *const xmlDoc);
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        nsptr = xmlSearchNs(
            (*nodep).doc as xmlDocPtr,
            nodep,
            ::core::ptr::null::<xmlChar>(),
        );
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) && xmlStrEqual((*nsptr).href, uri as *mut xmlChar) != 0 {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_isDefaultNamespace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut uri_len: size_t = 0 as size_t;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 3160140712158701372;
            } else {
                current_block_41 = 5601891728916014340;
            }
        } else {
            current_block_41 = 5601891728916014340;
        }
        match current_block_41 {
            3160140712158701372 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut uri,
                    &raw mut uri_len,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_zend_type_core::value_is_zero(uri_len) {
        uri = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut ns_uri: *const ::core::ffi::c_char = dom_locate_a_namespace(
        nodep as *const xmlNode,
        ::core::ptr::null::<zend_string>(),
    );
    (*return_value).u1.type_info = (if xmlStrEqual(
        uri as *mut xmlChar,
        ns_uri as *mut xmlChar,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_lookupNamespaceURI(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut prefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    id = &raw mut (*execute_data).This;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 14775119014532381840;
            } else {
                current_block_42 = 5783071609795492627;
            }
        } else {
            current_block_42 = 5783071609795492627;
        }
        match current_block_42 {
            14775119014532381840 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut prefix,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    if php_dom_follow_spec_intern(intern) {
        if php_zend_type_core::ptr_is_present(prefix.is_null()) && php_zend_type_core::value_is_zero((*prefix).len) {
            prefix = ::core::ptr::null_mut::<zend_string>();
        }
        let mut ns_uri: *const ::core::ffi::c_char = dom_locate_a_namespace(
            nodep as *const xmlNode,
            prefix,
        );
        if php_zend_type_core::ptr_is_absent(ns_uri.is_null()) {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        } else {
            let mut _s: *const ::core::ffi::c_char = ns_uri;
            let mut __z_0: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
    } else {
        if (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*nodep).type_0 as ::core::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            nodep = xmlDocGetRootElement(nodep as xmlDocPtr as *const xmlDoc);
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
        }
        nsptr = xmlSearchNs(
            (*nodep).doc as xmlDocPtr,
            nodep,
            (if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                &raw mut (*prefix).val as *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_char>()
            }) as *mut xmlChar,
        );
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) && php_zend_type_core::ptr_is_present((*nsptr).href.is_null()) {
            let mut _s_0: *const ::core::ffi::c_char = (*nsptr).href
                as *mut ::core::ffi::c_char;
            let mut __z_1: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_NULL as uint32_t;
}
unsafe extern "C" fn dom_canonicalize_node_parent_lookup_cb(
    mut user_data: *mut ::core::ffi::c_void,
    mut node: xmlNodePtr,
    mut parent: xmlNodePtr,
) -> ::core::ffi::c_int {
    let mut root: xmlNodePtr = user_data as xmlNodePtr;
    if node == root {
        return 1 as ::core::ffi::c_int;
    }
    node = parent;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if node == root {
            return 1 as ::core::ffi::c_int;
        }
        node = (*node).parent as xmlNodePtr;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn dom_canonicalization(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut xpath_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ns_prefixes: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodeset: xmlNodeSetPtr = ::core::ptr::null_mut::<xmlNodeSet>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut exclusive: bool = 0 as ::core::ffi::c_int != 0;
    let mut with_comments: bool = 0 as ::core::ffi::c_int != 0;
    let mut inclusive_ns_prefixes: *mut *mut xmlChar = ::core::ptr::null_mut::<
        *mut xmlChar,
    >();
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut file_len: size_t = 0 as size_t;
    let mut buf: xmlOutputBufferPtr = ::core::ptr::null_mut::<xmlOutputBuffer>();
    let mut ctxp: xmlXPathContextPtr = ::core::ptr::null_mut::<xmlXPathContext>();
    let mut xpathobjp: xmlXPathObjectPtr = ::core::ptr::null_mut::<xmlXPathObject>();
    id = &raw mut (*execute_data).This;
    if mode == 0 as ::core::ffi::c_int {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"|bba!a!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut exclusive,
            &raw mut with_comments,
            &raw mut xpath_array,
            &raw mut ns_prefixes,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|bba!a!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file,
        &raw mut file_len,
        &raw mut exclusive,
        &raw mut with_comments,
        &raw mut xpath_array,
        &raw mut ns_prefixes,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    docp = (*nodep).doc as xmlDocPtr;
    let mut links: HashTable = _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    };
    let mut modern: bool = php_dom_follow_spec_node(nodep as *const xmlNode);
    if modern {
        let mut root: xmlNodePtr = nodep;
        while php_zend_type_core::ptr_is_present((*root).parent.is_null()) {
            root = (*root).parent as xmlNodePtr;
        }
        if ((*root).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*root).type_0 as ::core::ffi::c_uint
                != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            php_dom_throw_error_with_message(
                HIERARCHY_REQUEST_ERR,
                b"Canonicalization can only happen on nodes attached to a document.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return;
        }
        _zend_hash_init(
            &raw mut links,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        let mut root_element: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
        if php_zend_type_core::ptr_is_present(root_element.is_null()) {
            dom_relink_ns_decls(&raw mut links, root_element);
        }
    } else if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Node must be associated with a document\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut simple_node_parent_lookup_callback: bool = false_0 != 0;
    if php_zend_type_core::ptr_is_absent(xpath_array.is_null()) {
        if (*nodep).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*nodep).type_0 as ::core::ffi::c_uint
                != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            simple_node_parent_lookup_callback = true_0 != 0;
        }
        current_block = 7301440000599063274;
    } else {
        let mut ht: *mut HashTable = (*xpath_array).value.arr as *mut HashTable;
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut xquery: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        tmp = zend_hash_find_deref(
            ht,
            *zend_known_strings.offset(ZEND_STR_QUERY as ::core::ffi::c_int as isize),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            zend_argument_value_error(
                (3 as ::core::ffi::c_int + mode) as uint32_t,
                b"must have a \"query\" key\0" as *const u8 as *const ::core::ffi::c_char,
            );
            current_block = 282937411252955887;
        } else if zval_get_type(tmp) as ::core::ffi::c_int != IS_STRING {
            zend_argument_type_error(
                (3 as ::core::ffi::c_int + mode) as uint32_t,
                b"\"query\" option must be a string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(tmp),
            );
            current_block = 282937411252955887;
        } else {
            xquery = &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char;
            ctxp = xmlXPathNewContext(docp);
            (*ctxp).node = nodep;
            tmp = zend_hash_str_find_deref(
                ht,
                b"namespaces\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && zval_get_type(tmp) as ::core::ffi::c_int == IS_ARRAY
                && !(php_zend_type_core::flags_any_set((*(*tmp).value.arr).u.flags, HASH_FLAG_PACKED as uint32_t))
            {
                let mut tmpns: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut prefix: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let mut __ht: *const HashTable = (*tmp).value.arr;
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        prefix = (*_p).key as *mut zend_string;
                        tmpns = _z;
                        if (zval_get_type(tmpns) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            tmpns = &raw mut (*(*tmpns).value.ref_0).val as *mut zval;
                        }
                        if zval_get_type(tmpns) as ::core::ffi::c_int == IS_STRING {
                            if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                                xmlXPathRegisterNs(
                                    ctxp,
                                    &raw mut (*prefix).val as *mut ::core::ffi::c_char
                                        as *mut xmlChar,
                                    &raw mut (*(*tmpns).value.str_0).val
                                        as *mut ::core::ffi::c_char as *mut xmlChar,
                                );
                            }
                        }
                    }
                    _p = _p.offset(1);
                }
            }
            xpathobjp = xmlXPathEvalExpression(xquery as *mut xmlChar, ctxp);
            (*ctxp).node = ::core::ptr::null_mut::<xmlNode>();
            if php_zend_type_core::ptr_is_present(xpathobjp.is_null())
                && (*xpathobjp).type_0 as ::core::ffi::c_uint
                    == XPATH_NODESET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                nodeset = (*xpathobjp).nodesetval;
                current_block = 7301440000599063274;
            } else {
                if php_zend_type_core::ptr_is_present(xpathobjp.is_null()) {
                    xmlXPathFreeObject(xpathobjp);
                }
                xmlXPathFreeContext(ctxp);
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"XPath query did not return a nodeset\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 282937411252955887;
            }
        }
    }
    match current_block {
        7301440000599063274 => {
            if php_zend_type_core::ptr_is_present(ns_prefixes.is_null()) {
                if exclusive {
                    let mut tmpns_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut nscount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    inclusive_ns_prefixes = _safe_emalloc(
                        zend_hash_num_elements((*ns_prefixes).value.arr)
                            .wrapping_add(1 as uint32_t) as size_t,
                        ::core::mem::size_of::<*mut xmlChar>() as size_t,
                        0 as size_t,
                    ) as *mut *mut xmlChar;
                    let mut __ht_0: *const HashTable = (*ns_prefixes).value.arr;
                    let mut _count: uint32_t = (*__ht_0).nNumUsed;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count) {
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            tmpns_0 = _z_0;
                            if (zval_get_type(tmpns_0) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                tmpns_0 = &raw mut (*(*tmpns_0).value.ref_0).val
                                    as *mut zval;
                            }
                            if zval_get_type(tmpns_0) as ::core::ffi::c_int == IS_STRING
                            {
                                let fresh0 = nscount;
                                nscount = nscount + 1;
                                let ref mut fresh1 = *inclusive_ns_prefixes
                                    .offset(fresh0 as isize);
                                *fresh1 = &raw mut (*(*tmpns_0).value.str_0).val
                                    as *mut ::core::ffi::c_char as *mut xmlChar;
                            }
                        }
                        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size as isize)
                            as *mut zval;
                        _count = _count.wrapping_sub(1);
                    }
                    let ref mut fresh2 = *inclusive_ns_prefixes.offset(nscount as isize);
                    *fresh2 = ::core::ptr::null_mut::<xmlChar>();
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_NOTICE,
                        b"Inclusive namespace prefixes only allowed in exclusive mode.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            if mode == 1 as ::core::ffi::c_int {
                buf = xmlOutputBufferCreateFilename(
                    file,
                    ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
                    0 as ::core::ffi::c_int,
                );
            } else {
                buf = xmlAllocOutputBuffer(
                    ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
                );
            }
            if php_zend_type_core::ptr_is_present(buf.is_null()) {
                if simple_node_parent_lookup_callback {
                    ret = xmlC14NExecute(
                        docp,
                        Some(
                            dom_canonicalize_node_parent_lookup_cb
                                as unsafe extern "C" fn(
                                    *mut ::core::ffi::c_void,
                                    xmlNodePtr,
                                    xmlNodePtr,
                                ) -> ::core::ffi::c_int,
                        ),
                        nodep as *mut ::core::ffi::c_void,
                        exclusive as ::core::ffi::c_int,
                        inclusive_ns_prefixes,
                        with_comments as ::core::ffi::c_int,
                        buf,
                    );
                } else {
                    ret = xmlC14NDocSaveTo(
                        docp,
                        nodeset,
                        exclusive as ::core::ffi::c_int,
                        inclusive_ns_prefixes,
                        with_comments as ::core::ffi::c_int,
                        buf,
                    );
                }
            }
            if php_zend_type_core::ptr_is_present(inclusive_ns_prefixes.is_null()) {
                _efree(inclusive_ns_prefixes as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(xpathobjp.is_null()) {
                xmlXPathFreeObject(xpathobjp);
            }
            if php_zend_type_core::ptr_is_present(ctxp.is_null()) {
                xmlXPathFreeContext(ctxp);
            }
            if php_zend_type_core::ptr_is_absent(buf.is_null()) || ret < 0 as ::core::ffi::c_int {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else if mode == 0 as ::core::ffi::c_int {
                let mut size: size_t = xmlOutputBufferGetSize(buf);
                if php_zend_type_core::value_is_positive(size) {
                    let mut __z: *mut zval = return_value;
                    let mut __s: *mut zend_string = zend_string_init(
                        xmlOutputBufferGetContent(buf) as *mut ::core::ffi::c_char,
                        size,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    let mut __z_0: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
            }
            if php_zend_type_core::ptr_is_present(buf.is_null()) {
                let mut bytes: ::core::ffi::c_int = 0;
                bytes = xmlOutputBufferClose(buf);
                if mode == 1 as ::core::ffi::c_int && ret >= 0 as ::core::ffi::c_int {
                    if bytes < 0 as ::core::ffi::c_int {
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        let mut __z_1: *mut zval = return_value;
                        (*__z_1).value.lval = bytes as zend_long;
                        (*__z_1).u1.type_info = IS_LONG as uint32_t;
                    }
                }
            }
        }
        _ => {}
    }
    if modern {
        dom_unlink_ns_decls(&raw mut links);
        zend_hash_destroy(&raw mut links);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_C14N(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_canonicalization(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_C14NFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_canonicalization(execute_data, return_value, 1 as ::core::ffi::c_int);
}
unsafe extern "C" fn dom_node_get_node_path(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut throw: bool,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    value = xmlGetNodePath(nodep) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        if throw {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return;
        }
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        xmlFree.expect("non-null function pointer")(value as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_getNodePath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_get_node_path(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_getNodePath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_get_node_path(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_getLineNo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = xmlGetLineNo(nodep) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn dom_node_contains(
    mut thisp: xmlNodePtr,
    mut otherp: xmlNodePtr,
) -> bool {
    loop {
        if otherp == thisp {
            return true_0 != 0;
        }
        otherp = (*otherp).parent as xmlNodePtr;
        if php_zend_type_core::ptr_is_absent(otherp.is_null()) {
            break;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_contains(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut other: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut otherp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut unused_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut other,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent(other.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (!instanceof_function((*(*other).value.obj).ce, dom_node_class_entry)
        && !instanceof_function(
            (*(*other).value.obj).ce,
            dom_namespace_node_class_entry,
        )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type DOMNode|DOMNameSpaceNode|null, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_value_name(other),
        );
        return;
    }
    unused_intern = php_dom_obj_from_obj((*other).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*unused_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*unused_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    otherp = (*((*unused_intern).ptr as *mut php_libxml_node_ptr)).node;
    id = &raw mut (*execute_data).This;
    unused_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*unused_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*unused_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*unused_intern).ptr as *mut php_libxml_node_ptr)).node;
    (*return_value).u1.type_info = (if dom_node_contains(thisp, otherp)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_contains(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut other: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut otherp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut unused_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut other,
                    dom_modern_node_class_entry,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(dom_modern_node_class_entry.is_null()) {
                        _error = &raw mut (*(*dom_modern_node_class_entry).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_absent(other.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    unused_intern = php_dom_obj_from_obj((*other).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*unused_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*unused_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    otherp = (*((*unused_intern).ptr as *mut php_libxml_node_ptr)).node;
    id = &raw mut (*execute_data).This;
    unused_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*unused_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*unused_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*unused_intern).ptr as *mut php_libxml_node_ptr)).node;
    (*return_value).u1.type_info = (if dom_node_contains(thisp, otherp)
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_getRootNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut thisp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut options: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 6174974146017752131;
            } else {
                current_block_42 = 4495394744059808450;
            }
        } else {
            current_block_42 = 4495394744059808450;
        }
        match current_block_42 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array(
                    _arg,
                    &raw mut options,
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    id = &raw mut (*execute_data).This;
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    thisp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node;
    while php_zend_type_core::ptr_is_present((*thisp).parent.is_null()) {
        thisp = (*thisp).parent as xmlNodePtr;
    }
    php_dom_create_object(thisp, return_value, intern);
}
pub const DOCUMENT_POSITION_PRECEDING: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const DOCUMENT_POSITION_FOLLOWING: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
unsafe extern "C" fn dom_node_compare_document_position(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node_ce: *mut zend_class_entry,
) {
    let mut node2_is_ancestor_of_node1: bool = false;
    let mut node1_depth: size_t = 0;
    let mut node1_root: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut node1_is_ancestor_of_node2: bool = false;
    let mut node2_depth: size_t = 0;
    let mut node2_root: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut other: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut this: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut this_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut other_intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut node_zval,
                    node_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(node_ce.is_null()) {
                        _error = &raw mut (*(*node_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    id = &raw mut (*execute_data).This;
    this_intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*this_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*this_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    this = (*((*this_intern).ptr as *mut php_libxml_node_ptr)).node;
    other_intern = php_dom_obj_from_obj((*node_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*other_intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*other_intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    other = (*((*other_intern).ptr as *mut php_libxml_node_ptr)).node;
    if this == other {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = 0 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    let mut node1: xmlNodePtr = other;
    let mut node2: xmlNodePtr = this;
    let mut attr1: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr2: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if (*node1).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        attr1 = node1;
        node1 = (*attr1).parent as xmlNodePtr;
    }
    if (*node2).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        attr2 = node2;
        node2 = (*attr2).parent as xmlNodePtr;
        if php_zend_type_core::ptr_is_present(attr1.is_null()) && php_zend_type_core::ptr_is_present(node1.is_null()) && node2 == node1 {
            let mut attr: *const xmlAttr = (*node2).properties;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                if php_dom_is_equal_attr(attr, attr1 as *const xmlAttr) {
                    let mut __z_1: *mut zval = return_value;
                    (*__z_1).value.lval = (0x20 as ::core::ffi::c_int
                        | 0x2 as ::core::ffi::c_int) as zend_long;
                    (*__z_1).u1.type_info = IS_LONG as uint32_t;
                    return;
                } else if php_dom_is_equal_attr(attr, attr2 as *const xmlAttr) {
                    let mut __z_2: *mut zval = return_value;
                    (*__z_2).value.lval = (0x20 as ::core::ffi::c_int
                        | 0x4 as ::core::ffi::c_int) as zend_long;
                    (*__z_2).u1.type_info = IS_LONG as uint32_t;
                    return;
                }
                attr = (*attr).next;
            }
        }
    }
    if !(php_zend_type_core::ptr_is_absent(node1.is_null()) || php_zend_type_core::ptr_is_absent(node2.is_null())) {
        node2_is_ancestor_of_node1 = false_0 != 0;
        node1_depth = 0 as size_t;
        node1_root = node1;
        while php_zend_type_core::ptr_is_present((*node1_root).parent.is_null()) {
            node1_root = (*node1_root).parent as xmlNodePtr;
            if node1_root == node2 {
                node2_is_ancestor_of_node1 = true_0 != 0;
            }
            node1_depth = node1_depth.wrapping_add(1);
        }
        node1_is_ancestor_of_node2 = false_0 != 0;
        node2_depth = 0 as size_t;
        node2_root = node2;
        while php_zend_type_core::ptr_is_present((*node2_root).parent.is_null()) {
            node2_root = (*node2_root).parent as xmlNodePtr;
            if node2_root == node1 {
                node1_is_ancestor_of_node2 = true_0 != 0;
            }
            node2_depth = node2_depth.wrapping_add(1);
        }
        if !(node1_root != node2_root) {
            if php_zend_type_core::value_is_nonzero(node1_is_ancestor_of_node2 as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(attr1.is_null())
                || node1 == node2 && php_zend_type_core::ptr_is_present(attr2.is_null())
            {
                let mut __z_3: *mut zval = return_value;
                (*__z_3).value.lval = (0x8 as ::core::ffi::c_int
                    | 0x2 as ::core::ffi::c_int) as zend_long;
                (*__z_3).u1.type_info = IS_LONG as uint32_t;
                return;
            }
            if php_zend_type_core::value_is_nonzero(node2_is_ancestor_of_node1 as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(attr2.is_null())
                || node1 == node2 && php_zend_type_core::ptr_is_present(attr1.is_null())
            {
                let mut __z_4: *mut zval = return_value;
                (*__z_4).value.lval = (0x10 as ::core::ffi::c_int
                    | 0x4 as ::core::ffi::c_int) as zend_long;
                (*__z_4).u1.type_info = IS_LONG as uint32_t;
                return;
            }
            if node1_is_ancestor_of_node2 {
                let mut __z_5: *mut zval = return_value;
                (*__z_5).value.lval = 0x2 as zend_long;
                (*__z_5).u1.type_info = IS_LONG as uint32_t;
                return;
            } else if node2_is_ancestor_of_node1 {
                let mut __z_6: *mut zval = return_value;
                (*__z_6).value.lval = 0x4 as zend_long;
                (*__z_6).u1.type_info = IS_LONG as uint32_t;
                return;
            }
            if node1_depth > node2_depth {
                loop {
                    node1 = (*node1).parent as xmlNodePtr;
                    node1_depth = node1_depth.wrapping_sub(1);
                    if !(node1_depth > node2_depth) {
                        break;
                    }
                }
            } else if node2_depth > node1_depth {
                loop {
                    node2 = (*node2).parent as xmlNodePtr;
                    node2_depth = node2_depth.wrapping_sub(1);
                    if !(node2_depth > node1_depth) {
                        break;
                    }
                }
            }
            while (*node1).parent != (*node2).parent {
                node1 = (*node1).parent as xmlNodePtr;
                node2 = (*node2).parent as xmlNodePtr;
            }
            loop {
                node1 = (*node1).next as xmlNodePtr;
                if node1 == node2 {
                    let mut __z_7: *mut zval = return_value;
                    (*__z_7).value.lval = 0x2 as zend_long;
                    (*__z_7).u1.type_info = IS_LONG as uint32_t;
                    return;
                }
                if php_zend_type_core::ptr_is_absent(node1.is_null()) {
                    break;
                }
            }
            let mut __z_8: *mut zval = return_value;
            (*__z_8).value.lval = 0x4 as zend_long;
            (*__z_8).u1.type_info = IS_LONG as uint32_t;
            return;
        }
    }
    let mut ordering: zend_long = 0;
    if node1 == node2 {
        ordering = (if other_intern < this_intern {
            DOCUMENT_POSITION_PRECEDING
        } else {
            DOCUMENT_POSITION_FOLLOWING
        }) as zend_long;
    } else {
        ordering = (if node1 < node2 {
            DOCUMENT_POSITION_PRECEDING
        } else {
            DOCUMENT_POSITION_FOLLOWING
        }) as zend_long;
    }
    let mut __z_9: *mut zval = return_value;
    (*__z_9).value.lval = (0x1 as ::core::ffi::c_int | 0x20 as ::core::ffi::c_int)
        as zend_long | ordering;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode_compareDocumentPosition(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_compare_document_position(execute_data, return_value, dom_node_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node_compareDocumentPosition(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_node_compare_document_position(
        execute_data,
        return_value,
        dom_modern_node_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Node___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct %s, use document methods instead\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
            as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode___sleep(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_throw_exception_ex(
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as zend_long,
        b"Serialization of '%s' is not allowed, unless serialization methods are implemented in a subclass\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
            as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMNode___wakeup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_throw_exception_ex(
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as zend_long,
        b"Unserialization of '%s' is not allowed, unless unserialization methods are implemented in a subclass\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val
            as *mut ::core::ffi::c_char,
    );
}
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
#[inline(always)]
unsafe extern "C" fn dom_get_node_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_node_class_entry
    } else {
        dom_node_class_entry
    };
}
#[inline(always)]
unsafe extern "C" fn dom_get_namednodemap_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_namednodemap_class_entry
    } else {
        dom_namednodemap_class_entry
    };
}
#[inline(always)]
unsafe extern "C" fn dom_get_nodelist_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_nodelist_class_entry
    } else {
        dom_nodelist_class_entry
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
