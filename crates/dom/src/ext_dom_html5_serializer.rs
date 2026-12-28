pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _xmlDict = php_xml_layout::XmlDict;
pub type php_dom_ns_magic_token = php_zend_layout::PhpDomNsMagicToken;
extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn php_dom_retrieve_templated_content(
        private_data: *mut php_dom_private_data,
        template_node: *const xmlNode,
    ) -> xmlNodePtr;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_mathml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_svg_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xlink_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xml_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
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
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlDtd = _xmlDtd;
pub type php_libxml_private_data_header = php_xml_layout::PhpLibxmlPrivateDataHeader<xmlNodePtr>;
pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
pub type dom_html5_serialize_context = php_zend_layout::DomHtml5SerializeContext<zend_result, php_dom_private_data>;
unsafe extern "C" fn dom_html5_serialize_doctype(
    mut ctx: *mut dom_html5_serialize_context,
    mut dtd: *const xmlDtd,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<!DOCTYPE \0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<!DOCTYPE \0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*dtd).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_comment(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<!--\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<!--\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*node).content.is_null()) {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )((*ctx).application_data, (*node).content as *const ::core::ffi::c_char)
            as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"-->\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"-->\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_processing_instruction(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<?\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<?\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b" \0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b" \0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*node).content.is_null()) {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )((*ctx).application_data, (*node).content as *const ::core::ffi::c_char)
            as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serialize_entity_ref(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"&\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"&\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if ((*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b";\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b";\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_escape_string(
    mut ctx: *mut dom_html5_serialize_context,
    mut content: *const ::core::ffi::c_char,
    mut attribute_mode: bool,
) -> zend_result {
    let mut last_output: *const ::core::ffi::c_char = content;
    let mut mask: *const ::core::ffi::c_char = if attribute_mode as ::core::ffi::c_int
        != 0
    {
        b"&\xC2\"\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"&\xC2<>\0" as *const u8 as *const ::core::ffi::c_char
    };
    loop {
        let mut chunk_length: size_t = strcspn(content, mask) as size_t;
        content = content.offset(chunk_length as isize);
        if *content as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        match *content as ::core::ffi::c_int {
            38 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&amp;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&amp;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            -62 => {
                if *content.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == -96i32
                {
                    if ((*ctx)
                        .write_string_len
                        .expect(
                            "non-null function pointer",
                        )(
                        (*ctx).application_data,
                        last_output,
                        content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    {
                        return FAILURE;
                    }
                    if ((*ctx)
                        .write_string_len
                        .expect(
                            "non-null function pointer",
                        )(
                        (*ctx).application_data,
                        b"&nbsp;\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(b"&nbsp;\0" as *const u8 as *const ::core::ffi::c_char),
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    {
                        return FAILURE;
                    }
                    content = content.offset(1);
                    last_output = content.offset(1 as ::core::ffi::c_int as isize);
                }
            }
            34 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&quot;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            60 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&lt;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&lt;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    last_output,
                    content.offset_from(last_output) as ::core::ffi::c_long as size_t,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&gt;\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&gt;\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                last_output = content.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {}
        }
        content = content.offset(1);
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        last_output,
        content.offset_from(last_output) as ::core::ffi::c_long as size_t,
    );
}
unsafe extern "C" fn dom_html5_serialize_text_node(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if php_zend_type_core::ptr_is_absent((*node).content.is_null()) {
        return SUCCESS;
    }
    let mut parent: *const xmlNode = (*node).parent;
    if php_zend_type_core::ptr_is_present(parent.is_null())
        && (*parent).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_dom_ns_is_fast(parent, php_dom_ns_is_html_magic_token)
            as ::core::ffi::c_int != 0
    {
        let mut name_length: size_t = strlen(
            (*parent).name as *const ::core::ffi::c_char,
        );
        if dom_local_name_compare_ex(
            parent,
            b"style\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"style\0" as *const u8 as *const ::core::ffi::c_char),
            name_length,
        ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"script\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"script\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"xmp\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xmp\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"iframe\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"iframe\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"noembed\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"noembed\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"noframes\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"noframes\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                parent,
                b"plaintext\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"plaintext\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
        {
            return (*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                (*node).content as *const ::core::ffi::c_char,
            );
        }
    }
    return dom_html5_escape_string(
        ctx,
        (*node).content as *const ::core::ffi::c_char,
        false_0 != 0,
    );
}
unsafe extern "C" fn dom_html5_serialize_element_tag_name(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*node).ns.is_null()) && !(*(*node).ns).prefix.is_null()
        && !(php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
            as ::core::ffi::c_int != 0
            || php_dom_ns_is_fast(node, php_dom_ns_is_mathml_magic_token)
                as ::core::ffi::c_int != 0
            || php_dom_ns_is_fast(node, php_dom_ns_is_svg_magic_token)
                as ::core::ffi::c_int != 0)
    {
        if ((*ctx)
            .write_string
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            (*(*node).ns).prefix as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b":\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b":\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    }
    return (*ctx)
        .write_string
        .expect(
            "non-null function pointer",
        )((*ctx).application_data, (*node).name as *const ::core::ffi::c_char);
}
unsafe extern "C" fn dom_html5_serialize_element_start(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if ((*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"<\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE;
    }
    if (dom_html5_serialize_element_tag_name(ctx, node) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    let mut attr: *const xmlAttr = (*node).properties;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b" \0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xml_magic_token,
        ) {
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b"xml:\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xml:\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xmlns_magic_token,
        ) {
            if strcmp(
                (*attr).name as *const ::core::ffi::c_char,
                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"xmlns\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
            } else {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"xmlns:\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    (*attr).name as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
            }
        } else if php_dom_ns_is_fast(
            attr as *const xmlNode,
            php_dom_ns_is_xlink_magic_token,
        ) {
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b"xlink:\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"xlink:\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
        } else if (*(*attr).ns).prefix.is_null() {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
        } else {
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                (*(*attr).ns).prefix as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string_len
                .expect(
                    "non-null function pointer",
                )(
                (*ctx).application_data,
                b":\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b":\0" as *const u8 as *const ::core::ffi::c_char),
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
            if ((*ctx)
                .write_string
                .expect(
                    "non-null function pointer",
                )((*ctx).application_data, (*attr).name as *const ::core::ffi::c_char)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            {
                return FAILURE;
            }
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"=\"\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        let mut child: xmlNodePtr = (*attr).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            if (*child).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_zend_type_core::ptr_is_present((*child).content.is_null()) {
                    if (dom_html5_escape_string(
                        ctx,
                        (*child).content as *const ::core::ffi::c_char,
                        true,
                    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    {
                        return FAILURE;
                    }
                }
            } else if (*child).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b"&\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"&\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if (dom_html5_escape_string(
                    ctx,
                    (*child).name as *const ::core::ffi::c_char,
                    true,
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
                if ((*ctx)
                    .write_string_len
                    .expect(
                        "non-null function pointer",
                    )(
                    (*ctx).application_data,
                    b";\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b";\0" as *const u8 as *const ::core::ffi::c_char),
                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
            }
            child = (*child).next as xmlNodePtr;
        }
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        attr = (*attr).next;
    }
    return (*ctx)
        .write_string_len
        .expect(
            "non-null function pointer",
        )(
        (*ctx).application_data,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn dom_html5_serializes_as_void(mut node: *const xmlNode) -> bool {
    if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token) {
        let mut name_length: size_t = strlen((*node).name as *const ::core::ffi::c_char);
        if dom_local_name_compare_ex(
            node,
            b"area\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"area\0" as *const u8 as *const ::core::ffi::c_char),
            name_length,
        ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"base\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"base\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"br\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"br\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"col\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"col\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"embed\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"embed\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"hr\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"hr\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"img\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"img\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"input\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"input\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"link\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"link\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"meta\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"source\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"source\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"track\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"track\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"wbr\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"wbr\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"basefont\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"basefont\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"bgsound\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"bgsound\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"frame\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"frame\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"keygen\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"keygen\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
            || dom_local_name_compare_ex(
                node,
                b"param\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"param\0" as *const u8 as *const ::core::ffi::c_char),
                name_length,
            ) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn dom_html5_serialize_element_end(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if !dom_html5_serializes_as_void(node) {
        if ((*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b"</\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"</\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        if (dom_html5_serialize_element_tag_name(ctx, node) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
        return (*ctx)
            .write_string_len
            .expect(
                "non-null function pointer",
            )(
            (*ctx).application_data,
            b">\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b">\0" as *const u8 as *const ::core::ffi::c_char),
        );
    }
    return SUCCESS;
}
unsafe extern "C" fn dom_html5_serialize_node(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
    mut bound: *const xmlNode,
) -> zend_result {
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        match (*node).type_0 as ::core::ffi::c_uint {
            14 => {
                if (dom_html5_serialize_doctype(ctx, node as *const xmlDtd)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
            }
            4 | 3 => {
                if (dom_html5_serialize_text_node(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            7 => {
                if (dom_html5_serialize_processing_instruction(ctx, node)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE;
                }
            }
            8 => {
                if (dom_html5_serialize_comment(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            1 => {
                if (dom_html5_serialize_element_start(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
                let mut children: *const xmlNode = (*node).children;
                if php_dom_ns_is_fast(node, php_dom_ns_is_html_magic_token)
                    as ::core::ffi::c_int != 0
                    && xmlStrEqual(
                        (*node).name,
                        b"template\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                {
                    children = php_dom_retrieve_templated_content(
                        (*ctx).private_data,
                        node,
                    ) as *const xmlNode;
                }
                if php_zend_type_core::ptr_is_present(children.is_null()) {
                    if !dom_html5_serializes_as_void(node) {
                        node = children;
                        continue;
                    }
                } else if (dom_html5_serialize_element_end(ctx, node)
                    as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                {
                    return FAILURE
                }
            }
            11 => {
                if php_zend_type_core::ptr_is_present((*node).children.is_null()) {
                    node = (*node).children;
                    continue;
                }
            }
            5 => {
                if (dom_html5_serialize_entity_ref(ctx, node) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return FAILURE;
                }
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
            node = (*node).next;
        } else {
            loop {
                node = (*node).parent;
                if node == bound {
                    return SUCCESS;
                }
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if (dom_html5_serialize_element_end(ctx, node) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        return FAILURE;
                    }
                }
                if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
                    break;
                }
            }
            node = (*node).next;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dom_html5_serialize(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if (*node).type_0 as ::core::ffi::c_uint
        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return SUCCESS;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_nonzero(dom_html5_serializes_as_void(node) as ::core::ffi::c_int)
    {
        return SUCCESS;
    }
    let mut children: xmlNodePtr = php_dom_retrieve_templated_content(
        (*ctx).private_data,
        node,
    );
    if php_zend_type_core::ptr_is_absent(children.is_null()) {
        children = (*node).children as xmlNodePtr;
    }
    return dom_html5_serialize_node(ctx, children as *const xmlNode, node);
}
#[no_mangle]
pub unsafe extern "C" fn dom_html5_serialize_outer(
    mut ctx: *mut dom_html5_serialize_context,
    mut node: *const xmlNode,
) -> zend_result {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_FRAG_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = (*node).children;
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            return SUCCESS;
        }
        return dom_html5_serialize_node(ctx, node, (*node).parent);
    } else {
        let mut old_next: xmlNodePtr = (*node).next as xmlNodePtr;
        let ref mut fresh0 = (*(node as xmlNodePtr)).next;
        *fresh0 = ::core::ptr::null_mut::<_xmlNode>();
        let mut result: zend_result = dom_html5_serialize_node(
            ctx,
            node,
            (*node).parent,
        );
        let ref mut fresh1 = (*(node as xmlNodePtr)).next;
        *fresh1 = old_next as *mut _xmlNode;
        return result;
    };
}
#[inline(always)]
unsafe extern "C" fn dom_local_name_compare_ex(
    mut node: *const xmlNode,
    mut tag: *const ::core::ffi::c_char,
    mut tag_length: size_t,
    mut name_length: size_t,
) -> bool {
    return name_length == tag_length
        && memcmp(
            (*node).name as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            tag as *const ::core::ffi::c_void,
            name_length.wrapping_add(1 as size_t),
        ) == 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
