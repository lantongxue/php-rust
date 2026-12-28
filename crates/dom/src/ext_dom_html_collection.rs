pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _xmlDict = php_xml_layout::XmlDict;
pub type _xmlHashTable = php_xml_layout::Xmlhashtable;
pub type php_dom_ns_magic_token = php_zend_layout::PhpDomNsMagicToken;
extern "C" {
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_get_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_illegal_container_offset(
        container: *const zend_string,
        offset: *const zval,
        type_0: ::core::ffi::c_int,
    );
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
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
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn dom_compare_value(attr: *const xmlAttr, value: *const xmlChar) -> bool;
    fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    fn php_dom_obj_map_get_item_into_zval(
        objmap: *mut dom_nnodemap_object,
        index: zend_long,
        return_value: *mut zval,
    );
    fn php_dom_get_nodelist_length(obj: *mut dom_object) -> zend_long;
    fn dom_modern_nodelist_get_index(
        offset: *const zval,
    ) -> dom_nodelist_dimension_index;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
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
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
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
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTable = _xmlHashTable;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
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
pub type _dom_object = php_zend_layout::DomObject<php_libxml_ref_obj, HashTable, zend_object>;
pub type dom_object = _dom_object;
pub type dom_nnodemap_object = php_zend_layout::DomNnodemapObject<C2RustUnnamed_15, dom_object, php_libxml_cache_tag, xmlDictPtr, php_dom_obj_map_handler>;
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
pub type php_dom_obj_map_collection_iter = php_zend_layout::PhpDomObjMapCollectionIter<xmlNodePtr>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V6<C2RustUnnamed_16, HashTable, xmlHashTable>;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V5<zend_string, xmlChar>;
pub type dom_nodelist_dimension_index_type = ::core::ffi::c_uint;
pub const DOM_NODELIST_DIM_LONG: dom_nodelist_dimension_index_type = 2;
pub const DOM_NODELIST_DIM_STRING: dom_nodelist_dimension_index_type = 1;
pub const DOM_NODELIST_DIM_ILLEGAL: dom_nodelist_dimension_index_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_nodelist_dimension_index {
    pub c2rust_unnamed: C2RustUnnamed_17,
    pub type_0: dom_nodelist_dimension_index_type,
}
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V13<zend_string>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_named_item {
    pub context_intern: *mut dom_object,
    pub node: xmlNodePtr,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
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
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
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
    return true;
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
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.obj = obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
unsafe extern "C" fn dom_html_collection_named_item(
    mut key: *mut zend_string,
    mut zobj: *mut zend_object,
) -> dom_named_item {
    let mut ret: dom_named_item = dom_named_item {
        context_intern: ::core::ptr::null_mut::<dom_object>(),
        node: ::core::ptr::null_mut::<xmlNode>(),
    };
    if php_zend_type_core::value_is_zero((*key).len) {
        return ret;
    }
    let mut intern: *mut dom_object = php_dom_obj_from_obj(zobj);
    let mut objmap: *mut dom_nnodemap_object = (*intern).ptr as *mut dom_nnodemap_object;
    let mut basep: xmlNodePtr = dom_object_get_node((*objmap).baseobj);
    if php_zend_type_core::ptr_is_present(basep.is_null()) && php_zend_type_core::ptr_is_present((*basep).children.is_null()) {
        let mut iter: php_dom_obj_map_collection_iter = php_dom_obj_map_collection_iter {
            cur: 0 as zend_long,
            next: 0,
            candidate: ::core::ptr::null_mut::<xmlNode>(),
            basep: ::core::ptr::null_mut::<xmlNode>(),
        };
        iter.basep = basep;
        loop {
            (*(*objmap).handler)
                .collection_named_item_iter
                .expect(
                    "non-null function pointer",
                )(objmap as *mut dom_nnodemap_object, &raw mut iter);
            if php_zend_type_core::ptr_is_absent(iter.candidate.is_null()) {
                break;
            }
            let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            attr = xmlHasNsProp(
                iter.candidate as *const xmlNode,
                b"id\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            if php_zend_type_core::ptr_is_present(attr.is_null())
                && dom_compare_value(
                    attr as *const xmlAttr,
                    &raw mut (*key).val as *mut ::core::ffi::c_char as *mut xmlChar,
                ) as ::core::ffi::c_int != 0
            {
                ret.context_intern = (*objmap).baseobj;
                ret.node = iter.candidate;
                return ret;
            } else if php_dom_ns_is_fast(
                iter.candidate as *const xmlNode,
                php_dom_ns_is_html_magic_token,
            ) {
                attr = xmlHasNsProp(
                    iter.candidate as *const xmlNode,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                if php_zend_type_core::ptr_is_present(attr.is_null())
                    && dom_compare_value(
                        attr as *const xmlAttr,
                        &raw mut (*key).val as *mut ::core::ffi::c_char as *mut xmlChar,
                    ) as ::core::ffi::c_int != 0
                {
                    ret.context_intern = (*objmap).baseobj;
                    ret.node = iter.candidate;
                    return ret;
                }
            }
        }
    }
    return ret;
}
unsafe extern "C" fn dom_html_collection_named_item_into_zval(
    mut return_value: *mut zval,
    mut key: *mut zend_string,
    mut zobj: *mut zend_object,
) {
    let mut named_item: dom_named_item = dom_html_collection_named_item(key, zobj);
    if php_zend_type_core::ptr_is_present(named_item.node.is_null()) {
        php_dom_create_object(named_item.node, return_value, named_item.context_intern);
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Dom_HTMLCollection_namedItem(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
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
            if (_i > _num_args) {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut key,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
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
    dom_html_collection_named_item_into_zval(
        return_value,
        key,
        (*execute_data).This.value.obj as *mut zend_object,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_collection_read_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    if php_zend_type_core::ptr_is_absent(offset.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot append to %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zval>();
    }
    let mut index: dom_nodelist_dimension_index = dom_modern_nodelist_get_index(offset);
    if (index.type_0 as ::core::ffi::c_uint
        == DOM_NODELIST_DIM_ILLEGAL as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        zend_illegal_container_offset((*(*object).ce).name, offset, type_0);
        return ::core::ptr::null_mut::<zval>();
    }
    if index.type_0 as ::core::ffi::c_uint
        == DOM_NODELIST_DIM_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        dom_html_collection_named_item_into_zval(rv, index.c2rust_unnamed.str_0, object);
    } else {
        php_dom_obj_map_get_item_into_zval(
            (*php_dom_obj_from_obj(object)).ptr as *mut dom_nnodemap_object,
            index.c2rust_unnamed.lval,
            rv,
        );
    }
    return rv;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_collection_has_dimension(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut check_empty: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    ({
        let mut __x: ::core::ffi::c_int = check_empty as ::core::ffi::c_int;
    });
    let mut index: dom_nodelist_dimension_index = dom_modern_nodelist_get_index(member);
    if (index.type_0 as ::core::ffi::c_uint
        == DOM_NODELIST_DIM_ILLEGAL as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        zend_illegal_container_offset((*(*object).ce).name, member, BP_VAR_IS);
        return 0 as ::core::ffi::c_int;
    }
    if index.type_0 as ::core::ffi::c_uint
        == DOM_NODELIST_DIM_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return (dom_html_collection_named_item(index.c2rust_unnamed.str_0, object).node
            != NULL_0 as xmlNodePtr) as ::core::ffi::c_int
    } else {
        return (php_zend_type_core::value_is_nonnegative(index.c2rust_unnamed.lval)
            && index.c2rust_unnamed.lval
                < php_dom_get_nodelist_length(php_dom_obj_from_obj(object)))
            as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_html_collection_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut objmap: *mut dom_nnodemap_object = (*php_dom_obj_from_obj(object)).ptr
        as *mut dom_nnodemap_object;
    if php_zend_type_core::ptr_is_present((*objmap).baseobj.is_null()) {
        let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
        zend_get_gc_buffer_add_obj(gc_buffer, &raw mut (*(*objmap).baseobj).std);
        zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
        if php_zend_type_core::ptr_is_absent((*object).properties.is_null())
            && (*(*object).ce).default_properties_count == 0 as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<HashTable>()
        } else {
            return zend_std_get_properties(object)
        }
    } else {
        return zend_std_get_gc(object, table as *mut *mut zval, n)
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
