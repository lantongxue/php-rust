//! Canonical DOM/libxml inline helpers, defined once.
//!
//! Every translated TU used to carry its own private copy of
//! these `static inline` helpers from ext/dom and ext/libxml
//! headers. TUs now `use` the single definition here instead.
//!
//! This is an FFI quarantine crate, not a forbid(unsafe_code)
//! core: the bodies dereference raw pointers exactly like the
//! TU copies did. Layout types come from php-zend-layout and
//! php-xml-layout. Semantics are the majority TU body verbatim.

#![allow(non_camel_case_types, dead_code, non_snake_case)]

pub fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .wrapping_offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
    }

pub fn php_dom_follow_spec_doc_ref(
    mut document: *const php_libxml_ref_obj,
) -> bool {
    {
    return php_zend_type_core::ptr_is_present(document.is_null())
        && php_zend_helpers::ptr_mut_c(document).class_type() as ::core::ffi::c_int
            == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
    }
}

pub fn php_dom_follow_spec_intern(mut intern: *const dom_object) -> bool {
    {
    return php_dom_follow_spec_doc_ref(php_zend_helpers::ptr_mut_c(intern).document);
    }
}

pub fn dom_minimum_modification_nr_since_parsing(
    doc_ptr: &mut php_libxml_ref_obj,
) -> size_t {
    return (if (*doc_ptr).class_type() as ::core::ffi::c_int
        == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int
    {
        1 as ::core::ffi::c_int
    } else {
        2 as ::core::ffi::c_int
    }) as size_t;
}

pub fn php_dom_follow_spec_node(mut node: *const xmlNode) -> bool {
    unsafe {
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
}

pub fn php_libxml_invalidate_cache_tag(
    cache_tag: &mut php_libxml_cache_tag,
) {
    (*cache_tag).modification_nr = (*cache_tag).modification_nr.wrapping_add(1);
}

pub fn php_libxml_invalidate_node_list_cache(
    mut doc_ptr: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_present(doc_ptr.is_null()) {
        php_libxml_invalidate_cache_tag(&mut php_zend_helpers::ptr_mut(doc_ptr).cache_tag);
    }
    }

pub fn php_libxml_invalidate_node_list_cache_from_doc(
    mut docp: xmlDocPtr,
) {
    if php_zend_type_core::ptr_is_present(docp.is_null()) && php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(docp)._private.is_null()) {
        let mut node_private: *mut php_libxml_node_ptr = php_zend_helpers::ptr_mut(docp)._private
            as *mut php_libxml_node_ptr;
        let mut object_private: *mut php_libxml_node_object = php_zend_helpers::ptr_mut(node_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present(object_private.is_null()) {
            php_libxml_invalidate_node_list_cache(php_zend_helpers::ptr_mut(object_private).document);
        }
    }
    }

pub fn php_libxml_sanitize_parse_ctxt_options(mut ctxt: xmlParserCtxtPtr) {
    unsafe {
    (*ctxt).loadsubset = 0 as ::core::ffi::c_int;
    (*ctxt).validate = 0 as ::core::ffi::c_int;
    (*ctxt).pedantic = 0 as ::core::ffi::c_int;
    (*ctxt).replaceEntities = 0 as ::core::ffi::c_int;
    (*ctxt).linenumbers = 0 as ::core::ffi::c_int;
    (*ctxt).keepBlanks = 1 as ::core::ffi::c_int;
    (*ctxt).options = 0 as ::core::ffi::c_int;
    }
}

pub fn php_dom_next_in_tree_order(
    mut nodep: *const xmlNode,
    mut basep: *const xmlNode,
) -> xmlNodePtr {
    unsafe {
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
}

pub fn dom_get_node_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_node_class_entry.get()
    } else {
        dom_node_class_entry.get()
    };
    }

pub fn php_dom_get_private_data(
    mut intern: *mut dom_object,
) -> *mut php_dom_private_data {
    return php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(intern).document).private_data as *mut php_dom_private_data;
    }

pub fn php_libxml_node_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_libxml_node_object {
    {
    return (obj as *mut ::core::ffi::c_char)
        .wrapping_offset(-(php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(obj).handlers).offset as isize)) as *mut php_libxml_node_object;
    }
}

