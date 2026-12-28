pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _xmlBuf = php_xml_layout::Xmlbuf;
pub type UConverter = php_zend_layout::Uconverter;
pub type _xmlDict = php_xml_layout::XmlDict;
extern "C" {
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
    fn zend_wrong_parameters_none_error();
    fn dom_get_strict_error(document: *mut php_libxml_ref_obj) -> bool;
    fn dom_node_is_read_only(node: *const xmlNode) -> bool;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlAddChildList(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlSubstituteEntitiesDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlKeepBlanksDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlPedanticParserDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlLineNumbersDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlParseBalancedChunkMemory(
        doc: xmlDocPtr,
        sax: xmlSAXHandlerPtr,
        user_data: *mut ::core::ffi::c_void,
        depth: ::core::ffi::c_int,
        string: *const xmlChar,
        lst: *mut xmlNodePtr,
    ) -> ::core::ffi::c_int;
    fn __xmlDoValidityCheckingDefaultValue() -> *mut ::core::ffi::c_int;
    fn __xmlLoadExtDtdDefaultValue() -> *mut ::core::ffi::c_int;
    fn php_libxml_increment_node_ptr(
        object: *mut php_libxml_node_object,
        node: xmlNodePtr,
        private_data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_node_decrement_resource(object: *mut php_libxml_node_object);
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn php_dom_throw_error(error_code: dom_exception_code, strict_error: bool);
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
pub type _xmlParserInputBuffer = php_xml_layout::Xmlparserinputbuffer<xmlInputReadCallback, xmlInputCloseCallback, xmlCharEncodingHandlerPtr, xmlBufPtr>;
pub type xmlBufPtr = *mut xmlBuf;
pub type xmlBuf = _xmlBuf;
pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
pub type _xmlCharEncodingHandler = php_xml_layout::Xmlcharencodinghandler<xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, iconv_t, uconv_t>;
pub type uconv_t = _uconv_t;
pub type _uconv_t = php_zend_layout::Uconv<UConverter, UChar>;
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
pub type _xmlParserInput = php_xml_layout::Xmlparserinput<xmlParserInputBufferPtr, xmlChar, xmlParserInputDeallocate, xmlEntityPtr>;
pub type xmlEntityPtr = *mut xmlEntity;
pub type xmlEntity = _xmlEntity;
pub type _xmlEntity = php_xml_layout::Xmlentity<xmlElementType, xmlChar, _xmlNode, _xmlDtd, _xmlDoc, xmlEntityType>;
pub type xmlEntityType = ::core::ffi::c_uint;
pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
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
pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
pub type xmlParserInput = _xmlParserInput;
pub type xmlParserInputPtr = *mut xmlParserInput;
pub type xmlError = _xmlError;
pub type _xmlError = php_xml_layout::Xmlerror<xmlErrorLevel>;
pub type xmlErrorLevel = ::core::ffi::c_uint;
pub const XML_ERR_FATAL: xmlErrorLevel = 3;
pub const XML_ERR_ERROR: xmlErrorLevel = 2;
pub const XML_ERR_WARNING: xmlErrorLevel = 1;
pub const XML_ERR_NONE: xmlErrorLevel = 0;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type _xmlSAXHandler = php_xml_layout::Xmlsaxhandler<internalSubsetSAXFunc, isStandaloneSAXFunc, hasInternalSubsetSAXFunc, hasExternalSubsetSAXFunc, resolveEntitySAXFunc, getEntitySAXFunc, entityDeclSAXFunc, notationDeclSAXFunc, attributeDeclSAXFunc, elementDeclSAXFunc, unparsedEntityDeclSAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, endDocumentSAXFunc, startElementSAXFunc, endElementSAXFunc, referenceSAXFunc, charactersSAXFunc, ignorableWhitespaceSAXFunc, processingInstructionSAXFunc, commentSAXFunc, warningSAXFunc, errorSAXFunc, fatalErrorSAXFunc, getParameterEntitySAXFunc, cdataBlockSAXFunc, externalSubsetSAXFunc, startElementNsSAX2Func, endElementNsSAX2Func, xmlStructuredErrorFunc>;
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
pub type _xmlSAXLocator = php_xml_layout::Xmlsaxlocator<xmlChar>;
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
pub type _xmlElementContent = php_xml_layout::Xmlelementcontent<xmlElementContentType, xmlElementContentOccur, xmlChar>;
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
pub type _xmlEnumeration = php_xml_layout::Xmlenumeration<xmlChar>;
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
pub type xmlSAXHandler = _xmlSAXHandler;
pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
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
pub unsafe extern "C" fn zim_DOMDocumentFragment___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut oldnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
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
    nodep = xmlNewDocFragment(::core::ptr::null_mut::<xmlDoc>());
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
        php_dom_throw_error(INVALID_STATE_ERR, true_0 != 0);
        return;
    }
    intern = php_dom_obj_from_obj((*execute_data).This.value.obj as *mut zend_object);
    oldnode = dom_object_get_node(intern);
    if php_zend_type_core::ptr_is_present(oldnode.is_null()) {
        php_libxml_node_decrement_resource(intern as *mut php_libxml_node_object);
    }
    php_libxml_increment_node_ptr(
        intern as *mut php_libxml_node_object,
        nodep,
        intern as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_DOMDocumentFragment_appendXML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0 as size_t;
    let mut err: ::core::ffi::c_int = 0;
    let mut lst: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_dom_obj_from_obj((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).ptr.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Couldn't fetch %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    nodep = (*((*intern).ptr as *mut php_libxml_node_ptr)).node as *mut xmlNode;
    if dom_node_is_read_only(nodep) {
        php_dom_throw_error(
            NO_MODIFICATION_ALLOWED_ERR,
            dom_get_strict_error((*intern).document),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) {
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
        err = xmlParseBalancedChunkMemory(
            (*nodep).doc as xmlDocPtr,
            ::core::ptr::null_mut::<xmlSAXHandler>(),
            NULL,
            0 as ::core::ffi::c_int,
            data as *mut xmlChar,
            &raw mut lst,
        );
        *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_parse;
        *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_parse;
        xmlPedanticParserDefault(xml_old_pedantic_parse);
        xmlSubstituteEntitiesDefault(xml_old_substitute_parse);
        xmlLineNumbersDefault(xml_old_linenrs_parse);
        xmlKeepBlanksDefault(xml_old_blanks_parse);
        if err != 0 as ::core::ffi::c_int {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        xmlAddChildList(nodep as xmlNodePtr, lst);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
