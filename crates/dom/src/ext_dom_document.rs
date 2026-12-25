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
pub struct _xmlRelaxNG {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlRelaxNGParserCtxt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlRelaxNGValidCtxt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlSchema {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlSchemaParserCtxt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlSchemaValidCtxt {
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_update_class_constants(class_type: *mut zend_class_entry) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn getcwd(
        __buf: *mut ::core::ffi::c_char,
        __size: size_t,
    ) -> *mut ::core::ffi::c_char;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower_dup_ex(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn dom_get_doc_props(document: *mut php_libxml_ref_obj) -> dom_doc_propsptr;
    fn dom_get_doc_props_read_only(
        document: *const php_libxml_ref_obj,
    ) -> *const libxml_doc_props;
    fn dom_get_strict_error(document: *mut php_libxml_ref_obj) -> bool;
    fn dom_check_qname(
        qname: *mut ::core::ffi::c_char,
        localname: *mut *mut ::core::ffi::c_char,
        prefix: *mut *mut ::core::ffi::c_char,
        uri_len: ::core::ffi::c_int,
        name_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dom_get_ns(
        node: xmlNodePtr,
        uri: *mut ::core::ffi::c_char,
        errorcode: *mut ::core::ffi::c_int,
        prefix: *mut ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn dom_get_ns_unchecked(
        nodep: xmlNodePtr,
        uri: *mut ::core::ffi::c_char,
        prefix: *mut ::core::ffi::c_char,
    ) -> xmlNsPtr;
    fn php_dom_normalize_legacy(nodep: xmlNodePtr);
    fn php_dom_create_implementation(retval: *mut zval, modern: bool);
    fn dom_set_doc_classmap(
        document: *mut php_libxml_ref_obj,
        basece: *mut zend_class_entry,
        ce: *mut zend_class_entry,
    );
    fn dom_validate_and_extract(
        namespace: *const zend_string,
        qname: *const zend_string,
        localName: *mut *mut xmlChar,
        prefix: *mut *mut xmlChar,
    ) -> ::core::ffi::c_int;
    fn dom_compare_value(attr: *const xmlAttr, value: *const xmlChar) -> bool;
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
    fn dom_parent_node_replace_children(
        context: *mut dom_object,
        nodes: *mut zval,
        nodesc: uint32_t,
    );
    static mut dom_globals: zend_dom_globals;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlOutputBufferCreateBuffer(
        buffer: xmlBufferPtr,
        encoder: xmlCharEncodingHandlerPtr,
    ) -> xmlOutputBufferPtr;
    fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlValidateName(
        value: *const xmlChar,
        space: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlBufferCreate() -> xmlBufferPtr;
    fn xmlBufferFree(buf: xmlBufferPtr);
    fn xmlBufferContent(buf: *const xmlBuffer) -> *const xmlChar;
    fn xmlBufferLength(buf: *const xmlBuffer) -> ::core::ffi::c_int;
    fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlNewDocProp(
        doc: xmlDocPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlFreeProp(cur: xmlAttrPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocNodeEatName(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *mut xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
    fn xmlNewDocPI(
        doc: xmlDocPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocComment(doc: xmlDocPtr, content: *const xmlChar) -> xmlNodePtr;
    fn xmlNewCDataBlock(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlNewReference(doc: *const xmlDoc, name: *const xmlChar) -> xmlNodePtr;
    fn xmlNewDocRawNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr);
    fn xmlSearchNsByHref(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        href: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlDOMWrapAdoptNode(
        ctxt: xmlDOMWrapCtxtPtr,
        sourceDoc: xmlDocPtr,
        node: xmlNodePtr,
        destDoc: xmlDocPtr,
        destParent: xmlNodePtr,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlFindCharEncodingHandler(
        name: *const ::core::ffi::c_char,
    ) -> xmlCharEncodingHandlerPtr;
    fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> ::core::ffi::c_int;
    fn xmlInitParser();
    fn xmlSubstituteEntitiesDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlKeepBlanksDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlPedanticParserDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlLineNumbersDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlParseDocument(ctxt: xmlParserCtxtPtr) -> ::core::ffi::c_int;
    fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
    fn xmlCtxtUseOptions(
        ctxt: xmlParserCtxtPtr,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlDictLookup(
        dict: xmlDictPtr,
        name: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> *const xmlChar;
    fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlGetID(doc: xmlDocPtr, ID: *const xmlChar) -> xmlAttrPtr;
    fn xmlNewValidCtxt() -> xmlValidCtxtPtr;
    fn xmlFreeValidCtxt(_: xmlValidCtxtPtr);
    fn xmlValidateDocument(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> ::core::ffi::c_int;
    static mut xmlFree: xmlFreeFunc;
    fn __xmlDoValidityCheckingDefaultValue() -> *mut ::core::ffi::c_int;
    fn __xmlLoadExtDtdDefaultValue() -> *mut ::core::ffi::c_int;
    fn __xmlSaveNoEmptyTags() -> *mut ::core::ffi::c_int;
    fn xmlCreateURI() -> xmlURIPtr;
    fn xmlParseURIReference(
        uri: xmlURIPtr,
        str: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xmlURIEscapeStr(str: *const xmlChar, list: *const xmlChar) -> *mut xmlChar;
    fn xmlFreeURI(uri: xmlURIPtr);
    fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    fn xmlCreateFileParserCtxt(filename: *const ::core::ffi::c_char) -> xmlParserCtxtPtr;
    fn xmlCreateMemoryParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> xmlParserCtxtPtr;
    fn xmlSwitchToEncoding(
        ctxt: xmlParserCtxtPtr,
        handler: xmlCharEncodingHandlerPtr,
    ) -> ::core::ffi::c_int;
    fn htmlCreateFileParserCtxt(
        filename: *const ::core::ffi::c_char,
        encoding: *const ::core::ffi::c_char,
    ) -> htmlParserCtxtPtr;
    fn xmlXIncludeProcessFlags(
        doc: xmlDocPtr,
        flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn htmlCreateMemoryParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> htmlParserCtxtPtr;
    fn htmlParseDocument(ctxt: htmlParserCtxtPtr) -> ::core::ffi::c_int;
    fn htmlFreeParserCtxt(ctxt: htmlParserCtxtPtr);
    fn htmlCtxtUseOptions(
        ctxt: htmlParserCtxtPtr,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn htmlGetMetaEncoding(doc: htmlDocPtr) -> *const xmlChar;
    fn htmlDocDumpMemoryFormat(
        cur: xmlDocPtr,
        mem: *mut *mut xmlChar,
        size: *mut ::core::ffi::c_int,
        format: ::core::ffi::c_int,
    );
    fn htmlSaveFileFormat(
        filename: *const ::core::ffi::c_char,
        cur: xmlDocPtr,
        encoding: *const ::core::ffi::c_char,
        format: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn htmlNodeDumpFormatOutput(
        buf: xmlOutputBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        encoding: *const ::core::ffi::c_char,
        format: ::core::ffi::c_int,
    );
    fn php_libxml_increment_node_ptr(
        object: *mut php_libxml_node_object,
        node: xmlNodePtr,
        private_data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_decrement_node_ptr(
        object: *mut php_libxml_node_object,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_increment_doc_ref(
        object: *mut php_libxml_node_object,
        docp: xmlDocPtr,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_decrement_doc_ref(
        object: *mut php_libxml_node_object,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_node_free_resource(node: xmlNodePtr);
    fn php_libxml_error_handler(
        ctx: *mut ::core::ffi::c_void,
        msg: *const ::core::ffi::c_char,
        ...
    );
    fn php_libxml_ctx_warning(
        ctx: *mut ::core::ffi::c_void,
        msg: *const ::core::ffi::c_char,
        ...
    );
    fn php_libxml_ctx_error(
        ctx: *mut ::core::ffi::c_void,
        msg: *const ::core::ffi::c_char,
        ...
    );
    fn php_libxml_set_old_ns(doc: xmlDocPtr, ns: xmlNsPtr);
    static mut dom_node_class_entry: *mut zend_class_entry;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    static mut dom_modern_node_class_entry: *mut zend_class_entry;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
    fn php_dom_throw_error_with_message(
        error_code: dom_exception_code,
        error_message: *const ::core::ffi::c_char,
        strict_error: bool,
    );
    fn php_dom_libxml_ns_mapper_ensure_html_ns(
        mapper: *mut php_dom_libxml_ns_mapper,
    ) -> xmlNsPtr;
    fn php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
        mapper: *mut php_dom_libxml_ns_mapper,
        prefix: *const xmlChar,
        prefix_len: size_t,
        uri: *mut zend_string,
    ) -> xmlNsPtr;
    fn php_dom_get_ns_mapper(object: *mut dom_object) -> *mut php_dom_libxml_ns_mapper;
    fn php_dom_libxml_reconcile_modern(
        ns_mapper: *mut php_dom_libxml_ns_mapper,
        node: xmlNodePtr,
    );
    fn xmlRelaxNGNewParserCtxt(
        URL: *const ::core::ffi::c_char,
    ) -> xmlRelaxNGParserCtxtPtr;
    fn xmlRelaxNGNewMemParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> xmlRelaxNGParserCtxtPtr;
    fn xmlRelaxNGFreeParserCtxt(ctxt: xmlRelaxNGParserCtxtPtr);
    fn xmlRelaxNGSetParserErrors(
        ctxt: xmlRelaxNGParserCtxtPtr,
        err: xmlRelaxNGValidityErrorFunc,
        warn: xmlRelaxNGValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    );
    fn xmlRelaxNGParse(ctxt: xmlRelaxNGParserCtxtPtr) -> xmlRelaxNGPtr;
    fn xmlRelaxNGFree(schema: xmlRelaxNGPtr);
    fn xmlRelaxNGSetValidErrors(
        ctxt: xmlRelaxNGValidCtxtPtr,
        err: xmlRelaxNGValidityErrorFunc,
        warn: xmlRelaxNGValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    );
    fn xmlRelaxNGNewValidCtxt(schema: xmlRelaxNGPtr) -> xmlRelaxNGValidCtxtPtr;
    fn xmlRelaxNGFreeValidCtxt(ctxt: xmlRelaxNGValidCtxtPtr);
    fn xmlRelaxNGValidateDoc(
        ctxt: xmlRelaxNGValidCtxtPtr,
        doc: xmlDocPtr,
    ) -> ::core::ffi::c_int;
    fn xmlSchemaNewParserCtxt(URL: *const ::core::ffi::c_char) -> xmlSchemaParserCtxtPtr;
    fn xmlSchemaNewMemParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> xmlSchemaParserCtxtPtr;
    fn xmlSchemaFreeParserCtxt(ctxt: xmlSchemaParserCtxtPtr);
    fn xmlSchemaSetParserErrors(
        ctxt: xmlSchemaParserCtxtPtr,
        err: xmlSchemaValidityErrorFunc,
        warn: xmlSchemaValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    );
    fn xmlSchemaParse(ctxt: xmlSchemaParserCtxtPtr) -> xmlSchemaPtr;
    fn xmlSchemaFree(schema: xmlSchemaPtr);
    fn xmlSchemaSetValidErrors(
        ctxt: xmlSchemaValidCtxtPtr,
        err: xmlSchemaValidityErrorFunc,
        warn: xmlSchemaValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    );
    fn xmlSchemaSetValidOptions(
        ctxt: xmlSchemaValidCtxtPtr,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlSchemaNewValidCtxt(schema: xmlSchemaPtr) -> xmlSchemaValidCtxtPtr;
    fn xmlSchemaFreeValidCtxt(ctxt: xmlSchemaValidCtxtPtr);
    fn xmlSchemaValidateDoc(
        ctxt: xmlSchemaValidCtxtPtr,
        instance: xmlDocPtr,
    ) -> ::core::ffi::c_int;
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
pub type xmlBufferAllocationScheme = ::core::ffi::c_uint;
pub const XML_BUFFER_ALLOC_BOUNDED: xmlBufferAllocationScheme = 5;
pub const XML_BUFFER_ALLOC_HYBRID: xmlBufferAllocationScheme = 4;
pub const XML_BUFFER_ALLOC_IO: xmlBufferAllocationScheme = 3;
pub const XML_BUFFER_ALLOC_IMMUTABLE: xmlBufferAllocationScheme = 2;
pub const XML_BUFFER_ALLOC_EXACT: xmlBufferAllocationScheme = 1;
pub const XML_BUFFER_ALLOC_DOUBLEIT: xmlBufferAllocationScheme = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlBuffer {
    pub content: *mut xmlChar,
    pub use_0: ::core::ffi::c_uint,
    pub size: ::core::ffi::c_uint,
    pub alloc: xmlBufferAllocationScheme,
    pub contentIO: *mut xmlChar,
}
pub type xmlBuffer = _xmlBuffer;
pub type xmlBufferPtr = *mut xmlBuffer;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDOMWrapCtxt {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: ::core::ffi::c_int,
    pub namespaceMap: *mut ::core::ffi::c_void,
    pub getNsForNodeFunc: xmlDOMWrapAcquireNsFunction,
}
pub type xmlDOMWrapAcquireNsFunction = Option<
    unsafe extern "C" fn(
        xmlDOMWrapCtxtPtr,
        xmlNodePtr,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlNsPtr,
>;
pub type xmlDOMWrapCtxtPtr = *mut xmlDOMWrapCtxt;
pub type xmlDOMWrapCtxt = _xmlDOMWrapCtxt;
pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type htmlParserCtxtPtr = xmlParserCtxtPtr;
pub type htmlDocPtr = xmlDocPtr;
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
pub type dom_doc_propsptr = *mut libxml_doc_props;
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
pub type dom_load_mode = ::core::ffi::c_uint;
pub const DOM_LOAD_FILE: dom_load_mode = 1;
pub const DOM_LOAD_STRING: dom_load_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_dom_globals {
    pub suppress_warnings: bool,
}
pub type zend_dom_globals = _zend_dom_globals;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const XML_SAVE_WSNONSIG: C2RustUnnamed_16 = 128;
pub const XML_SAVE_AS_HTML: C2RustUnnamed_16 = 64;
pub const XML_SAVE_AS_XML: C2RustUnnamed_16 = 32;
pub const XML_SAVE_XHTML: C2RustUnnamed_16 = 16;
pub const XML_SAVE_NO_XHTML: C2RustUnnamed_16 = 8;
pub const XML_SAVE_NO_EMPTY: C2RustUnnamed_16 = 4;
pub const XML_SAVE_NO_DECL: C2RustUnnamed_16 = 2;
pub const XML_SAVE_FORMAT: C2RustUnnamed_16 = 1;
pub type xmlRelaxNG = _xmlRelaxNG;
pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
pub type xmlRelaxNGValidityErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlRelaxNGValidityWarningFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
pub type xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt;
pub type xmlRelaxNGValidCtxtPtr = *mut xmlRelaxNGValidCtxt;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const XML_SCHEMA_VAL_VC_I_CREATE: C2RustUnnamed_17 = 1;
pub type xmlSchema = _xmlSchema;
pub type xmlSchemaPtr = *mut xmlSchema;
pub type xmlSchemaValidityErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlSchemaValidityWarningFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlSchemaParserCtxt = _xmlSchemaParserCtxt;
pub type xmlSchemaParserCtxtPtr = *mut xmlSchemaParserCtxt;
pub type xmlSchemaValidCtxt = _xmlSchemaValidCtxt;
pub type xmlSchemaValidCtxtPtr = *mut xmlSchemaValidCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_validate_ns_guard {
    pub links: HashTable,
    pub active: bool,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_char_has_nul_byte(
    mut s: *const ::core::ffi::c_char,
    mut known_length: size_t,
) -> bool {
    return known_length != strlen(s);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        return 0 as ::core::ffi::c_int != 0;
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
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if php_zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char
    } else if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return p
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let ne: ::core::ffi::c_char = *needle
            .offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>()
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end)
    };
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const DOM_DOCUMENT_MALFORMED: xmlDocPtr = -(1 as ::core::ffi::c_int) as xmlDocPtr;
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
pub const XINCLUDE_NS: *const xmlChar = b"http://www.w3.org/2003/XInclude\0" as *const u8
    as *const ::core::ffi::c_char as *const xmlChar;
pub const XINCLUDE_OLD_NS: *const xmlChar = b"http://www.w3.org/2001/XInclude\0"
    as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
pub const XINCLUDE_NODE: *const xmlChar = b"include\0" as *const u8
    as *const ::core::ffi::c_char as *const xmlChar;
pub const LIBXML_SAVE_NOEMPTYTAG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn php_libxml_invalidate_node_list_cache_from_doc(
    mut docp: xmlDocPtr,
) {
    if php_zend_type_core::ptr_is_present(docp.is_null()) && php_zend_type_core::ptr_is_present((*docp)._private.is_null()) {
        let mut node_private: *mut php_libxml_node_ptr = (*docp)._private
            as *mut php_libxml_node_ptr;
        let mut object_private: *mut php_libxml_node_object = (*node_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present(object_private.is_null()) {
            php_libxml_invalidate_node_list_cache((*object_private).document);
        }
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
#[no_mangle]
pub unsafe extern "C" fn dom_document_doctype_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut dtdptr: xmlDtdPtr = xmlGetIntSubset(docp as *const xmlDoc);
    php_dom_create_nullable_object(dtdptr as xmlNodePtr, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_implementation_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    php_dom_create_implementation(retval, false_0 != 0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_document_element_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut root: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
    php_dom_create_nullable_object(root, retval, obj);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_encoding_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut encoding: *const ::core::ffi::c_char = (*docp).encoding
        as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(encoding.is_null()) {
        let mut _s: *const ::core::ffi::c_char = encoding;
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
pub unsafe extern "C" fn dom_document_actual_encoding_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    if !dom_globals.suppress_warnings as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error(
            E_DEPRECATED,
            b"Property DOMDocument::$actualEncoding is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return dom_document_encoding_read(obj, retval);
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_encoding_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut str: *const zend_string = ::core::ptr::null::<zend_string>();
    let mut handler: xmlCharEncodingHandlerPtr = ::core::ptr::null_mut::<
        xmlCharEncodingHandler,
    >();
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    if !(zval_get_type(newval) as ::core::ffi::c_int == IS_NULL) {
        str = (*newval).value.str_0;
        handler = xmlFindCharEncodingHandler(
            &raw const (*str).val as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(handler.is_null()) {
            xmlCharEncCloseFunc(handler as *mut xmlCharEncodingHandler);
            if php_zend_type_core::ptr_is_present((*docp).encoding.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )((*docp).encoding as *mut xmlChar as *mut ::core::ffi::c_void);
            }
            (*docp).encoding = xmlStrdup(
                &raw const (*str).val as *const ::core::ffi::c_char as *const xmlChar,
            );
            return SUCCESS;
        }
    }
    zend_value_error(
        b"Invalid document encoding\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_standalone_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    (*retval).u1.type_info = (if (*docp).standalone > 0 as ::core::ffi::c_int {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_standalone_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    (*docp).standalone = (zval_get_type(newval) as ::core::ffi::c_int == IS_TRUE)
        as ::core::ffi::c_int;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_version_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut version: *const ::core::ffi::c_char = (*docp).version
        as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(version.is_null()) {
        let mut _s: *const ::core::ffi::c_char = version;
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
pub unsafe extern "C" fn dom_document_version_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
    if php_dom_follow_spec_intern(obj) {
        if !zend_string_equals_cstr(
            str,
            b"1.0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
            && !zend_string_equals_cstr(
                str,
                b"1.1\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
        {
            zend_value_error(
                b"Invalid XML version\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    if php_zend_type_core::ptr_is_present((*docp).version.is_null()) {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*docp).version as *mut xmlChar as *mut ::core::ffi::c_void);
    }
    (*docp).version = xmlStrdup(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *const xmlChar,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_strict_error_checking_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*doc_prop).stricterror as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_strict_error_checking_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).stricterror = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_format_output_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*doc_prop).formatoutput as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_format_output_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).formatoutput = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_validate_on_parse_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*doc_prop).validateonparse as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_validate_on_parse_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).validateonparse = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_resolve_externals_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*doc_prop).resolveexternals as ::core::ffi::c_int)
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_resolve_externals_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).resolveexternals = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_preserve_whitespace_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if (*doc_prop).preservewhitespace as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_preserve_whitespace_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).preservewhitespace = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_recover_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if php_zend_type_core::value_is_nonzero((*doc_prop).recover as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_recover_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).recover = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_substitute_entities_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut doc_prop: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*obj).document,
    );
    (*retval).u1.type_info = (if (*doc_prop).substituteentities as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_substitute_entities_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*obj).document.is_null()) {
        let mut doc_prop: dom_doc_propsptr = dom_get_doc_props((*obj).document);
        (*doc_prop).substituteentities = zend_is_true(newval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_document_uri_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return FAILURE;
    }
    let mut url: *const ::core::ffi::c_char = (*docp).URL as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(url.is_null()) {
        let mut _s: *const ::core::ffi::c_char = url;
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else if php_dom_follow_spec_intern(obj) {
        let mut _s_0: *const ::core::ffi::c_char = b"about:blank\0" as *const u8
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
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_document_uri_write(
    mut obj: *mut dom_object,
    mut newval: *mut zval,
) -> zend_result {
    let mut docp: xmlDocPtr = dom_object_get_node(obj) as xmlDocPtr;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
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
    if php_zend_type_core::ptr_is_present((*docp).URL.is_null()) {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*docp).URL as *mut xmlChar as *mut ::core::ffi::c_void);
    }
    (*docp).URL = xmlStrdup(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *const xmlChar,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_config_read(
    mut obj: *mut dom_object,
    mut retval: *mut zval,
) -> zend_result {
    if !dom_globals.suppress_warnings as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error(
            E_DEPRECATED,
            b"Property DOMDocument::$config is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    (*retval).u1.type_info = IS_NULL as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createElement(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut value_len: size_t = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_71: u64;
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
                current_block_71 = 11796148217846552555;
            } else {
                current_block_71 = 5601891728916014340;
            }
        } else {
            current_block_71 = 5601891728916014340;
        }
        match current_block_71 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut name,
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
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_71 = 11796148217846552555;
                        } else {
                            current_block_71 = 14945149239039849694;
                        }
                    } else {
                        current_block_71 = 14945149239039849694;
                    }
                    match current_block_71 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut value,
                                &raw mut value_len,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if xmlValidateName(
        &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
        0 as ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(
            INVALID_CHARACTER_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut node: xmlNodePtr = xmlNewDocNode(
        docp,
        ::core::ptr::null_mut::<xmlNs>(),
        &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
        value as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_createElement(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut name,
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if xmlValidateName(
        &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
        0 as ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(INVALID_CHARACTER_ERR, true_0 != 0);
        return;
    }
    if (*docp).type_0 as ::core::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(intern)
            as *mut php_dom_libxml_ns_mapper;
        let mut lower: *mut ::core::ffi::c_char = zend_str_tolower_dup_ex(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
        );
        node = xmlNewDocRawNode(
            docp,
            php_dom_libxml_ns_mapper_ensure_html_ns(
                ns_mapper as *mut php_dom_libxml_ns_mapper,
            ),
            (if php_zend_type_core::ptr_is_present(lower.is_null()) {
                lower
            } else {
                &raw mut (*name).val as *mut ::core::ffi::c_char
            }) as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        ) as *mut xmlNode;
        _efree(lower as *mut ::core::ffi::c_void);
    } else {
        node = xmlNewDocNode(
            docp,
            ::core::ptr::null_mut::<xmlNs>(),
            &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        ) as *mut xmlNode;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createDocumentFragment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    node = xmlNewDocFragment(docp) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createTextNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut value_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
                    &raw mut value,
                    &raw mut value_len,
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    node = xmlNewDocText(docp as *const xmlDoc, value as *mut xmlChar) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createComment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut value_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut value,
        &raw mut value_len,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    node = xmlNewDocComment(docp, value as *mut xmlChar) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createCDATASection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut value_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut value,
        &raw mut value_len,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if php_dom_follow_spec_intern(intern) {
        if (*docp).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_dom_throw_error_with_message(
                NOT_SUPPORTED_ERR,
                b"This operation is not supported for HTML documents\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return;
        }
        if !zend_memnstr(
                value,
                b"]]>\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"]]>\0" as *const u8 as *const ::core::ffi::c_char),
                value.offset(value_len as isize),
            )
            .is_null()
        {
            php_dom_throw_error_with_message(
                INVALID_CHARACTER_ERR,
                b"Invalid character sequence \"]]>\" in CDATA section\0" as *const u8
                    as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return;
        }
    }
    node = xmlNewCDataBlock(docp, value as *mut xmlChar, value_len as ::core::ffi::c_int)
        as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
unsafe extern "C" fn dom_document_create_processing_instruction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut value_len: size_t = 0;
    let mut name_len: size_t = 0 as size_t;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        (if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
            b"ss\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"s|s\0" as *const u8 as *const ::core::ffi::c_char
        }),
        &raw mut name,
        &raw mut name_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if xmlValidateName(name as *mut xmlChar, 0 as ::core::ffi::c_int)
        != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(
            INVALID_CHARACTER_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if modern {
        if php_zend_type_core::ptr_is_present(value.is_null())
            && !zend_memnstr(
                    value,
                    b"?>\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"?>\0" as *const u8 as *const ::core::ffi::c_char),
                    value.offset(value_len as isize),
                )
                .is_null()
        {
            php_dom_throw_error_with_message(
                INVALID_CHARACTER_ERR,
                b"Invalid character sequence \"?>\" in processing instruction\0"
                    as *const u8 as *const ::core::ffi::c_char,
                true_0 != 0,
            );
            return;
        }
    }
    node = xmlNewDocPI(docp, name as *mut xmlChar, value as *mut xmlChar)
        as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createProcessingInstruction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_create_processing_instruction(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_createProcessingInstruction(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_create_processing_instruction(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
                if !zend_parse_arg_path_str(
                    _arg,
                    &raw mut name,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if xmlValidateName(
        &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
        0 as ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(
            INVALID_CHARACTER_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*docp).type_0 as ::core::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_nonzero(php_dom_follow_spec_intern(intern) as ::core::ffi::c_int)
    {
        let mut lower: *mut ::core::ffi::c_char = zend_str_tolower_dup_ex(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
        );
        node = xmlNewDocProp(
            docp,
            (if php_zend_type_core::ptr_is_present(lower.is_null()) {
                lower
            } else {
                &raw mut (*name).val as *mut ::core::ffi::c_char
            }) as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        _efree(lower as *mut ::core::ffi::c_void);
    } else {
        node = xmlNewDocProp(
            docp,
            &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node as xmlNodePtr, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createEntityReference(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if xmlValidateName(name as *mut xmlChar, 0 as ::core::ffi::c_int)
        != 0 as ::core::ffi::c_int
    {
        php_dom_throw_error(
            INVALID_CHARACTER_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    node = xmlNewReference(docp as *const xmlDoc, name as *mut xmlChar) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    php_dom_create_object(node, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_importNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut retnodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        dom_node_class_entry,
        &raw mut recursive,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    nodeobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*nodeobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*nodeobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*nodeobj).ptr as *mut php_libxml_node_ptr)).node;
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot import: Node Type Not Supported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*nodep).doc == docp {
        retnodep = nodep;
    } else {
        retnodep = dom_clone_node(
            ::core::ptr::null_mut::<php_dom_libxml_ns_mapper>(),
            nodep,
            docp,
            recursive,
        );
        if php_zend_type_core::ptr_is_absent(retnodep.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if (*retnodep).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*nodep).ns.is_null()) && php_zend_type_core::ptr_is_absent((*retnodep).ns.is_null())
        {
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            let mut root: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
            nsptr = xmlSearchNsByHref(docp, root, (*(*nodep).ns).href);
            if php_zend_type_core::ptr_is_absent(nsptr.is_null()) || php_zend_type_core::ptr_is_absent((*nsptr).prefix.is_null()) {
                let mut errorcode: ::core::ffi::c_int = 0;
                nsptr = dom_get_ns(
                    root,
                    (*(*nodep).ns).href as *mut ::core::ffi::c_char,
                    &raw mut errorcode,
                    (*(*nodep).ns).prefix as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(nsptr.is_null()) && php_zend_type_core::ptr_is_absent(root.is_null()) {
                    php_libxml_set_old_ns(docp, nsptr);
                }
            }
            (*retnodep).ns = nsptr as *mut xmlNs;
        }
    }
    php_dom_create_object(retnodep, return_value, intern);
}
unsafe extern "C" fn dom_modern_document_import_node(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node_ce: *mut zend_class_entry,
) {
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut retnodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        node_ce,
        &raw mut recursive,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    nodeobj = php_dom_obj_from_obj((*node).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*nodeobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*nodeobj).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*nodeobj).ptr as *mut php_libxml_node_ptr)).node;
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_dom_throw_error(NOT_SUPPORTED_ERR, true_0 != 0);
        return;
    }
    if (*nodep).doc == docp {
        retnodep = nodep;
    } else {
        retnodep = dom_clone_node(
            php_dom_get_ns_mapper(intern) as *mut php_dom_libxml_ns_mapper,
            nodep,
            docp,
            recursive,
        );
        if php_zend_type_core::ptr_is_absent(retnodep.is_null()) {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return;
        }
    }
    php_dom_create_object(retnodep, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_importNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_modern_document_import_node(
        execute_data,
        return_value,
        dom_modern_node_class_entry,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_importLegacyNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_modern_document_import_node(execute_data, return_value, dom_node_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createElementNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut value_len: size_t = 0 as size_t;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut errorcode: ::core::ffi::c_int = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S!S|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut name,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    let mut localname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    errorcode = dom_check_qname(
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        &raw mut localname,
        &raw mut prefix,
        (if php_zend_type_core::ptr_is_present(uri.is_null()) { (*uri).len } else { 0 as size_t }) as ::core::ffi::c_int,
        (*name).len as ::core::ffi::c_int,
    );
    if errorcode == 0 as ::core::ffi::c_int {
        if xmlValidateName(localname as *mut xmlChar, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            nodep = xmlNewDocNode(
                docp,
                ::core::ptr::null_mut::<xmlNs>(),
                localname as *mut xmlChar,
                value as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
                return;
            }
            if php_zend_type_core::ptr_is_present(uri.is_null()) {
                let mut nsptr: xmlNsPtr = xmlSearchNsByHref(
                    (*nodep).doc as xmlDocPtr,
                    nodep,
                    &raw mut (*uri).val as *mut ::core::ffi::c_char as *mut xmlChar,
                );
                if php_zend_type_core::ptr_is_absent(nsptr.is_null()) {
                    nsptr = dom_get_ns(
                        nodep,
                        &raw mut (*uri).val as *mut ::core::ffi::c_char,
                        &raw mut errorcode,
                        prefix,
                    );
                }
                (*nodep).ns = nsptr as *mut xmlNs;
            }
        } else {
            errorcode = INVALID_CHARACTER_ERR as ::core::ffi::c_int;
        }
    }
    xmlFree.expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    if errorcode != 0 as ::core::ffi::c_int {
        xmlFreeNode(nodep);
        php_dom_throw_error(
            errorcode as dom_exception_code,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_dom_create_object(nodep, return_value, intern);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_createElementNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_70: u64;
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
                current_block_70 = 5873035170358615968;
            } else {
                current_block_70 = 26972500619410423;
            }
        } else {
            current_block_70 = 26972500619410423;
        }
        match current_block_70 {
            5873035170358615968 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut uri,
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
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_70 = 5873035170358615968;
                        } else {
                            current_block_70 = 16738040538446813684;
                        }
                    } else {
                        current_block_70 = 16738040538446813684;
                    }
                    match current_block_70 {
                        5873035170358615968 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut name,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut errorcode: ::core::ffi::c_int = dom_validate_and_extract(
        uri,
        name,
        &raw mut localname,
        &raw mut prefix,
    );
    if errorcode == 0 as ::core::ffi::c_int {
        let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(intern)
            as *mut php_dom_libxml_ns_mapper;
        let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
            ns_mapper as *mut php_dom_libxml_ns_mapper,
            prefix,
            xmlStrlen(prefix) as size_t,
            uri,
        );
        let mut interned_localname: *const xmlChar = xmlDictLookup(
            (*docp).dict as xmlDictPtr,
            localname,
            -(1 as ::core::ffi::c_int),
        );
        let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        if php_zend_type_core::ptr_is_absent(interned_localname.is_null()) {
            nodep = xmlNewDocNodeEatName(
                docp,
                ns,
                localname,
                ::core::ptr::null::<xmlChar>(),
            );
        } else {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(localname as *mut ::core::ffi::c_void);
            nodep = xmlNewDocNodeEatName(
                docp,
                ns,
                interned_localname as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
        }
        if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        } else {
            php_dom_create_object(nodep, return_value, intern);
        }
    } else {
        php_dom_throw_error(
            errorcode as dom_exception_code,
            dom_get_strict_error((*intern).document),
        );
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_createAttributeNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut root: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut uri: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut errorcode: ::core::ffi::c_int = 0;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S!S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut uri,
        &raw mut name,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    root = xmlDocGetRootElement(docp as *const xmlDoc);
    if php_zend_type_core::ptr_is_present(root.is_null()) || php_zend_type_core::value_is_nonzero(php_dom_follow_spec_intern(intern) as ::core::ffi::c_int) {
        errorcode = dom_validate_and_extract(
            uri,
            name,
            &raw mut localname,
            &raw mut prefix,
        );
        if (errorcode != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if !php_dom_follow_spec_intern(intern) {
                errorcode = NAMESPACE_ERR as ::core::ffi::c_int;
            }
        } else {
            nodep = xmlNewDocProp(docp, localname, ::core::ptr::null::<xmlChar>())
                as xmlNodePtr;
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
                return;
            }
            if php_zend_type_core::ptr_is_present(uri.is_null()) && php_zend_type_core::value_is_positive((*uri).len) {
                if php_dom_follow_spec_intern(intern) {
                    let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(
                        intern,
                    ) as *mut php_dom_libxml_ns_mapper;
                    nsptr = php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
                        ns_mapper as *mut php_dom_libxml_ns_mapper,
                        prefix,
                        xmlStrlen(prefix) as size_t,
                        uri,
                    );
                } else {
                    nsptr = xmlSearchNsByHref(
                        docp,
                        root,
                        &raw mut (*uri).val as *mut ::core::ffi::c_char as *mut xmlChar,
                    );
                    if zend_string_equals_cstr(
                        name,
                        b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int != 0
                        || xmlStrEqual(
                            prefix,
                            b"xml\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0
                    {
                        if php_zend_type_core::ptr_is_absent(nsptr.is_null()) {
                            nsptr = xmlNewNs(
                                ::core::ptr::null_mut::<xmlNode>(),
                                &raw mut (*uri).val as *mut ::core::ffi::c_char
                                    as *mut xmlChar,
                                prefix,
                            );
                            php_libxml_set_old_ns(docp, nsptr);
                        }
                    } else if php_zend_type_core::ptr_is_absent(nsptr.is_null()) || php_zend_type_core::ptr_is_absent((*nsptr).prefix.is_null()) {
                        nsptr = dom_get_ns_unchecked(
                            root,
                            &raw mut (*uri).val as *mut ::core::ffi::c_char,
                            (if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                                prefix as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_char
                            } else {
                                b"default\0" as *const u8 as *const ::core::ffi::c_char
                            }) as *mut ::core::ffi::c_char,
                        );
                        if php_zend_type_core::ptr_is_absent(nsptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            errorcode = NAMESPACE_ERR as ::core::ffi::c_int;
                        }
                    }
                }
                (*nodep).ns = nsptr as *mut xmlNs;
            }
        }
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
        xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
        if errorcode != 0 as ::core::ffi::c_int {
            xmlFreeProp(nodep as xmlAttrPtr);
            php_dom_throw_error(
                errorcode as dom_exception_code,
                dom_get_strict_error((*intern).document),
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        php_dom_create_object(nodep, return_value, intern);
        return;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Document Missing Root Element\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_getElementById(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut idname_len: size_t = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut idname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut idname,
                    &raw mut idname_len,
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
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    if !dom_is_document_cache_modified_since_parsing((*intern).document) {
        let mut attrp: *const xmlAttr = xmlGetID(docp, idname as *mut xmlChar)
            as *const xmlAttr;
        if php_zend_type_core::ptr_is_present(attrp.is_null()) && php_zend_type_core::ptr_is_present((*attrp).parent.is_null()) {
            php_dom_create_object((*attrp).parent as xmlNodePtr, return_value, intern);
        }
    } else {
        let mut base: *const xmlNode = docp as *const xmlNode;
        let mut node: *const xmlNode = (*base).children;
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut attr: *const xmlAttr = (*node).properties;
                while php_zend_type_core::ptr_is_present(attr.is_null()) {
                    if (*attr).atype as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_ID as ::core::ffi::c_int as ::core::ffi::c_uint
                        && dom_compare_value(attr, idname as *mut xmlChar)
                            as ::core::ffi::c_int != 0
                    {
                        php_dom_create_object(node as xmlNodePtr, return_value, intern);
                        return;
                    }
                    attr = (*attr).next;
                }
            }
            node = php_dom_next_in_tree_order(node, base) as *const xmlNode;
        }
    };
}
unsafe extern "C" fn php_dom_transfer_document_ref_single_node(
    mut node: xmlNodePtr,
    mut new_document: *mut php_libxml_ref_obj,
) {
    let mut iteration_object_ptr: *mut php_libxml_node_ptr = (*node)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_present(iteration_object_ptr.is_null()) {
        let mut iteration_object: *mut php_libxml_node_object = (*iteration_object_ptr)
            ._private as *mut php_libxml_node_object;
        (*new_document).refcount = (*new_document).refcount.wrapping_add(1);
        php_libxml_decrement_doc_ref(iteration_object);
        (*iteration_object).document = new_document;
    }
}
unsafe extern "C" fn php_dom_transfer_document_ref_single_aux(
    mut node: xmlNodePtr,
    mut new_document: *mut php_libxml_ref_obj,
) {
    php_dom_transfer_document_ref_single_node(node, new_document);
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            php_dom_transfer_document_ref_single_node(attr as xmlNodePtr, new_document);
            let mut child: xmlNodePtr = (*attr).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(child.is_null()) {
                php_dom_transfer_document_ref_single_node(child, new_document);
                child = (*child).next as xmlNodePtr;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
}
unsafe extern "C" fn php_dom_transfer_document_ref(
    mut node: xmlNodePtr,
    mut new_document: *mut php_libxml_ref_obj,
) {
    let mut base: xmlNodePtr = node;
    php_dom_transfer_document_ref_single_aux(base, new_document);
    node = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        php_dom_transfer_document_ref_single_aux(node, new_document);
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
}
unsafe extern "C" fn libxml_copy_dicted_string(
    mut src_dict: xmlDictPtr,
    mut dst_dict: xmlDictPtr,
    mut str: *mut xmlChar,
) -> *mut xmlChar {
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<xmlChar>();
    }
    if xmlDictOwns(src_dict, str) == 1 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_absent(dst_dict.is_null()) {
            return xmlStrdup(str);
        }
        return xmlDictLookup(dst_dict, str, -(1 as ::core::ffi::c_int)) as *mut xmlChar;
    }
    return str;
}
unsafe extern "C" fn libxml_fixup_name_and_content(
    mut src_doc: xmlDocPtr,
    mut dst_doc: xmlDocPtr,
    mut node: xmlNodePtr,
) {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*node).children = ::core::ptr::null_mut::<_xmlNode>();
    }
    if php_zend_type_core::ptr_is_present(src_doc.is_null()) && php_zend_type_core::ptr_is_present((*src_doc).dict.is_null()) {
        (*node).name = libxml_copy_dicted_string(
            (*src_doc).dict as xmlDictPtr,
            (*dst_doc).dict as xmlDictPtr,
            (*node).name as *mut xmlChar,
        );
        (*node).content = libxml_copy_dicted_string(
            (*src_doc).dict as xmlDictPtr,
            ::core::ptr::null_mut::<xmlDict>(),
            (*node).content,
        );
    }
}
unsafe extern "C" fn libxml_fixup_name_and_content_outer(
    mut src_doc: xmlDocPtr,
    mut dst_doc: xmlDocPtr,
    mut node: xmlNodePtr,
) {
    libxml_fixup_name_and_content(src_doc, dst_doc, node);
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            libxml_fixup_name_and_content(src_doc, dst_doc, attr as xmlNodePtr);
            let mut attr_child: xmlNodePtr = (*attr).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(attr_child.is_null()) {
                libxml_fixup_name_and_content(src_doc, dst_doc, attr_child);
                attr_child = (*attr_child).next as xmlNodePtr;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            libxml_fixup_name_and_content_outer(src_doc, dst_doc, child);
            child = (*child).next as xmlNodePtr;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_adopt_node(
    mut nodep: xmlNodePtr,
    mut dom_object_new_document: *mut dom_object,
    mut new_document: xmlDocPtr,
) -> bool {
    let mut old_doc: xmlDocPtr = (*nodep).doc as xmlDocPtr;
    php_libxml_invalidate_node_list_cache_from_doc(old_doc);
    if old_doc != new_document {
        php_libxml_invalidate_node_list_cache((*dom_object_new_document).document);
        if php_dom_follow_spec_intern(dom_object_new_document) {
            xmlUnlinkNode(nodep);
            xmlSetTreeDoc(nodep, new_document);
            let mut ns_mapper: *mut php_dom_libxml_ns_mapper = php_dom_get_ns_mapper(
                dom_object_new_document,
            ) as *mut php_dom_libxml_ns_mapper;
            if (*nodep).type_0 as ::core::ffi::c_uint
                == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut child: xmlNodePtr = (*nodep).children as xmlNodePtr;
                while php_zend_type_core::ptr_is_present(child.is_null()) {
                    php_dom_libxml_reconcile_modern(
                        ns_mapper as *mut php_dom_libxml_ns_mapper,
                        child,
                    );
                    child = (*child).next as xmlNodePtr;
                }
            } else {
                php_dom_libxml_reconcile_modern(
                    ns_mapper as *mut php_dom_libxml_ns_mapper,
                    nodep,
                );
            }
        } else {
            let mut ret: ::core::ffi::c_int = xmlDOMWrapAdoptNode(
                ::core::ptr::null_mut::<xmlDOMWrapCtxt>(),
                old_doc,
                nodep,
                new_document,
                ::core::ptr::null_mut::<xmlNode>(),
                0 as ::core::ffi::c_int,
            );
            if (ret != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return false_0 != 0;
            }
        }
        libxml_fixup_name_and_content_outer(old_doc, new_document, nodep);
        php_dom_transfer_document_ref(nodep, (*dom_object_new_document).document);
    } else {
        xmlUnlinkNode(nodep);
    }
    return true_0 != 0;
}
unsafe extern "C" fn dom_document_adopt_node(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut node_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node_zval,
        dom_get_node_ce(modern),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut dom_object_nodep: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    dom_object_nodep = php_dom_obj_from_obj((*node_zval).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*dom_object_nodep).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*dom_object_nodep).std.ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*dom_object_nodep).ptr as *mut php_libxml_node_ptr)).node;
    if ((*nodep).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_TYPE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_NOTATION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_dom_throw_error(
            NOT_SUPPORTED_ERR,
            dom_get_strict_error((*dom_object_nodep).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut new_document: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut dom_object_new_document: *mut dom_object = ::core::ptr::null_mut::<
        dom_object,
    >();
    let mut new_document_zval: *mut zval = &raw mut (*execute_data).This;
    dom_object_new_document = php_dom_obj_from_obj(
        (*new_document_zval).value.obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*dom_object_new_document).ptr.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*dom_object_new_document).std.ce).name).val
                as *mut ::core::ffi::c_char,
        );
        return;
    }
    new_document = (*((*dom_object_new_document).ptr as *mut php_libxml_node_ptr)).node
        as xmlDocPtr;
    if !php_dom_adopt_node(nodep, dom_object_new_document, new_document) {
        if modern {
            php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
            return;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = &raw mut (*dom_object_nodep).std;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_adoptNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_adopt_node(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_adoptNode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_adopt_node(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_normalizeDocument(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    id = &raw mut (*execute_data).This;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr;
    php_dom_normalize_legacy(docp as xmlNodePtr);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut olddoc: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut version: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut encoding_len: size_t = 0 as size_t;
    let mut version_len: size_t = 0 as size_t;
    let mut refcount: ::core::ffi::c_uint = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut version,
        &raw mut version_len,
        &raw mut encoding,
        &raw mut encoding_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    docp = xmlNewDoc(version as *mut xmlChar) as *mut xmlDoc;
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    if php_zend_type_core::value_is_positive(encoding_len) {
        (*docp).encoding = xmlStrdup(encoding as *const xmlChar);
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    olddoc = dom_object_get_node(intern) as xmlDocPtr as *mut xmlDoc;
    if php_zend_type_core::ptr_is_present(olddoc.is_null()) {
        php_libxml_decrement_node_ptr(intern as *mut php_libxml_node_object);
        refcount = php_libxml_decrement_doc_ref(intern as *mut php_libxml_node_object);
        if refcount != 0 as ::core::ffi::c_uint {
            (*olddoc)._private = NULL_0;
        }
    }
    (*intern).document = ::core::ptr::null_mut::<php_libxml_ref_obj>();
    php_libxml_increment_doc_ref(
        intern as *mut php_libxml_node_object,
        docp as xmlDocPtr,
    );
    php_libxml_increment_node_ptr(
        intern as *mut php_libxml_node_object,
        docp as xmlNodePtr,
        intern as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_get_valid_file_path(
    mut source: *const ::core::ffi::c_char,
    mut resolved_path: *mut ::core::ffi::c_char,
    mut resolved_path_len: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut uri: *mut xmlURI = ::core::ptr::null_mut::<xmlURI>();
    let mut escsource: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut file_dest: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut isFileUri: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    uri = xmlCreateURI() as *mut xmlURI;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    escsource = xmlURIEscapeStr(
        source as *mut xmlChar,
        b":\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
    );
    xmlParseURIReference(uri as xmlURIPtr, escsource as *mut ::core::ffi::c_char);
    xmlFree.expect("non-null function pointer")(escsource as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present((*uri).scheme.is_null()) {
        if strncasecmp(
            source,
            b"file:///\0" as *const u8 as *const ::core::ffi::c_char,
            8 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            isFileUri = 1 as ::core::ffi::c_int;
            source = source.offset(7 as ::core::ffi::c_int as isize);
        } else if strncasecmp(
            source,
            b"file://localhost/\0" as *const u8 as *const ::core::ffi::c_char,
            17 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            isFileUri = 1 as ::core::ffi::c_int;
            source = source.offset(16 as ::core::ffi::c_int as isize);
        }
    }
    file_dest = source;
    if php_zend_type_core::ptr_is_absent((*uri).scheme.is_null()) || php_zend_type_core::value_is_nonzero(isFileUri) {
        if tsrm_realpath(source, resolved_path).is_null()
            && expand_filepath(source, resolved_path).is_null()
        {
            xmlFreeURI(uri as xmlURIPtr);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        file_dest = resolved_path;
    }
    xmlFreeURI(uri as xmlURIPtr);
    return file_dest;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_parser(
    mut id: *mut zval,
    mut mode: dom_load_mode,
    mut source: *const ::core::ffi::c_char,
    mut source_len: size_t,
    mut options: size_t,
    mut encoding: xmlCharEncodingHandlerPtr,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut ctxt: xmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    let mut validate: ::core::ffi::c_int = 0;
    let mut recover: ::core::ffi::c_int = 0;
    let mut resolve_externals: ::core::ffi::c_int = 0;
    let mut keep_blanks: ::core::ffi::c_int = 0;
    let mut substitute_ent: ::core::ffi::c_int = 0;
    let mut resolved_path_len: ::core::ffi::c_int = 0;
    let mut old_error_reporting: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut resolved_path: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut doc_props: *const libxml_doc_props = ::core::ptr::null::<libxml_doc_props>();
    if php_zend_type_core::ptr_is_absent(id.is_null()) {
        doc_props = dom_get_doc_props_read_only(
            ::core::ptr::null::<php_libxml_ref_obj>(),
        );
    } else {
        let mut intern: *mut dom_object = php_dom_obj_from_obj(
            (*id).value.obj as *mut zend_object,
        );
        let mut document: *mut php_libxml_ref_obj = (*intern).document;
        doc_props = dom_get_doc_props_read_only(document);
    }
    validate = (*doc_props).validateonparse as ::core::ffi::c_int;
    resolve_externals = (*doc_props).resolveexternals as ::core::ffi::c_int;
    keep_blanks = (*doc_props).preservewhitespace as ::core::ffi::c_int;
    substitute_ent = (*doc_props).substituteentities as ::core::ffi::c_int;
    recover = (php_zend_type_core::value_is_nonzero((*doc_props).recover as ::core::ffi::c_int)
        || options & XML_PARSE_RECOVER as ::core::ffi::c_int as size_t
            == XML_PARSE_RECOVER as ::core::ffi::c_int as size_t) as ::core::ffi::c_int;
    xmlInitParser();
    if mode as ::core::ffi::c_uint
        == DOM_LOAD_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if zend_char_has_nul_byte(source, source_len) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must not contain any null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<xmlDoc>();
        }
        let mut file_dest: *const ::core::ffi::c_char = dom_get_valid_file_path(
            source,
            &raw mut resolved_path as *mut ::core::ffi::c_char,
            MAXPATHLEN,
        );
        if php_zend_type_core::ptr_is_present(file_dest.is_null()) {
            ctxt = xmlCreateFileParserCtxt(file_dest);
        }
    } else {
        ctxt = xmlCreateMemoryParserCtxt(source, source_len as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_absent(ctxt.is_null()) {
        return ::core::ptr::null_mut::<xmlDoc>();
    }
    if php_zend_type_core::ptr_is_present(encoding.is_null()) {
        xmlSwitchToEncoding(ctxt, encoding);
    }
    if mode as ::core::ffi::c_uint
        != DOM_LOAD_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        directory = getcwd(
            &raw mut resolved_path as *mut ::core::ffi::c_char,
            4096 as size_t,
        );
        if php_zend_type_core::ptr_is_present(directory.is_null()) {
            if php_zend_type_core::ptr_is_present((*ctxt).directory.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )((*ctxt).directory as *mut ::core::ffi::c_void);
            }
            resolved_path_len = strlen(
                &raw mut resolved_path as *mut ::core::ffi::c_char,
            ) as ::core::ffi::c_int;
            if resolved_path[(resolved_path_len - 1 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int != DEFAULT_SLASH
            {
                resolved_path[resolved_path_len as usize] = DEFAULT_SLASH
                    as ::core::ffi::c_char;
                resolved_path_len += 1;
                resolved_path[resolved_path_len as usize] = '\0' as i32
                    as ::core::ffi::c_char;
            }
            (*ctxt).directory = xmlCanonicPath(
                &raw mut resolved_path as *mut ::core::ffi::c_char as *const xmlChar,
            ) as *mut ::core::ffi::c_char;
        }
    }
    (*ctxt).vctxt.error = Some(
        php_libxml_ctx_error
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as xmlValidityErrorFunc;
    (*ctxt).vctxt.warning = Some(
        php_libxml_ctx_warning
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as xmlValidityWarningFunc;
    if php_zend_type_core::ptr_is_present((*ctxt).sax.is_null()) {
        (*(*ctxt).sax).error = Some(
            php_libxml_ctx_error
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ) as errorSAXFunc;
        (*(*ctxt).sax).warning = Some(
            php_libxml_ctx_warning
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ) as warningSAXFunc;
    }
    if php_zend_type_core::value_is_nonzero(validate) && options & XML_PARSE_DTDVALID as ::core::ffi::c_int as size_t == 0
    {
        options |= XML_PARSE_DTDVALID as ::core::ffi::c_int as size_t;
    }
    if php_zend_type_core::value_is_nonzero(resolve_externals)
        && options & XML_PARSE_DTDATTR as ::core::ffi::c_int as size_t == 0
    {
        options |= XML_PARSE_DTDATTR as ::core::ffi::c_int as size_t;
    }
    if php_zend_type_core::value_is_nonzero(substitute_ent)
        && options & XML_PARSE_NOENT as ::core::ffi::c_int as size_t == 0
    {
        options |= XML_PARSE_NOENT as ::core::ffi::c_int as size_t;
    }
    if keep_blanks == 0 as ::core::ffi::c_int
        && options & XML_PARSE_NOBLANKS as ::core::ffi::c_int as size_t == 0
    {
        options |= XML_PARSE_NOBLANKS as ::core::ffi::c_int as size_t;
    }
    if php_zend_type_core::value_is_nonzero(recover) {
        options |= XML_PARSE_RECOVER as ::core::ffi::c_int as size_t;
    }
    php_libxml_sanitize_parse_ctxt_options(ctxt);
    xmlCtxtUseOptions(ctxt, options as ::core::ffi::c_int);
    if php_zend_type_core::value_is_nonzero(recover) {
        old_error_reporting = executor_globals.error_reporting;
        executor_globals.error_reporting = old_error_reporting | E_WARNING;
    }
    xmlParseDocument(ctxt);
    if php_zend_type_core::value_is_nonzero((*ctxt).wellFormed) || php_zend_type_core::value_is_nonzero(recover) {
        ret = (*ctxt).myDoc;
        if php_zend_type_core::value_is_nonzero(recover) {
            executor_globals.error_reporting = old_error_reporting;
        }
        if php_zend_type_core::ptr_is_present(ret.is_null()) && php_zend_type_core::ptr_is_absent((*ret).URL.is_null()) && php_zend_type_core::ptr_is_present((*ctxt).directory.is_null()) {
            (*ret).URL = xmlStrdup((*ctxt).directory as *mut xmlChar);
        }
    } else {
        ret = DOM_DOCUMENT_MALFORMED;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = ::core::ptr::null_mut::<xmlDoc>();
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
unsafe extern "C" fn php_dom_finish_loading_document(
    mut this: *mut zval,
    mut return_value: *mut zval,
    mut newdoc: xmlDocPtr,
) {
    if php_zend_type_core::ptr_is_absent(newdoc.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut intern: *mut dom_object = php_dom_obj_from_obj(
        (*this).value.obj as *mut zend_object,
    );
    let mut old_modification_nr: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_present(intern.is_null()) {
        let mut class_type: php_libxml_class_type = PHP_LIBXML_CLASS_LEGACY;
        let mut docp: xmlDocPtr = dom_object_get_node(intern) as xmlDocPtr;
        let mut doc_prop: dom_doc_propsptr = ::core::ptr::null_mut::<libxml_doc_props>();
        if php_zend_type_core::ptr_is_present(docp.is_null()) {
            let mut doc_ptr: *const php_libxml_ref_obj = (*intern).document;
            class_type = (*doc_ptr).class_type();
            old_modification_nr = (*doc_ptr).cache_tag.modification_nr;
            php_libxml_decrement_node_ptr(intern as *mut php_libxml_node_object);
            doc_prop = (*(*intern).document).doc_props as dom_doc_propsptr;
            (*(*intern).document).doc_props = ::core::ptr::null_mut::<
                libxml_doc_props,
            >();
            let mut refcount: ::core::ffi::c_uint = php_libxml_decrement_doc_ref(
                intern as *mut php_libxml_node_object,
            );
            if refcount != 0 as ::core::ffi::c_uint {
                (*docp)._private = NULL_0;
            }
        }
        (*intern).document = ::core::ptr::null_mut::<php_libxml_ref_obj>();
        php_libxml_increment_doc_ref(intern as *mut php_libxml_node_object, newdoc);
        (*(*intern).document).doc_props = doc_prop as *mut libxml_doc_props;
        (*(*intern).document).set_class_type(class_type as php_libxml_class_type);
    }
    php_libxml_increment_node_ptr(
        intern as *mut php_libxml_node_object,
        newdoc as xmlNodePtr,
        intern as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::value_is_nonzero(old_modification_nr) {
        (*(*intern).document).cache_tag.modification_nr = old_modification_nr;
        php_libxml_invalidate_node_list_cache((*intern).document);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn dom_parse_document(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut source_len: size_t = 0;
    let mut options: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut source,
        &raw mut source_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(source_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if (source_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Input string is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if ((options > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (options
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid options\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut newdoc: xmlDocPtr = dom_document_parser(
        &raw mut (*execute_data).This,
        mode as dom_load_mode,
        source,
        source_len,
        options as size_t,
        ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
    );
    if newdoc == DOM_DOCUMENT_MALFORMED {
        newdoc = ::core::ptr::null_mut::<xmlDoc>();
    }
    php_dom_finish_loading_document(&raw mut (*execute_data).This, return_value, newdoc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_load(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_parse_document(execute_data, return_value, DOM_LOAD_FILE as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_loadXML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_parse_document(
        execute_data,
        return_value,
        DOM_LOAD_STRING as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_save(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut file_len: size_t = 0 as size_t;
    let mut saveempty: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut options: zend_long = 0 as zend_long;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file,
        &raw mut file_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(file_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut doc_props: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*intern).document,
    );
    let mut format: bool = (*doc_props).formatoutput;
    if php_zend_type_core::flags_any_set(options, LIBXML_SAVE_NOEMPTYTAG as zend_long) {
        saveempty = *__xmlSaveNoEmptyTags();
        *__xmlSaveNoEmptyTags() = 1 as ::core::ffi::c_int;
    }
    let mut bytes: zend_long = (*(*(*intern).document).handlers)
        .dump_doc_to_file
        .expect(
            "non-null function pointer",
        )(
        file,
        docp as xmlDocPtr,
        format,
        (*docp).encoding as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::flags_any_set(options, LIBXML_SAVE_NOEMPTYTAG as zend_long) {
        *__xmlSaveNoEmptyTags() = saveempty;
    }
    if bytes == -(1 as ::core::ffi::c_int) as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = bytes;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn dom_document_save_xml(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut node_ce: *mut zend_class_entry,
) {
    let mut nodep: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut old_xml_save_no_empty_tags: ::core::ffi::c_int = 0;
    let mut options: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|O!l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nodep,
        node_ce,
        &raw mut options,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut doc_props: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*intern).document,
    );
    let mut format: bool = (*doc_props).formatoutput;
    let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        nodeobj = php_dom_obj_from_obj((*nodep).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*nodeobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*nodeobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        node = (*((*nodeobj).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
        if (*node).doc != docp {
            php_dom_throw_error(
                WRONG_DOCUMENT_ERR,
                dom_get_strict_error((*intern).document),
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        old_xml_save_no_empty_tags = *__xmlSaveNoEmptyTags();
        *__xmlSaveNoEmptyTags() = if php_zend_type_core::flags_any_set(options, LIBXML_SAVE_NOEMPTYTAG as zend_long) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        res = (*(*(*intern).document).handlers)
            .dump_node_to_str
            .expect(
                "non-null function pointer",
            )(
            docp as xmlDocPtr,
            node as xmlNodePtr,
            format,
            (*docp).encoding as *const ::core::ffi::c_char,
        );
        *__xmlSaveNoEmptyTags() = old_xml_save_no_empty_tags;
    } else {
        let mut converted_options: ::core::ffi::c_int = XML_SAVE_AS_XML
            as ::core::ffi::c_int;
        if options & XML_SAVE_NO_DECL as ::core::ffi::c_int as zend_long != 0 {
            converted_options |= XML_SAVE_NO_DECL as ::core::ffi::c_int;
        }
        if format {
            converted_options |= XML_SAVE_FORMAT as ::core::ffi::c_int;
        }
        old_xml_save_no_empty_tags = *__xmlSaveNoEmptyTags();
        *__xmlSaveNoEmptyTags() = if php_zend_type_core::flags_any_set(options, LIBXML_SAVE_NOEMPTYTAG as zend_long) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        res = (*(*(*intern).document).handlers)
            .dump_doc_to_str
            .expect(
                "non-null function pointer",
            )(
            docp as xmlDocPtr,
            converted_options,
            (*docp).encoding as *const ::core::ffi::c_char,
        );
        *__xmlSaveNoEmptyTags() = old_xml_save_no_empty_tags;
    }
    if php_zend_type_core::ptr_is_absent(res.is_null()) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not save document\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = res;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_saveXML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_save_xml(execute_data, return_value, dom_node_class_entry);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_XMLDocument_saveXml(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_save_xml(execute_data, return_value, dom_modern_node_class_entry);
}
unsafe extern "C" fn dom_xinclude_strip_references_for_attributes(
    mut basep: xmlNodePtr,
) {
    let mut prop: xmlAttrPtr = (*basep).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(prop.is_null()) {
        php_libxml_node_free_resource(prop as xmlNodePtr);
        let mut child: xmlNodePtr = (*prop).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            php_libxml_node_free_resource(child);
            child = (*child).next as xmlNodePtr;
        }
        prop = (*prop).next as xmlAttrPtr;
    }
}
unsafe extern "C" fn dom_xinclude_strip_references(mut basep: xmlNodePtr) {
    php_libxml_node_free_resource(basep);
    dom_xinclude_strip_references_for_attributes(basep);
    let mut current: xmlNodePtr = (*basep).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(current.is_null()) {
        php_libxml_node_free_resource(current);
        if (*current).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            dom_xinclude_strip_references_for_attributes(current);
        }
        current = php_dom_next_in_tree_order(
            current as *const xmlNode,
            basep as *const xmlNode,
        );
    }
}
unsafe extern "C" fn dom_xinclude_strip_fallback_references(mut basep: *const xmlNode) {
    let mut current: xmlNodePtr = (*basep).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(current.is_null()) {
        if (*current).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*current).ns.is_null())
            && xmlStrEqual((*current).name, XINCLUDE_NODE) != 0
            && (xmlStrEqual((*(*current).ns).href, XINCLUDE_NS) != 0
                || xmlStrEqual((*(*current).ns).href, XINCLUDE_OLD_NS) != 0)
        {
            dom_xinclude_strip_references(current);
        }
        current = php_dom_next_in_tree_order(current as *const xmlNode, basep);
    }
}
unsafe extern "C" fn dom_perform_xinclude(
    mut docp: xmlDocPtr,
    mut intern: *mut dom_object,
    mut flags: zend_long,
) -> ::core::ffi::c_int {
    dom_xinclude_strip_fallback_references(docp as *const xmlNode);
    flags |= XML_PARSE_NOXINCNODE as ::core::ffi::c_int as zend_long;
    let mut xml_old_loadsubset_xinclude: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_xinclude: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_xinclude: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_xinclude: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_xinclude: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_xinclude: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    let mut err: ::core::ffi::c_int = xmlXIncludeProcessFlags(
        docp,
        flags as ::core::ffi::c_int,
    );
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_xinclude;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_xinclude;
    xmlPedanticParserDefault(xml_old_pedantic_xinclude);
    xmlSubstituteEntitiesDefault(xml_old_substitute_xinclude);
    xmlLineNumbersDefault(xml_old_linenrs_xinclude);
    xmlKeepBlanksDefault(xml_old_blanks_xinclude);
    php_libxml_invalidate_node_list_cache((*intern).document);
    return err;
}
unsafe extern "C" fn dom_validate_ns_guard_begin(
    mut guard: *mut dom_validate_ns_guard,
    mut docp: xmlDocPtr,
) {
    (*guard).active = php_dom_follow_spec_node(docp as *const xmlNode);
    if (*guard).active {
        _zend_hash_init(
            &raw mut (*guard).links,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        let mut root_element: xmlNodePtr = xmlDocGetRootElement(docp as *const xmlDoc);
        if php_zend_type_core::ptr_is_present(root_element.is_null()) {
            dom_relink_ns_decls(&raw mut (*guard).links, root_element);
        }
    }
}
unsafe extern "C" fn dom_validate_ns_guard_end(mut guard: *mut dom_validate_ns_guard) {
    if (*guard).active {
        dom_unlink_ns_decls(&raw mut (*guard).links);
        zend_hash_destroy(&raw mut (*guard).links);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_xinclude(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut flags: zend_long = 0 as zend_long;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ((flags > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (flags
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid flags\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut err: ::core::ffi::c_int = dom_perform_xinclude(
        docp as xmlDocPtr,
        intern,
        flags,
    );
    if php_zend_type_core::value_is_nonzero(err) {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = err as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_XMLDocument_xinclude(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut flags: zend_long = 0 as zend_long;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ((flags > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (flags
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too large\0" as *const u8 as *const ::core::ffi::c_char,
        );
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut err: ::core::ffi::c_int = dom_perform_xinclude(
        docp as xmlDocPtr,
        intern,
        flags,
    );
    if err < 0 as ::core::ffi::c_int {
        php_dom_throw_error(INVALID_MODIFICATION_ERR, true_0 != 0);
    } else {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = err as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_validate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut cvp: *mut xmlValidCtxt = ::core::ptr::null_mut::<xmlValidCtxt>();
    id = &raw mut (*execute_data).This;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut xml_old_loadsubset_validate: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_validate: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_validate: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_validate: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_validate: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_validate: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    cvp = xmlNewValidCtxt() as *mut xmlValidCtxt;
    (*cvp).userData = NULL_0;
    (*cvp).error = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
        >,
        xmlValidityErrorFunc,
    >(
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
    );
    (*cvp).warning = ::core::mem::transmute::<
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
        >,
        xmlValidityErrorFunc,
    >(
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
    ) as xmlValidityWarningFunc;
    let mut guard: dom_validate_ns_guard = dom_validate_ns_guard {
        links: _zend_array {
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
        },
        active: false,
    };
    dom_validate_ns_guard_begin(&raw mut guard, docp as xmlDocPtr);
    let mut dtd_valid: ::core::ffi::c_int = xmlValidateDocument(
        cvp as xmlValidCtxtPtr,
        docp as xmlDocPtr,
    );
    dom_validate_ns_guard_end(&raw mut guard);
    if php_zend_type_core::value_is_nonzero(dtd_valid) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_validate;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_validate;
    xmlPedanticParserDefault(xml_old_pedantic_validate);
    xmlSubstituteEntitiesDefault(xml_old_substitute_validate);
    xmlLineNumbersDefault(xml_old_linenrs_validate);
    xmlKeepBlanksDefault(xml_old_blanks_validate);
    xmlFreeValidCtxt(cvp as xmlValidCtxtPtr);
}
unsafe extern "C" fn dom_document_schema_validate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut valid_file: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut source_len: size_t = 0 as size_t;
    let mut valid_opts: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flags: zend_long = 0 as zend_long;
    let mut parser: xmlSchemaParserCtxtPtr = ::core::ptr::null_mut::<
        xmlSchemaParserCtxt,
    >();
    let mut sptr: xmlSchemaPtr = ::core::ptr::null_mut::<xmlSchema>();
    let mut vptr: xmlSchemaValidCtxtPtr = ::core::ptr::null_mut::<xmlSchemaValidCtxt>();
    let mut is_valid: ::core::ffi::c_int = 0;
    let mut resolved_path: [::core::ffi::c_char; 4097] = [0; 4097];
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut source,
        &raw mut source_len,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(source_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut xml_old_loadsubset_new_parser_ctxt: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_new_parser_ctxt: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_new_parser_ctxt: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_new_parser_ctxt: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_new_parser_ctxt: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_new_parser_ctxt: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    match type_0 {
        1 => {
            if zend_char_has_nul_byte(source, source_len) {
                *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_new_parser_ctxt;
                *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_new_parser_ctxt;
                xmlPedanticParserDefault(xml_old_pedantic_new_parser_ctxt);
                xmlSubstituteEntitiesDefault(xml_old_substitute_new_parser_ctxt);
                xmlLineNumbersDefault(xml_old_linenrs_new_parser_ctxt);
                xmlKeepBlanksDefault(xml_old_blanks_new_parser_ctxt);
                zend_argument_value_error(
                    1 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            valid_file = dom_get_valid_file_path(
                source,
                &raw mut resolved_path as *mut ::core::ffi::c_char,
                MAXPATHLEN,
            );
            if php_zend_type_core::ptr_is_absent(valid_file.is_null()) {
                *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_new_parser_ctxt;
                *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_new_parser_ctxt;
                xmlPedanticParserDefault(xml_old_pedantic_new_parser_ctxt);
                xmlSubstituteEntitiesDefault(xml_old_substitute_new_parser_ctxt);
                xmlLineNumbersDefault(xml_old_linenrs_new_parser_ctxt);
                xmlKeepBlanksDefault(xml_old_blanks_new_parser_ctxt);
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid Schema file source\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            parser = xmlSchemaNewParserCtxt(valid_file);
        }
        0 => {
            parser = xmlSchemaNewMemParserCtxt(source, source_len as ::core::ffi::c_int);
        }
        _ => return,
    }
    xmlSchemaSetParserErrors(
        parser,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
            >,
            xmlSchemaValidityErrorFunc,
        >(
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        ),
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
            >,
            xmlSchemaValidityWarningFunc,
        >(
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        ),
        parser as *mut ::core::ffi::c_void,
    );
    sptr = xmlSchemaParse(parser);
    xmlSchemaFreeParserCtxt(parser);
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_new_parser_ctxt;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_new_parser_ctxt;
    xmlPedanticParserDefault(xml_old_pedantic_new_parser_ctxt);
    xmlSubstituteEntitiesDefault(xml_old_substitute_new_parser_ctxt);
    xmlLineNumbersDefault(xml_old_linenrs_new_parser_ctxt);
    xmlKeepBlanksDefault(xml_old_blanks_new_parser_ctxt);
    if php_zend_type_core::ptr_is_absent(sptr.is_null()) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid Schema\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    docp = dom_object_get_node(intern) as xmlDocPtr as *mut xmlDoc;
    vptr = xmlSchemaNewValidCtxt(sptr);
    if php_zend_type_core::ptr_is_absent(vptr.is_null()) {
        xmlSchemaFree(sptr);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Invalid Schema Validation Context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if flags & XML_SCHEMA_VAL_VC_I_CREATE as ::core::ffi::c_int as zend_long != 0 {
        valid_opts |= XML_SCHEMA_VAL_VC_I_CREATE as ::core::ffi::c_int;
    }
    let mut xml_old_loadsubset_validate: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_validate: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_validate: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_validate: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_validate: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_validate: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    xmlSchemaSetValidOptions(vptr, valid_opts);
    xmlSchemaSetValidErrors(
        vptr,
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        vptr as *mut ::core::ffi::c_void,
    );
    let mut guard: dom_validate_ns_guard = dom_validate_ns_guard {
        links: _zend_array {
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
        },
        active: false,
    };
    dom_validate_ns_guard_begin(&raw mut guard, docp as xmlDocPtr);
    is_valid = xmlSchemaValidateDoc(vptr, docp as xmlDocPtr);
    dom_validate_ns_guard_end(&raw mut guard);
    xmlSchemaFree(sptr);
    xmlSchemaFreeValidCtxt(vptr);
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_validate;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_validate;
    xmlPedanticParserDefault(xml_old_pedantic_validate);
    xmlSubstituteEntitiesDefault(xml_old_substitute_validate);
    xmlLineNumbersDefault(xml_old_linenrs_validate);
    xmlKeepBlanksDefault(xml_old_blanks_validate);
    if is_valid == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_schemaValidate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_schema_validate(
        execute_data,
        return_value,
        DOM_LOAD_FILE as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_schemaValidateSource(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_schema_validate(
        execute_data,
        return_value,
        DOM_LOAD_STRING as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn dom_document_relaxNG_validate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut valid_file: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut source_len: size_t = 0 as size_t;
    let mut parser: xmlRelaxNGParserCtxtPtr = ::core::ptr::null_mut::<
        xmlRelaxNGParserCtxt,
    >();
    let mut sptr: xmlRelaxNGPtr = ::core::ptr::null_mut::<xmlRelaxNG>();
    let mut vptr: xmlRelaxNGValidCtxtPtr = ::core::ptr::null_mut::<
        xmlRelaxNGValidCtxt,
    >();
    let mut is_valid: ::core::ffi::c_int = 0;
    let mut resolved_path: [::core::ffi::c_char; 4097] = [0; 4097];
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut source,
        &raw mut source_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(source_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    match type_0 {
        1 => {
            if zend_char_has_nul_byte(source, source_len) {
                zend_argument_value_error(
                    1 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            valid_file = dom_get_valid_file_path(
                source,
                &raw mut resolved_path as *mut ::core::ffi::c_char,
                MAXPATHLEN,
            );
            if php_zend_type_core::ptr_is_absent(valid_file.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid RelaxNG file source\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            parser = xmlRelaxNGNewParserCtxt(valid_file);
        }
        0 => {
            parser = xmlRelaxNGNewMemParserCtxt(
                source,
                source_len as ::core::ffi::c_int,
            );
        }
        _ => return,
    }
    let mut xml_old_loadsubset_parse: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_parse: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_parse: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_parse: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_parse: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_parse: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    xmlRelaxNGSetParserErrors(
        parser,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
            >,
            xmlRelaxNGValidityErrorFunc,
        >(
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        ),
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
            >,
            xmlRelaxNGValidityWarningFunc,
        >(
            Some(
                php_libxml_error_handler
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_char,
                        ...
                    ) -> (),
            ),
        ),
        parser as *mut ::core::ffi::c_void,
    );
    sptr = xmlRelaxNGParse(parser);
    xmlRelaxNGFreeParserCtxt(parser);
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_parse;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_parse;
    xmlPedanticParserDefault(xml_old_pedantic_parse);
    xmlSubstituteEntitiesDefault(xml_old_substitute_parse);
    xmlLineNumbersDefault(xml_old_linenrs_parse);
    xmlKeepBlanksDefault(xml_old_blanks_parse);
    if php_zend_type_core::ptr_is_absent(sptr.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid RelaxNG\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    docp = dom_object_get_node(intern) as xmlDocPtr as *mut xmlDoc;
    vptr = xmlRelaxNGNewValidCtxt(sptr);
    if php_zend_type_core::ptr_is_absent(vptr.is_null()) {
        xmlRelaxNGFree(sptr);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Invalid RelaxNG Validation Context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xmlRelaxNGSetValidErrors(
        vptr,
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        Some(
            php_libxml_error_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        vptr as *mut ::core::ffi::c_void,
    );
    let mut guard: dom_validate_ns_guard = dom_validate_ns_guard {
        links: _zend_array {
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
        },
        active: false,
    };
    dom_validate_ns_guard_begin(&raw mut guard, docp as xmlDocPtr);
    is_valid = xmlRelaxNGValidateDoc(vptr, docp as xmlDocPtr);
    dom_validate_ns_guard_end(&raw mut guard);
    xmlRelaxNGFree(sptr);
    xmlRelaxNGFreeValidCtxt(vptr);
    if is_valid == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_relaxNGValidate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_relaxNG_validate(
        execute_data,
        return_value,
        DOM_LOAD_FILE as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_relaxNGValidateSource(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_relaxNG_validate(
        execute_data,
        return_value,
        DOM_LOAD_STRING as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn dom_load_html(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut source_len: size_t = 0;
    let mut options: zend_long = 0 as zend_long;
    let mut ctxt: htmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut source,
        &raw mut source_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(source_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if ((options > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (options
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid options\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if mode == DOM_LOAD_FILE as ::core::ffi::c_int {
        if zend_char_has_nul_byte(source, source_len) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must not contain any null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        ctxt = htmlCreateFileParserCtxt(
            source,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
    } else {
        if (source_len > 2147483647 as ::core::ffi::c_int as size_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Input string is too long\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        ctxt = htmlCreateMemoryParserCtxt(source, source_len as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_absent(ctxt.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*ctxt).vctxt.error = Some(
        php_libxml_ctx_error
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as xmlValidityErrorFunc;
    (*ctxt).vctxt.warning = Some(
        php_libxml_ctx_warning
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as xmlValidityWarningFunc;
    if php_zend_type_core::ptr_is_present((*ctxt).sax.is_null()) {
        (*(*ctxt).sax).error = Some(
            php_libxml_ctx_error
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ) as errorSAXFunc;
        (*(*ctxt).sax).warning = Some(
            php_libxml_ctx_warning
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ) as warningSAXFunc;
    }
    php_libxml_sanitize_parse_ctxt_options(ctxt as xmlParserCtxtPtr);
    if php_zend_type_core::value_is_nonzero(options) {
        htmlCtxtUseOptions(ctxt, options as ::core::ffi::c_int);
    }
    htmlParseDocument(ctxt);
    let mut newdoc: xmlDocPtr = (*ctxt).myDoc;
    htmlFreeParserCtxt(ctxt);
    php_dom_finish_loading_document(&raw mut (*execute_data).This, return_value, newdoc);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_loadHTMLFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_load_html(execute_data, return_value, DOM_LOAD_FILE as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_loadHTML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_load_html(execute_data, return_value, DOM_LOAD_STRING as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_saveHTMLFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut file_len: size_t = 0;
    let mut bytes: ::core::ffi::c_int = 0;
    let mut format: ::core::ffi::c_int = 0;
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut encoding: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file,
        &raw mut file_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(file_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    encoding = htmlGetMetaEncoding(docp as htmlDocPtr) as *const ::core::ffi::c_char;
    let mut doc_props: *const libxml_doc_props = dom_get_doc_props_read_only(
        (*intern).document,
    );
    format = (*doc_props).formatoutput as ::core::ffi::c_int;
    bytes = htmlSaveFileFormat(file, docp as xmlDocPtr, encoding, format);
    if bytes == -(1 as ::core::ffi::c_int) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = bytes as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_saveHTML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut node: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut outBuf: xmlOutputBufferPtr = ::core::ptr::null_mut::<xmlOutputBuffer>();
    let mut buf: xmlBufferPtr = ::core::ptr::null_mut::<xmlBuffer>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut nodeobj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut format: ::core::ffi::c_int = 0;
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nodep,
        dom_node_class_entry,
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
    docp = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as xmlDocPtr
        as *mut xmlDoc;
    let mut doc_props: *const libxml_doc_props = dom_get_doc_props((*intern).document)
        as *const libxml_doc_props;
    format = (*doc_props).formatoutput as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        nodeobj = php_dom_obj_from_obj((*nodep).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*nodeobj).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*nodeobj).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        node = (*((*nodeobj).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
        if (*node).doc != docp {
            php_dom_throw_error(
                WRONG_DOCUMENT_ERR,
                dom_get_strict_error((*intern).document),
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        buf = xmlBufferCreate();
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not fetch buffer\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        outBuf = xmlOutputBufferCreateBuffer(
            buf,
            ::core::ptr::null_mut::<xmlCharEncodingHandler>(),
        );
        if php_zend_type_core::ptr_is_absent(outBuf.is_null()) {
            xmlBufferFree(buf);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not fetch output buffer\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            node = (*node).children as *mut xmlNode;
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                htmlNodeDumpFormatOutput(
                    outBuf,
                    docp as xmlDocPtr,
                    node as xmlNodePtr,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    format,
                );
                if php_zend_type_core::value_is_nonzero((*outBuf).error) {
                    break;
                }
                node = (*node).next as *mut xmlNode;
            }
        } else {
            htmlNodeDumpFormatOutput(
                outBuf,
                docp as xmlDocPtr,
                node as xmlNodePtr,
                ::core::ptr::null::<::core::ffi::c_char>(),
                format,
            );
        }
        if php_zend_type_core::value_is_zero((*outBuf).error) {
            xmlOutputBufferFlush(outBuf);
            let mut mem: *const xmlChar = xmlBufferContent(buf as *const xmlBuffer);
            if php_zend_type_core::ptr_is_absent(mem.is_null()) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                let mut size: ::core::ffi::c_int = xmlBufferLength(
                    buf as *const xmlBuffer,
                );
                let mut __z: *mut zval = return_value;
                let mut __s: *mut zend_string = zend_string_init(
                    mem as *const ::core::ffi::c_char,
                    size as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Error dumping HTML node\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
        xmlOutputBufferClose(outBuf);
        xmlBufferFree(buf);
    } else {
        let mut mem_0: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
        let mut size_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        htmlDocDumpMemoryFormat(
            docp as xmlDocPtr,
            &raw mut mem_0,
            &raw mut size_0,
            format,
        );
        if php_zend_type_core::value_is_zero(size_0) || php_zend_type_core::ptr_is_absent(mem_0.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                mem_0 as *const ::core::ffi::c_char,
                size_0 as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        xmlFree.expect("non-null function pointer")(mem_0 as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn dom_document_register_node_class(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut modern: bool,
) {
    let mut basece: *mut zend_class_entry = dom_get_node_ce(modern);
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"CC!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut basece,
        &raw mut ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::flags_any_set((*basece).ce_flags, ZEND_ACC_ABSTRACT as uint32_t) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must not be an abstract class\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(ce.is_null()) || php_zend_type_core::value_is_nonzero(instanceof_function(ce, basece) as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_present(ce.is_null()) {
            if ((*ce).ce_flags
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must not be an abstract class\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if (zend_update_class_constants(ce) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return;
            }
        }
        intern = php_dom_obj_from_obj(
            (*execute_data).This.value.obj as *mut zend_object,
        );
        if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        dom_set_doc_classmap((*intern).document, basece, ce);
        if !modern {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
        }
        return;
    }
    zend_argument_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        2 as uint32_t,
        b"must be a class name derived from %s or null, %s given\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*basece).name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_registerNodeClass(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_register_node_class(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_Document_registerNodeClass(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    dom_document_register_node_class(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocument_replaceChildren(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argc: uint32_t = 0 as uint32_t;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"*\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut args,
        &raw mut argc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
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
    dom_parent_node_replace_children(intern, args, argc);
}
#[inline(always)]
unsafe extern "C" fn dom_get_node_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_node_class_entry
    } else {
        dom_node_class_entry
    };
}
#[inline(always)]
unsafe extern "C" fn dom_minimum_modification_nr_since_parsing(
    mut doc_ptr: *mut php_libxml_ref_obj,
) -> size_t {
    return (if (*doc_ptr).class_type() as ::core::ffi::c_int
        == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int
    {
        1 as ::core::ffi::c_int
    } else {
        2 as ::core::ffi::c_int
    }) as size_t;
}
#[inline(always)]
unsafe extern "C" fn dom_is_document_cache_modified_since_parsing(
    mut doc_ptr: *mut php_libxml_ref_obj,
) -> bool {
    return php_zend_type_core::ptr_is_absent(doc_ptr.is_null())
        || (*doc_ptr).cache_tag.modification_nr
            > dom_minimum_modification_nr_since_parsing(doc_ptr);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
