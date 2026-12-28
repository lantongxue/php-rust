pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _xmlDict = php_xml_layout::XmlDict;
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
    fn xmlFreeNode(cur: xmlNodePtr);
    fn php_libxml_set_old_ns(doc: xmlDocPtr, ns: xmlNsPtr);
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
pub type php_libxml_private_data_header = php_xml_layout::PhpLibxmlPrivateDataHeader<xmlNodePtr>;
pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const LIBXML_NS_TAG_HOOK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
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
unsafe extern "C" fn php_dom_libxml_private_data_destroy(
    mut header: *mut php_libxml_private_data_header,
) {
    php_dom_private_data_destroy(header as *mut php_dom_private_data);
}
unsafe extern "C" fn php_dom_libxml_private_data_ns_hook(
    mut header: *mut php_libxml_private_data_header,
    mut node: xmlNodePtr,
) {
    php_dom_remove_templated_content(
        header as *mut php_dom_private_data,
        node as *const xmlNode,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_private_data_header(
    mut private_data: *mut php_dom_private_data,
) -> *mut php_libxml_private_data_header {
    return if php_zend_type_core::ptr_is_absent(private_data.is_null()) {
        ::core::ptr::null_mut::<php_libxml_private_data_header>()
    } else {
        &raw mut (*private_data).header
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_mapper_from_private(
    mut private_data: *mut php_dom_private_data,
) -> *mut php_dom_libxml_ns_mapper {
    return if php_zend_type_core::ptr_is_absent(private_data.is_null()) {
        ::core::ptr::null_mut::<php_dom_libxml_ns_mapper>()
    } else {
        &raw mut (*private_data).ns_mapper
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_private_data_create() -> *mut php_dom_private_data {
    let mut private_data: *mut php_dom_private_data = (if false {
        if ::core::mem::size_of::<php_dom_private_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_dom_private_data>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_dom_private_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_dom_private_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_dom_private_data>() as size_t)
    }) as *mut php_dom_private_data;
    (*private_data).header.dtor = Some(
        php_dom_libxml_private_data_destroy
            as unsafe extern "C" fn(*mut php_libxml_private_data_header) -> (),
    ) as Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>;
    (*private_data).header.ns_hook = Some(
        php_dom_libxml_private_data_ns_hook
            as unsafe extern "C" fn(
                *mut php_libxml_private_data_header,
                xmlNodePtr,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
        >;
    (*private_data).ns_mapper.html_ns = ::core::ptr::null_mut::<xmlNs>();
    (*private_data).ns_mapper.prefixless_xmlns_ns = ::core::ptr::null_mut::<xmlNs>();
    _zend_hash_init(
        &raw mut (*private_data).ns_mapper.uri_to_prefix_map,
        0 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        false,
    );
    (*private_data).template_fragments = ::core::ptr::null_mut::<HashTable>();
    return private_data;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_private_data_destroy(
    mut data: *mut php_dom_private_data,
) {
    zend_hash_destroy(&raw mut (*data).ns_mapper.uri_to_prefix_map);
    if php_zend_type_core::ptr_is_present((*data).template_fragments.is_null()) {
        let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        let mut __ht: *const HashTable = (*data).template_fragments;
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
            if false
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
            {
                node = (*_z).value.ptr as xmlNodePtr;
                xmlFreeNode(node);
            }
            _p = _p.offset(1);
        }
        zend_hash_destroy((*data).template_fragments);
        if false {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*data).template_fragments as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    (*data).template_fragments as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*data).template_fragments as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*data).template_fragments as *mut ::core::ffi::c_void);
        }
    }
    _efree(data as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_remove_templated_content_in_subtree(
    mut private_data: *mut php_dom_private_data,
    mut base: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_absent((*private_data).template_fragments.is_null()) {
        return;
    }
    if zend_hash_num_elements((*private_data).template_fragments) > 0 as uint32_t {
        let mut current: xmlNodePtr = (*base).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(current.is_null()) {
            if (*current).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                php_dom_remove_templated_content(
                    private_data,
                    current as *const xmlNode,
                );
            }
            current = php_dom_next_in_tree_order(
                current as *const xmlNode,
                base as *const xmlNode,
            );
        }
    }
}
unsafe extern "C" fn php_dom_free_templated_content(
    mut private_data: *mut php_dom_private_data,
    mut base: xmlNodePtr,
) {
    php_dom_remove_templated_content_in_subtree(private_data, base);
    xmlFreeNode(base);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_add_templated_content(
    mut private_data: *mut php_dom_private_data,
    mut template_node: *const xmlNode,
    mut fragment: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_absent((*private_data).template_fragments.is_null()) {
        (*private_data).template_fragments = (if false {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*private_data).template_fragments,
            0 as uint32_t,
            None,
            false,
        );
        zend_hash_real_init_mixed((*private_data).template_fragments);
    }
    zend_hash_index_add_new_ptr(
        (*private_data).template_fragments,
        dom_mangle_pointer_for_key(template_node as *const ::core::ffi::c_void)
            as zend_ulong,
        fragment as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_retrieve_templated_content(
    mut private_data: *mut php_dom_private_data,
    mut template_node: *const xmlNode,
) -> xmlNodePtr {
    if php_zend_type_core::ptr_is_absent((*private_data).template_fragments.is_null()) {
        return ::core::ptr::null_mut::<xmlNode>();
    }
    return zend_hash_index_find_ptr(
        (*private_data).template_fragments,
        dom_mangle_pointer_for_key(template_node as *const ::core::ffi::c_void)
            as zend_ulong,
    ) as xmlNodePtr;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ensure_templated_content(
    mut private_data: *mut php_dom_private_data,
    mut template_node: xmlNodePtr,
) -> xmlNodePtr {
    let mut result: xmlNodePtr = php_dom_retrieve_templated_content(
        private_data,
        template_node as *const xmlNode,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        result = xmlNewDocFragment((*template_node).doc as xmlDocPtr);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            (*result).parent = template_node as *mut _xmlNode;
            dom_add_element_ns_hook(private_data, template_node);
            php_dom_add_templated_content(
                private_data,
                template_node as *const xmlNode,
                result,
            );
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_remove_templated_content(
    mut private_data: *mut php_dom_private_data,
    mut template_node: *const xmlNode,
) {
    if php_zend_type_core::ptr_is_present((*private_data).template_fragments.is_null()) {
        let mut zv: *mut zval = zend_hash_index_find(
            (*private_data).template_fragments,
            dom_mangle_pointer_for_key(template_node as *const ::core::ffi::c_void)
                as zend_ulong,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(zv.is_null()) {
            let mut node: xmlNodePtr = (*zv).value.ptr as xmlNodePtr;
            let mut bucket: *mut Bucket = zv as *mut Bucket;
            zend_hash_del_bucket((*private_data).template_fragments, bucket);
            php_dom_free_templated_content(private_data, node);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_get_template_count(
    mut private_data: *const php_dom_private_data,
) -> uint32_t {
    if php_zend_type_core::ptr_is_present((*private_data).template_fragments.is_null()) {
        return zend_hash_num_elements((*private_data).template_fragments)
    } else {
        return 0 as uint32_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_add_element_ns_hook(
    mut private_data: *mut php_dom_private_data,
    mut element: xmlNodePtr,
) {
    let mut ns: xmlNsPtr = (if true {
        __zend_malloc(::core::mem::size_of::<xmlNs>() as size_t)
    } else if false {
        if ::core::mem::size_of::<xmlNs>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<xmlNs>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<xmlNs>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<xmlNs>() as size_t)
    }) as xmlNsPtr;
    memset(
        ns as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*ns).prefix = xmlStrdup((*(*element).ns).prefix);
    (*ns).href = xmlStrdup((*(*element).ns).href);
    (*ns).type_0 = XML_NAMESPACE_DECL;
    (*ns)._private = (private_data as uintptr_t | LIBXML_NS_TAG_HOOK as uintptr_t)
        as *mut ::core::ffi::c_void;
    (*element).ns = ns as *mut xmlNs;
    php_libxml_set_old_ns((*element).doc as xmlDocPtr, ns);
}
#[inline(always)]
unsafe extern "C" fn dom_mangle_pointer_for_key(
    mut ptr: *const ::core::ffi::c_void,
) -> zend_long {
    let mut value: zend_ulong = ptr as uintptr_t as zend_ulong;
    let rol_amount: size_t = (if SIZEOF_ZEND_LONG == 8 as ::core::ffi::c_int {
        4 as ::core::ffi::c_int
    } else {
        3 as ::core::ffi::c_int
    }) as size_t;
    return (value >> rol_amount
        | value
            << (::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(rol_amount as usize)) as zend_long;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