// support decls copied from TU definitions (round 114)
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
pub type dom_object = _dom_object;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
pub type php_libxml_cache_tag = php_xml_layout::PhpLibxmlCacheTag;
pub type php_libxml_node_object = _php_libxml_node_object;
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
pub type size_t = usize;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlNode = _xmlNode;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type zend_object = php_zend_layout::NominalObject;
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub type _dom_object = php_zend_layout::DomObject<php_libxml_ref_obj, HashTable, zend_object>;
pub type HashTable = php_zend_layout::NominalArray;
pub type php_libxml_private_data_header = php_xml_layout::PhpLibxmlPrivateDataHeader<xmlNodePtr>;
pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
pub type _php_libxml_node_object = php_zend_layout::PhpLibxmlNodeObject<php_libxml_node_ptr, php_libxml_ref_obj, zend_object>;
pub type _php_libxml_node_ptr = php_zend_layout::PhpLibxmlNodePtr<xmlNodePtr>;
pub type _php_libxml_ref_obj = php_xml_layout::PhpLibxmlRefObj<libxml_doc_props, php_libxml_private_data_header, php_libxml_document_handlers>;
pub type xmlDoc = _xmlDoc;
pub type _xmlNode = php_xml_layout::XmlNode<_xmlDoc, _xmlAttr>;
pub type xmlParserCtxt = _xmlParserCtxt;
pub type xmlNsPtr = *mut xmlNs;
pub type libxml_doc_props = _libxml_doc_props;
pub type php_libxml_document_handlers = php_xml_layout::PhpLibxmlDocumentHandlers<xmlDocPtr, xmlNodePtr, zend_string>;
pub type _xmlDoc = php_xml_layout::XmlDoc<_xmlDict>;
pub type _xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
pub type _xmlParserCtxt = php_xml_layout::Xmlparserctxt<_xmlSAXHandler, xmlDocPtr, xmlChar, xmlParserInputPtr, xmlNodePtr, xmlParserNodeInfoSeq, xmlValidCtxt, xmlParserInputState, xmlDictPtr, xmlStartTag, xmlHashTablePtr, xmlAttrPtr, xmlError, xmlParserMode, xmlParserNodeInfo>;
pub type xmlNs = _xmlNs;
pub type _libxml_doc_props = php_xml_layout::LibxmlDocProps<HashTable>;
pub type zend_string = _zend_string;
pub type _xmlDict = php_xml_layout::XmlDict;
pub type _xmlSAXHandler = php_xml_layout::Xmlsaxhandler<internalSubsetSAXFunc, isStandaloneSAXFunc, hasInternalSubsetSAXFunc, hasExternalSubsetSAXFunc, resolveEntitySAXFunc, getEntitySAXFunc, entityDeclSAXFunc, notationDeclSAXFunc, attributeDeclSAXFunc, elementDeclSAXFunc, unparsedEntityDeclSAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, endDocumentSAXFunc, startElementSAXFunc, endElementSAXFunc, referenceSAXFunc, charactersSAXFunc, ignorableWhitespaceSAXFunc, processingInstructionSAXFunc, commentSAXFunc, warningSAXFunc, errorSAXFunc, fatalErrorSAXFunc, getParameterEntitySAXFunc, cdataBlockSAXFunc, externalSubsetSAXFunc, startElementNsSAX2Func, endElementNsSAX2Func, xmlStructuredErrorFunc>;
pub type xmlChar = ::core::ffi::c_uchar;
pub type xmlParserInputPtr = *mut xmlParserInput;
pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
pub type xmlValidCtxt = _xmlValidCtxt;
pub type xmlParserInputState = ::core::ffi::c_int;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlStartTag = _xmlStartTag;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlError = _xmlError;
pub type xmlParserMode = ::core::ffi::c_uint;
pub type xmlParserNodeInfo = _xmlParserNodeInfo;
pub type _xmlNs = php_xml_layout::XmlNs<_xmlDoc>;
pub type _zend_string = php_zend_layout::ZendString;
pub type internalSubsetSAXFunc = php_zend_layout::InternalSubsetSAXFunc<xmlChar>;
pub type isStandaloneSAXFunc = php_zend_layout::IsStandaloneSAXFunc;
pub type hasInternalSubsetSAXFunc = php_zend_layout::HasInternalSubsetSAXFunc;
pub type hasExternalSubsetSAXFunc = php_zend_layout::HasExternalSubsetSAXFunc;
pub type resolveEntitySAXFunc = php_zend_layout::ResolveEntitySAXFunc<xmlChar, xmlParserInputPtr>;
pub type getEntitySAXFunc = php_zend_layout::GetEntitySAXFunc<xmlChar, xmlEntityPtr>;
pub type entityDeclSAXFunc = php_zend_layout::EntityDeclSAXFunc<xmlChar>;
pub type notationDeclSAXFunc = php_zend_layout::NotationDeclSAXFunc<xmlChar>;
pub type attributeDeclSAXFunc = php_zend_layout::AttributeDeclSAXFunc<xmlChar, xmlEnumerationPtr>;
pub type elementDeclSAXFunc = php_zend_layout::ElementDeclSAXFunc<xmlChar, xmlElementContentPtr>;
pub type unparsedEntityDeclSAXFunc = php_zend_layout::UnparsedEntityDeclSAXFunc<xmlChar>;
pub type setDocumentLocatorSAXFunc = php_zend_layout::SetDocumentLocatorSAXFunc<xmlSAXLocatorPtr>;
pub type startDocumentSAXFunc = php_zend_layout::StartDocumentSAXFunc;
pub type endDocumentSAXFunc = php_zend_layout::EndDocumentSAXFunc;
pub type startElementSAXFunc = php_zend_layout::StartElementSAXFunc<xmlChar>;
pub type endElementSAXFunc = php_zend_layout::EndElementSAXFunc<xmlChar>;
pub type referenceSAXFunc = php_zend_layout::ReferenceSAXFunc<xmlChar>;
pub type charactersSAXFunc = php_zend_layout::CharactersSAXFunc<xmlChar>;
pub type ignorableWhitespaceSAXFunc = php_zend_layout::IgnorableWhitespaceSAXFunc<xmlChar>;
pub type processingInstructionSAXFunc = php_zend_layout::ProcessingInstructionSAXFunc<xmlChar>;
pub type commentSAXFunc = php_zend_layout::CommentSAXFunc<xmlChar>;
pub type warningSAXFunc = php_zend_layout::WarningSAXFunc;
pub type errorSAXFunc = php_zend_layout::ErrorSAXFunc;
pub type fatalErrorSAXFunc = php_zend_layout::FatalErrorSAXFunc;
pub type getParameterEntitySAXFunc = php_zend_layout::GetParameterEntitySAXFunc<xmlChar, xmlEntityPtr>;
pub type cdataBlockSAXFunc = php_zend_layout::CdataBlockSAXFunc<xmlChar>;
pub type externalSubsetSAXFunc = php_zend_layout::ExternalSubsetSAXFunc<xmlChar>;
pub type startElementNsSAX2Func = php_zend_layout::StartElementNsSAX2Func<xmlChar>;
pub type endElementNsSAX2Func = php_zend_layout::EndElementNsSAX2Func<xmlChar>;
pub type xmlStructuredErrorFunc = php_zend_layout::XmlStructuredErrorFunc<xmlErrorPtr>;
pub type xmlParserInput = _xmlParserInput;
pub type _xmlParserNodeInfoSeq = php_xml_layout::Xmlparsernodeinfoseq<xmlParserNodeInfo>;
pub type _xmlValidCtxt = php_xml_layout::Xmlvalidctxt<xmlValidityErrorFunc, xmlValidityWarningFunc, xmlNodePtr, xmlDocPtr, xmlValidState, xmlAutomataPtr, xmlAutomataStatePtr>;
pub type xmlDict = _xmlDict;
pub type _xmlStartTag = php_xml_layout::Xmlstarttag;
pub type xmlHashTable = _xmlHashTable;
pub type xmlAttr = _xmlAttr;
pub type _xmlError = php_xml_layout::Xmlerror<xmlErrorLevel>;
pub type _xmlParserNodeInfo = php_xml_layout::Xmlparsernodeinfo<_xmlNode>;
pub type IsStandaloneSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type HasInternalSubsetSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type HasExternalSubsetSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type xmlEntityPtr = *mut xmlEntity;
pub type xmlEnumerationPtr = *mut xmlEnumeration;
pub type xmlElementContentPtr = *mut xmlElementContent;
pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
pub type StartDocumentSAXFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type EndDocumentSAXFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type WarningSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type ErrorSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type FatalErrorSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type xmlErrorPtr = *mut xmlError;
pub type _xmlParserInput = php_xml_layout::Xmlparserinput<xmlParserInputBufferPtr, xmlChar, xmlParserInputDeallocate, xmlEntityPtr>;
pub type xmlValidityErrorFunc = php_zend_layout::XmlValidityErrorFunc;
pub type xmlValidityWarningFunc = php_zend_layout::XmlValidityWarningFunc;
pub type xmlValidState = _xmlValidState;
pub type xmlAutomataPtr = *mut xmlAutomata;
pub type xmlAutomataStatePtr = *mut xmlAutomataState;
pub type _xmlHashTable = php_xml_layout::Xmlhashtable;
pub type xmlErrorLevel = ::core::ffi::c_uint;
pub type xmlEntity = _xmlEntity;
pub type xmlEnumeration = _xmlEnumeration;
pub type xmlElementContent = _xmlElementContent;
pub type xmlSAXLocator = _xmlSAXLocator;
pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
pub type xmlParserInputDeallocate = php_zend_layout::XmlParserInputDeallocate<xmlChar>;
pub type XmlValidityErrorFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type XmlValidityWarningFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type _xmlValidState = php_xml_layout::Xmlvalidstate;
pub type xmlAutomata = _xmlAutomata;
pub type xmlAutomataState = _xmlAutomataState;
pub type _xmlEntity = php_xml_layout::Xmlentity<xmlElementType, xmlChar, _xmlNode, _xmlDtd, _xmlDoc, xmlEntityType>;
pub type _xmlEnumeration = php_xml_layout::Xmlenumeration<xmlChar>;
pub type _xmlElementContent = php_xml_layout::Xmlelementcontent<xmlElementContentType, xmlElementContentOccur, xmlChar>;
pub type _xmlSAXLocator = php_xml_layout::Xmlsaxlocator<xmlChar>;
pub type xmlParserInputBuffer = _xmlParserInputBuffer;
pub type _xmlAutomata = php_xml_layout::Xmlautomata;
pub type _xmlAutomataState = php_xml_layout::Xmlautomatastate;
pub type xmlElementType = xmlNsType;
pub type _xmlDtd = php_xml_layout::XmlDtd<_xmlNode, _xmlDoc>;
pub type xmlEntityType = ::core::ffi::c_uint;
pub type xmlElementContentType = ::core::ffi::c_uint;
pub type xmlElementContentOccur = ::core::ffi::c_uint;
pub type _xmlParserInputBuffer = php_xml_layout::Xmlparserinputbuffer<xmlInputReadCallback, xmlInputCloseCallback, xmlCharEncodingHandlerPtr, xmlBufPtr>;
pub type xmlNsType = ::core::ffi::c_uint;
pub type xmlInputReadCallback = php_zend_layout::XmlInputReadCallback;
pub type xmlInputCloseCallback = php_zend_layout::XmlInputCloseCallback;
pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
pub type xmlBufPtr = *mut xmlBuf;
pub type XmlInputReadCallback = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_char, core::ffi::c_int, core::ffi::c_int>;
pub type XmlInputCloseCallback = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
pub type xmlBuf = _xmlBuf;
pub type _xmlCharEncodingHandler = php_xml_layout::Xmlcharencodinghandler<xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, iconv_t, uconv_t>;
pub type _xmlBuf = php_xml_layout::Xmlbuf;
pub type xmlCharEncodingInputFunc = php_zend_layout::XmlCharEncodingInputFunc;
pub type xmlCharEncodingOutputFunc = php_zend_layout::XmlCharEncodingOutputFunc;
pub type iconv_t = *mut ::core::ffi::c_void;
pub type uconv_t = _uconv_t;
pub type XmlCharEncodingInputFunc = OptRustFn4<*mut core::ffi::c_uchar, *mut core::ffi::c_int, *const core::ffi::c_uchar, *mut core::ffi::c_int, core::ffi::c_int>;
pub type XmlCharEncodingOutputFunc = OptRustFn4<*mut core::ffi::c_uchar, *mut core::ffi::c_int, *const core::ffi::c_uchar, *mut core::ffi::c_int, core::ffi::c_int>;
pub type _uconv_t = php_zend_layout::Uconv<UConverter, UChar>;
pub type UConverter = php_zend_layout::Uconverter;
pub type UChar = uint16_t;
pub type uint16_t = __uint16_t;
pub type __uint16_t = u16;
use php_zend_core::zend::zend_throw_error;
use php_zend_layout::{OptRustFn1, OptRustFn3, OptRustFn4};
pub static dom_node_class_entry: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static dom_modern_node_class_entry: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
