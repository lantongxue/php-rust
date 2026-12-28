pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _xmlDict = php_xml_layout::XmlDict;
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
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t = php_zend_layout::NominalObjectGetPropertiesFor;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type _zend_class_entry = php_zend_layout::NominalClassEntry;
pub type C2RustUnnamed_8 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type _zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type zend_error_info = php_zend_layout::NominalErrorInfo;
pub type _zend_error_info = php_zend_layout::NominalErrorInfo;
pub type zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type _zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type _zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_14 = php_zend_layout::NominalFunctionCommon;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = php_zend_layout::NominalReference;
pub type _zend_reference = php_zend_layout::NominalReference;
pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t = php_zend_layout::NominalObjectCompare;
pub type zend_object_do_operation_t = php_zend_layout::NominalObjectDoOperation;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::NominalObjectGetDebugInfo;
pub type zend_object_count_elements_t = php_zend_layout::NominalObjectCountElements;
pub type zend_object_cast_t = php_zend_layout::NominalObjectCastObject;
pub type zend_object_get_class_name_t = php_zend_layout::NominalObjectGetClassName;
pub type zend_object_get_constructor_t = php_zend_layout::NominalObjectGetConstructor;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::NominalObjectGetProperties;
pub type zend_object_unset_dimension_t = php_zend_layout::NominalObjectUnsetDimension;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::NominalObjectWriteDimension;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::NominalObjectCloneObj;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type xmlChar = ::core::ffi::c_uchar;
pub type _xmlDoc = php_xml_layout::XmlDoc<_xmlDict>;
pub type _xmlNs = php_xml_layout::XmlNs<_xmlDoc>;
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
pub type _xmlDtd = php_xml_layout::XmlDtd<_xmlNode, _xmlDoc>;
pub type _xmlNode = php_xml_layout::XmlNode<_xmlDoc, _xmlAttr>;
pub type xmlNs = _xmlNs;
pub type _xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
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
pub type _xmlURI = php_zend_layout::Xmluri;
pub type xmlURI = _xmlURI;
pub type xmlURIPtr = *mut xmlURI;
pub type _libxml_doc_props = php_xml_layout::LibxmlDocProps<HashTable>;
pub type libxml_doc_props = _libxml_doc_props;
pub type php_libxml_cache_tag = php_xml_layout::PhpLibxmlCacheTag;
pub type php_libxml_private_data_header = php_xml_layout::PhpLibxmlPrivateDataHeader<xmlNodePtr>;
pub type php_libxml_document_handlers = php_xml_layout::PhpLibxmlDocumentHandlers<xmlDocPtr, xmlNodePtr, zend_string>;
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
pub type _php_libxml_ref_obj = php_xml_layout::PhpLibxmlRefObj<libxml_doc_props, php_libxml_private_data_header, php_libxml_document_handlers>;
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
pub type _php_libxml_node_ptr = php_zend_layout::PhpLibxmlNodePtr<xmlNodePtr>;
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
pub type _php_libxml_node_object = php_zend_layout::PhpLibxmlNodeObject<php_libxml_node_ptr, php_libxml_ref_obj, zend_object>;
pub type php_libxml_node_object = _php_libxml_node_object;
pub type _dom_object = php_zend_layout::DomObject<php_libxml_ref_obj, HashTable, zend_object>;
pub type dom_object = _dom_object;
pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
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
    if php_zend_type_core::ptr_is_absent(doctype.is_null()) {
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
        if php_zend_type_core::ptr_is_absent((*doctobj).ptr.is_null()) {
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
        if php_zend_type_core::ptr_is_absent((*doctobj).ptr.is_null()) {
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
    if php_zend_type_core::ptr_is_absent(document.is_null()) {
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
                if php_zend_type_core::ptr_is_absent(element.is_null()) {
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
    if php_zend_type_core::ptr_is_absent(doc.is_null()) {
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
