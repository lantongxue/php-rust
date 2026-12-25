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
extern "C" {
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
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrndup(cur: *const xmlChar, len: ::core::ffi::c_int) -> *mut xmlChar;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrncat(
        cur: *mut xmlChar,
        add: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> *mut xmlChar;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlStopParser(ctxt: xmlParserCtxtPtr);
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
    fn xmlGetPredefinedEntity(name: *const xmlChar) -> xmlEntityPtr;
    fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
    fn xmlCtxtGetLastError(ctx: *mut ::core::ffi::c_void) -> xmlErrorPtr;
    static mut xmlMalloc: xmlMallocFunc;
    static mut xmlFree: xmlFreeFunc;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type uint16_t = __uint16_t;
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
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type xmlMallocFunc = Option<
    unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
>;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const XML_PARSE_BIG_LINES: C2RustUnnamed = 4194304;
pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed = 2097152;
pub const XML_PARSE_OLDSAX: C2RustUnnamed = 1048576;
pub const XML_PARSE_HUGE: C2RustUnnamed = 524288;
pub const XML_PARSE_NOBASEFIX: C2RustUnnamed = 262144;
pub const XML_PARSE_OLD10: C2RustUnnamed = 131072;
pub const XML_PARSE_COMPACT: C2RustUnnamed = 65536;
pub const XML_PARSE_NOXINCNODE: C2RustUnnamed = 32768;
pub const XML_PARSE_NOCDATA: C2RustUnnamed = 16384;
pub const XML_PARSE_NSCLEAN: C2RustUnnamed = 8192;
pub const XML_PARSE_NODICT: C2RustUnnamed = 4096;
pub const XML_PARSE_NONET: C2RustUnnamed = 2048;
pub const XML_PARSE_XINCLUDE: C2RustUnnamed = 1024;
pub const XML_PARSE_SAX1: C2RustUnnamed = 512;
pub const XML_PARSE_NOBLANKS: C2RustUnnamed = 256;
pub const XML_PARSE_PEDANTIC: C2RustUnnamed = 128;
pub const XML_PARSE_NOWARNING: C2RustUnnamed = 64;
pub const XML_PARSE_NOERROR: C2RustUnnamed = 32;
pub const XML_PARSE_DTDVALID: C2RustUnnamed = 16;
pub const XML_PARSE_DTDATTR: C2RustUnnamed = 8;
pub const XML_PARSE_DTDLOAD: C2RustUnnamed = 4;
pub const XML_PARSE_NOENT: C2RustUnnamed = 2;
pub const XML_PARSE_RECOVER: C2RustUnnamed = 1;
pub type XML_Char = xmlChar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XML_Parser_Struct {
    pub use_namespace: ::core::ffi::c_int,
    pub _ns_separator: *mut xmlChar,
    pub user: *mut ::core::ffi::c_void,
    pub parser: xmlParserCtxtPtr,
    pub h_start_element: XML_StartElementHandler,
    pub h_end_element: XML_EndElementHandler,
    pub h_cdata: XML_CharacterDataHandler,
    pub h_pi: XML_ProcessingInstructionHandler,
    pub h_comment: XML_CommentHandler,
    pub h_default: XML_DefaultHandler,
    pub h_unparsed_entity_decl: XML_UnparsedEntityDeclHandler,
    pub h_notation_decl: XML_NotationDeclHandler,
    pub h_external_entity_ref: XML_ExternalEntityRefHandler,
    pub h_start_ns: XML_StartNamespaceDeclHandler,
    pub h_end_ns: XML_EndNamespaceDeclHandler,
}
pub type XML_EndNamespaceDeclHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_StartNamespaceDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_ExternalEntityRefHandler = Option<
    unsafe extern "C" fn(
        XML_Parser,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> ::core::ffi::c_int,
>;
pub type XML_Parser = *mut XML_Parser_Struct;
pub type XML_NotationDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_UnparsedEntityDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_DefaultHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type XML_CommentHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_ProcessingInstructionHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_CharacterDataHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type XML_EndElementHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_StartElementHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *mut *const XML_Char,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XML_Memory_Handling_Suite {
    pub malloc_fcn: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub realloc_fcn: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub free_fcn: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
}
pub type XML_Error = ::core::ffi::c_uint;
pub const XML_ERROR_CANT_CHANGE_FEATURE_ONCE_PARSING: XML_Error = 26;
pub const XML_ERROR_FEATURE_REQUIRES_XML_DTD: XML_Error = 25;
pub const XML_ERROR_ENTITY_DECLARED_IN_PE: XML_Error = 24;
pub const XML_ERROR_UNEXPECTED_STATE: XML_Error = 23;
pub const XML_ERROR_NOT_STANDALONE: XML_Error = 22;
pub const XML_ERROR_EXTERNAL_ENTITY_HANDLING: XML_Error = 21;
pub const XML_ERROR_UNCLOSED_CDATA_SECTION: XML_Error = 20;
pub const XML_ERROR_INCORRECT_ENCODING: XML_Error = 19;
pub const XML_ERROR_UNKNOWN_ENCODING: XML_Error = 18;
pub const XML_ERROR_MISPLACED_XML_PI: XML_Error = 17;
pub const XML_ERROR_ATTRIBUTE_EXTERNAL_ENTITY_REF: XML_Error = 16;
pub const XML_ERROR_BINARY_ENTITY_REF: XML_Error = 15;
pub const XML_ERROR_BAD_CHAR_REF: XML_Error = 14;
pub const XML_ERROR_ASYNC_ENTITY: XML_Error = 13;
pub const XML_ERROR_RECURSIVE_ENTITY_REF: XML_Error = 12;
pub const XML_ERROR_UNDEFINED_ENTITY: XML_Error = 11;
pub const XML_ERROR_PARAM_ENTITY_REF: XML_Error = 10;
pub const XML_ERROR_JUNK_AFTER_DOC_ELEMENT: XML_Error = 9;
pub const XML_ERROR_DUPLICATE_ATTRIBUTE: XML_Error = 8;
pub const XML_ERROR_TAG_MISMATCH: XML_Error = 7;
pub const XML_ERROR_PARTIAL_CHAR: XML_Error = 6;
pub const XML_ERROR_UNCLOSED_TOKEN: XML_Error = 5;
pub const XML_ERROR_INVALID_TOKEN: XML_Error = 4;
pub const XML_ERROR_NO_ELEMENTS: XML_Error = 3;
pub const XML_ERROR_SYNTAX: XML_Error = 2;
pub const XML_ERROR_NO_MEMORY: XML_Error = 1;
pub const XML_ERROR_NONE: XML_Error = 0;
pub const XML_SAX2_MAGIC: ::core::ffi::c_uint = 0xdeedbeaf as ::core::ffi::c_uint;
unsafe extern "C" fn qualify_namespace(
    mut parser: XML_Parser,
    mut name: *const xmlChar,
    mut URI: *const xmlChar,
    mut qualified: *mut *mut xmlChar,
) {
    if php_zend_type_core::ptr_is_present(URI.is_null()) {
        *qualified = xmlStrdup(URI);
        *qualified = xmlStrncat(
            *qualified,
            (*parser)._ns_separator,
            1 as ::core::ffi::c_int,
        );
        *qualified = xmlStrncat(*qualified, name, xmlStrlen(name));
    } else {
        *qualified = xmlStrdup(name);
    };
}
unsafe extern "C" fn start_element_emit_default(mut parser: XML_Parser) {
    if (*parser).h_default.is_some() {
        let mut cur: *const xmlChar = (*(*(*parser).parser).input).cur;
        let mut end: *const xmlChar = cur;
        let mut base: *const xmlChar = (*(*(*parser).parser).input).base;
        while cur > base && *cur as ::core::ffi::c_int != '<' as i32 {
            cur = cur.offset(-1);
        }
        if *end as ::core::ffi::c_int == '/' as i32 {
            let mut tmp: *mut xmlChar = _estrndup(
                cur as *const ::core::ffi::c_char,
                (end.offset_from(cur) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *mut xmlChar;
            *tmp.offset(end.offset_from(cur) as ::core::ffi::c_long as isize) = '>'
                as i32 as xmlChar;
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )(
                (*parser).user,
                tmp,
                (end.offset_from(cur) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as ::core::ffi::c_int,
            );
            _efree(tmp as *mut ::core::ffi::c_void);
        } else {
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )(
                (*parser).user,
                cur as *const XML_Char,
                (end.offset_from(cur) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as ::core::ffi::c_int,
            );
        }
    }
}
unsafe extern "C" fn start_element_handler(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
    mut attributes: *mut *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_start_element.is_none() {
        start_element_emit_default(parser);
        return;
    }
    (*parser)
        .h_start_element
        .expect(
            "non-null function pointer",
        )((*parser).user, name as *const XML_Char, attributes as *mut *const XML_Char);
}
unsafe extern "C" fn start_element_handler_ns(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut nb_namespaces: ::core::ffi::c_int,
    mut namespaces: *mut *const xmlChar,
    mut nb_attributes: ::core::ffi::c_int,
    mut nb_defaulted: ::core::ffi::c_int,
    mut attributes: *mut *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    let mut qualified_name: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut attrs: *mut *mut xmlChar = ::core::ptr::null_mut::<*mut xmlChar>();
    let mut i: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if nb_namespaces > 0 as ::core::ffi::c_int && (*parser).h_start_ns.is_some() {
        i = 0 as ::core::ffi::c_int;
        while i < nb_namespaces {
            (*parser)
                .h_start_ns
                .expect(
                    "non-null function pointer",
                )(
                (*parser).user,
                *namespaces.offset(y as isize) as *const XML_Char,
                *namespaces.offset((y + 1 as ::core::ffi::c_int) as isize)
                    as *const XML_Char,
            );
            y += 2 as ::core::ffi::c_int;
            i += 1 as ::core::ffi::c_int;
        }
        y = 0 as ::core::ffi::c_int;
    }
    if (*parser).h_start_element.is_none() {
        start_element_emit_default(parser);
        return;
    }
    qualify_namespace(parser, name, URI, &raw mut qualified_name);
    if php_zend_type_core::ptr_is_present(attributes.is_null()) {
        let mut qualified_name_attr: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
        attrs = _safe_emalloc(
            nb_attributes as size_t,
            (2 as size_t)
                .wrapping_mul(
                    ::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t,
                ),
            ::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t,
        ) as *mut *mut xmlChar;
        i = 0 as ::core::ffi::c_int;
        while i < nb_attributes {
            if !(*attributes.offset((y + 1 as ::core::ffi::c_int) as isize)).is_null() {
                qualify_namespace(
                    parser,
                    *attributes.offset(y as isize),
                    *attributes.offset((y + 2 as ::core::ffi::c_int) as isize),
                    &raw mut qualified_name_attr,
                );
            } else {
                qualified_name_attr = xmlStrdup(*attributes.offset(y as isize));
            }
            let ref mut fresh0 = *attrs.offset(z as isize);
            *fresh0 = qualified_name_attr;
            let ref mut fresh1 = *attrs.offset((z + 1 as ::core::ffi::c_int) as isize);
            *fresh1 = xmlStrndup(
                *attributes.offset((y + 3 as ::core::ffi::c_int) as isize),
                (*attributes.offset((y + 4 as ::core::ffi::c_int) as isize))
                    .offset_from(
                        *attributes.offset((y + 3 as ::core::ffi::c_int) as isize),
                    ) as ::core::ffi::c_long as ::core::ffi::c_int,
            );
            z += 2 as ::core::ffi::c_int;
            y += 5 as ::core::ffi::c_int;
            i += 1 as ::core::ffi::c_int;
        }
        let ref mut fresh2 = *attrs.offset(z as isize);
        *fresh2 = ::core::ptr::null_mut::<xmlChar>();
    }
    (*parser)
        .h_start_element
        .expect(
            "non-null function pointer",
        )(
        (*parser).user,
        qualified_name as *const XML_Char,
        attrs as *mut *const XML_Char,
    );
    if php_zend_type_core::ptr_is_present(attrs.is_null()) {
        i = 0 as ::core::ffi::c_int;
        while i < z {
            xmlFree
                .expect(
                    "non-null function pointer",
                )(*attrs.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        _efree(attrs as *mut ::core::ffi::c_void);
    }
    xmlFree
        .expect("non-null function pointer")(qualified_name as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn end_element_handler(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_end_element.is_none() {
        if (*parser).h_default.is_some() {
            let mut end_element: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            zend_spprintf(
                &raw mut end_element,
                0 as size_t,
                b"</%s>\0" as *const u8 as *const ::core::ffi::c_char,
                name as *mut ::core::ffi::c_char,
            );
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )(
                (*parser).user,
                end_element as *const XML_Char,
                strlen(end_element) as ::core::ffi::c_int,
            );
            _efree(end_element as *mut ::core::ffi::c_void);
        }
        return;
    }
    (*parser)
        .h_end_element
        .expect("non-null function pointer")((*parser).user, name as *const XML_Char);
}
unsafe extern "C" fn end_element_handler_ns(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
) {
    let mut qualified_name: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_end_element.is_none() {
        if (*parser).h_default.is_some() {
            let mut end_element: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut end_element_len: ::core::ffi::c_int = 0;
            if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                end_element_len = zend_spprintf(
                    &raw mut end_element,
                    0 as size_t,
                    b"</%s:%s>\0" as *const u8 as *const ::core::ffi::c_char,
                    prefix as *mut ::core::ffi::c_char,
                    name as *mut ::core::ffi::c_char,
                ) as ::core::ffi::c_int;
            } else {
                end_element_len = zend_spprintf(
                    &raw mut end_element,
                    0 as size_t,
                    b"</%s>\0" as *const u8 as *const ::core::ffi::c_char,
                    name as *mut ::core::ffi::c_char,
                ) as ::core::ffi::c_int;
            }
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )((*parser).user, end_element as *const XML_Char, end_element_len);
            _efree(end_element as *mut ::core::ffi::c_void);
        }
        return;
    }
    qualify_namespace(parser, name, URI, &raw mut qualified_name);
    (*parser)
        .h_end_element
        .expect(
            "non-null function pointer",
        )((*parser).user, qualified_name as *const XML_Char);
    xmlFree
        .expect("non-null function pointer")(qualified_name as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cdata_handler(
    mut user: *mut ::core::ffi::c_void,
    mut cdata: *const xmlChar,
    mut cdata_len: ::core::ffi::c_int,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_cdata.is_none() {
        if (*parser).h_default.is_some() {
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )((*parser).user, cdata as *const XML_Char, cdata_len);
        }
        return;
    }
    (*parser)
        .h_cdata
        .expect(
            "non-null function pointer",
        )((*parser).user, cdata as *const XML_Char, cdata_len);
}
unsafe extern "C" fn pi_handler(
    mut user: *mut ::core::ffi::c_void,
    mut target: *const xmlChar,
    mut data: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_pi.is_none() {
        if (*parser).h_default.is_some() {
            let mut full_pi: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            zend_spprintf(
                &raw mut full_pi,
                0 as size_t,
                b"<?%s %s?>\0" as *const u8 as *const ::core::ffi::c_char,
                target as *mut ::core::ffi::c_char,
                data as *mut ::core::ffi::c_char,
            );
            (*parser)
                .h_default
                .expect(
                    "non-null function pointer",
                )(
                (*parser).user,
                full_pi as *const XML_Char,
                strlen(full_pi) as ::core::ffi::c_int,
            );
            _efree(full_pi as *mut ::core::ffi::c_void);
        }
        return;
    }
    (*parser)
        .h_pi
        .expect(
            "non-null function pointer",
        )((*parser).user, target as *const XML_Char, data as *const XML_Char);
}
unsafe extern "C" fn unparsed_entity_decl_handler(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
    mut pub_id: *const xmlChar,
    mut sys_id: *const xmlChar,
    mut notation: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_unparsed_entity_decl.is_none() {
        return;
    }
    (*parser)
        .h_unparsed_entity_decl
        .expect(
            "non-null function pointer",
        )(
        (*parser).user,
        name as *const XML_Char,
        ::core::ptr::null::<XML_Char>(),
        sys_id as *const XML_Char,
        pub_id as *const XML_Char,
        notation as *const XML_Char,
    );
}
unsafe extern "C" fn notation_decl_handler(
    mut user: *mut ::core::ffi::c_void,
    mut notation: *const xmlChar,
    mut pub_id: *const xmlChar,
    mut sys_id: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_notation_decl.is_none() {
        return;
    }
    (*parser)
        .h_notation_decl
        .expect(
            "non-null function pointer",
        )(
        (*parser).user,
        notation as *const XML_Char,
        ::core::ptr::null::<XML_Char>(),
        sys_id as *const XML_Char,
        pub_id as *const XML_Char,
    );
}
unsafe extern "C" fn build_comment(
    mut data: *const xmlChar,
    mut data_len: size_t,
    mut comment: *mut *mut xmlChar,
    mut comment_len: *mut size_t,
) {
    *comment_len = data_len.wrapping_add(7 as size_t);
    *comment = xmlMalloc
        .expect("non-null function pointer")((*comment_len).wrapping_add(1 as size_t))
        as *mut xmlChar;
    memcpy(
        *comment as *mut ::core::ffi::c_void,
        b"<!--\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        4 as size_t,
    );
    memcpy(
        (*comment).offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        data_len,
    );
    memcpy(
        (*comment).offset(4 as ::core::ffi::c_int as isize).offset(data_len as isize)
            as *mut ::core::ffi::c_void,
        b"-->\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        3 as size_t,
    );
    *(*comment).offset(*comment_len as isize) = '\0' as i32 as xmlChar;
}
unsafe extern "C" fn comment_handler(
    mut user: *mut ::core::ffi::c_void,
    mut comment: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_default.is_some() {
        let mut d_comment: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
        let mut d_comment_len: size_t = 0;
        build_comment(
            comment,
            xmlStrlen(comment) as size_t,
            &raw mut d_comment,
            &raw mut d_comment_len,
        );
        (*parser)
            .h_default
            .expect(
                "non-null function pointer",
            )((*parser).user, d_comment, d_comment_len as ::core::ffi::c_int);
        xmlFree
            .expect("non-null function pointer")(d_comment as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn build_entity(
    mut name: *const xmlChar,
    mut len: size_t,
    mut entity: *mut *mut xmlChar,
    mut entity_len: *mut size_t,
) {
    *entity_len = len.wrapping_add(2 as size_t);
    *entity = xmlMalloc
        .expect("non-null function pointer")((*entity_len).wrapping_add(1 as size_t))
        as *mut xmlChar;
    *(*entity).offset(0 as ::core::ffi::c_int as isize) = '&' as i32 as xmlChar;
    memcpy(
        (*entity).offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        name as *const ::core::ffi::c_void,
        len,
    );
    *(*entity).offset(len.wrapping_add(1 as size_t) as isize) = ';' as i32 as xmlChar;
    *(*entity).offset(*entity_len as isize) = '\0' as i32 as xmlChar;
}
unsafe extern "C" fn external_entity_ref_handler(
    mut user: *mut ::core::ffi::c_void,
    mut names: *const xmlChar,
    mut sys_id: *const xmlChar,
    mut pub_id: *const xmlChar,
) {
    let mut parser: XML_Parser = user as XML_Parser;
    if (*parser).h_external_entity_ref.is_none() {
        return;
    }
    if (*parser)
        .h_external_entity_ref
        .expect(
            "non-null function pointer",
        )(
        parser,
        names as *const XML_Char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut XML_Char,
        sys_id as *const XML_Char,
        pub_id as *const XML_Char,
    ) == 0
    {
        xmlStopParser((*parser).parser);
        (*(*parser).parser).errNo = XML_ERROR_EXTERNAL_ENTITY_HANDLING
            as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn get_entity(
    mut user: *mut ::core::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    let mut parser: XML_Parser = user as XML_Parser;
    let mut ret: xmlEntityPtr = ::core::ptr::null_mut::<xmlEntity>();
    if (*(*parser).parser).inSubset == 0 as ::core::ffi::c_int {
        ret = xmlGetPredefinedEntity(name);
        if php_zend_type_core::ptr_is_absent(ret.is_null()) {
            ret = xmlGetDocEntity((*(*parser).parser).myDoc as *const xmlDoc, name);
        }
        if php_zend_type_core::ptr_is_absent(ret.is_null())
            || (*(*parser).parser).instate as ::core::ffi::c_int
                == XML_PARSER_CONTENT as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_absent(ret.is_null())
                || (*ret).etype as ::core::ffi::c_uint
                    == XML_INTERNAL_GENERAL_ENTITY as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                || (*ret).etype as ::core::ffi::c_uint
                    == XML_INTERNAL_PARAMETER_ENTITY as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                || (*ret).etype as ::core::ffi::c_uint
                    == XML_INTERNAL_PREDEFINED_ENTITY as ::core::ffi::c_int
                        as ::core::ffi::c_uint
            {
                if (*parser).h_default.is_some()
                    && !(php_zend_type_core::ptr_is_present(ret.is_null())
                        && (*ret).etype as ::core::ffi::c_uint
                            == XML_INTERNAL_PREDEFINED_ENTITY as ::core::ffi::c_int
                                as ::core::ffi::c_uint && (*parser).h_cdata.is_some())
                {
                    let mut entity: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
                    let mut len: size_t = 0;
                    build_entity(
                        name,
                        xmlStrlen(name) as size_t,
                        &raw mut entity,
                        &raw mut len,
                    );
                    (*parser)
                        .h_default
                        .expect(
                            "non-null function pointer",
                        )(
                        (*parser).user,
                        entity as *const XML_Char,
                        len as ::core::ffi::c_int,
                    );
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(entity as *mut ::core::ffi::c_void);
                } else if (*parser).h_cdata.is_some() && php_zend_type_core::ptr_is_present(ret.is_null()) {
                    (*parser)
                        .h_cdata
                        .expect(
                            "non-null function pointer",
                        )((*parser).user, (*ret).content, xmlStrlen((*ret).content));
                }
            } else if (*ret).etype as ::core::ffi::c_uint
                == XML_EXTERNAL_GENERAL_PARSED_ENTITY as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                external_entity_ref_handler(
                    user,
                    (*ret).name,
                    (*ret).SystemID,
                    (*ret).ExternalID,
                );
            }
        }
    }
    return ret;
}
static mut php_xml_compat_handlers: xmlSAXHandler = unsafe {
    _xmlSAXHandler {
        internalSubset: None,
        isStandalone: None,
        hasInternalSubset: None,
        hasExternalSubset: None,
        resolveEntity: None,
        getEntity: Some(
            get_entity
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                ) -> xmlEntityPtr,
        ),
        entityDecl: None,
        notationDecl: Some(
            notation_decl_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        attributeDecl: None,
        elementDecl: None,
        unparsedEntityDecl: Some(
            unparsed_entity_decl_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        setDocumentLocator: None,
        startDocument: None,
        endDocument: None,
        startElement: Some(
            start_element_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    *mut *const xmlChar,
                ) -> (),
        ),
        endElement: Some(
            end_element_handler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
        ),
        reference: None,
        characters: Some(
            cdata_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        ignorableWhitespace: None,
        processingInstruction: Some(
            pi_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        comment: Some(
            comment_handler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
        ),
        warning: None,
        error: None,
        fatalError: None,
        getParameterEntity: None,
        cdataBlock: Some(
            cdata_handler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        externalSubset: None,
        initialized: XML_SAX2_MAGIC,
        _private: NULL,
        startElementNs: Some(
            start_element_handler_ns
                as unsafe extern "C" fn(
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
        ),
        endElementNs: Some(
            end_element_handler_ns
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        serror: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn php_XML_ParserCreate(
    mut encoding: *const XML_Char,
) -> XML_Parser {
    return php_XML_ParserCreate_MM(
        encoding,
        ::core::ptr::null::<XML_Memory_Handling_Suite>(),
        ::core::ptr::null::<XML_Char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_ParserCreateNS(
    mut encoding: *const XML_Char,
    sep: XML_Char,
) -> XML_Parser {
    let mut tmp: [XML_Char; 2] = [0; 2];
    tmp[0 as ::core::ffi::c_int as usize] = sep;
    tmp[1 as ::core::ffi::c_int as usize] = '\0' as i32 as XML_Char;
    return php_XML_ParserCreate_MM(
        encoding,
        ::core::ptr::null::<XML_Memory_Handling_Suite>(),
        &raw mut tmp as *mut XML_Char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_ParserCreate_MM(
    mut encoding: *const XML_Char,
    mut memsuite: *const XML_Memory_Handling_Suite,
    mut sep: *const XML_Char,
) -> XML_Parser {
    let mut parser: XML_Parser = ::core::ptr::null_mut::<XML_Parser_Struct>();
    parser = (if 0 != 0 {
        if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<XML_Parser_Struct>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<XML_Parser_Struct>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<XML_Parser_Struct>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<XML_Parser_Struct>() as size_t)
    }) as XML_Parser;
    memset(
        parser as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XML_Parser_Struct>() as size_t,
    );
    (*parser).use_namespace = 0 as ::core::ffi::c_int;
    (*parser)._ns_separator = ::core::ptr::null_mut::<xmlChar>();
    (*parser).parser = xmlCreatePushParserCtxt(
        &raw const php_xml_compat_handlers as xmlSAXHandlerPtr,
        parser as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent((*parser).parser.is_null()) {
        _efree(parser as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<XML_Parser_Struct>();
    }
    php_libxml_sanitize_parse_ctxt_options((*parser).parser);
    xmlCtxtUseOptions(
        (*parser).parser,
        XML_PARSE_OLDSAX as ::core::ffi::c_int | XML_PARSE_NOENT as ::core::ffi::c_int,
    );
    (*(*parser).parser).wellFormed = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(sep.is_null()) {
        (*parser).use_namespace = 1 as ::core::ffi::c_int;
        (*parser)._ns_separator = xmlStrdup(sep as *const xmlChar);
    } else {
        (*(*(*parser).parser).sax).initialized = 1 as ::core::ffi::c_uint;
    }
    return parser;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetUserData(
    mut parser: XML_Parser,
    mut user: *mut ::core::ffi::c_void,
) {
    (*parser).user = user;
}
#[no_mangle]
pub unsafe extern "C" fn XML_GetUserData(
    mut parser: XML_Parser,
) -> *mut ::core::ffi::c_void {
    return (*parser).user;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetElementHandler(
    mut parser: XML_Parser,
    mut start: XML_StartElementHandler,
    mut end: XML_EndElementHandler,
) {
    (*parser).h_start_element = start;
    (*parser).h_end_element = end;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetCharacterDataHandler(
    mut parser: XML_Parser,
    mut cdata: XML_CharacterDataHandler,
) {
    (*parser).h_cdata = cdata;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetProcessingInstructionHandler(
    mut parser: XML_Parser,
    mut pi: XML_ProcessingInstructionHandler,
) {
    (*parser).h_pi = pi;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetCommentHandler(
    mut parser: XML_Parser,
    mut comment: XML_CommentHandler,
) {
    (*parser).h_comment = comment;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetDefaultHandler(
    mut parser: XML_Parser,
    mut d: XML_DefaultHandler,
) {
    (*parser).h_default = d;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetUnparsedEntityDeclHandler(
    mut parser: XML_Parser,
    mut unparsed_decl: XML_UnparsedEntityDeclHandler,
) {
    (*parser).h_unparsed_entity_decl = unparsed_decl;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetNotationDeclHandler(
    mut parser: XML_Parser,
    mut notation_decl: XML_NotationDeclHandler,
) {
    (*parser).h_notation_decl = notation_decl;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetExternalEntityRefHandler(
    mut parser: XML_Parser,
    mut ext_entity: XML_ExternalEntityRefHandler,
) {
    (*parser).h_external_entity_ref = ext_entity;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetStartNamespaceDeclHandler(
    mut parser: XML_Parser,
    mut start_ns: XML_StartNamespaceDeclHandler,
) {
    (*parser).h_start_ns = start_ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_SetEndNamespaceDeclHandler(
    mut parser: XML_Parser,
    mut end_ns: XML_EndNamespaceDeclHandler,
) {
    (*parser).h_end_ns = end_ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_Parse(
    mut parser: XML_Parser,
    mut data: *const XML_Char,
    mut data_len: ::core::ffi::c_int,
    mut is_final: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut error: ::core::ffi::c_int = xmlParseChunk(
        (*parser).parser,
        data as *mut ::core::ffi::c_char,
        data_len,
        is_final,
    );
    if php_zend_type_core::value_is_zero(error) {
        let mut error_data: *const xmlError = xmlCtxtGetLastError(
            (*parser).parser as *mut ::core::ffi::c_void,
        ) as *const xmlError;
        return (php_zend_type_core::ptr_is_absent(error_data.is_null())
            || (*error_data).level as ::core::ffi::c_uint
                <= XML_ERR_WARNING as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_GetErrorCode(
    mut parser: XML_Parser,
) -> ::core::ffi::c_int {
    return (*(*parser).parser).errNo;
}
static mut error_mapping: [*const XML_Char; 102] = [
    b"No error\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Internal error\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"No memory\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Invalid document start\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Empty document\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Invalid document end\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Invalid hexadecimal character reference\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"Invalid decimal character reference\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Invalid character reference\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Invalid character\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_CHARREF_AT_EOF\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_CHARREF_IN_PROLOG\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_CHARREF_IN_EPILOG\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_CHARREF_IN_DTD\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITYREF_AT_EOF\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITYREF_IN_PROLOG\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITYREF_IN_EPILOG\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITYREF_IN_DTD\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference at end of document\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference in prolog\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference in epilog\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference: forbidden within markup decl in internal subset\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_ENTITYREF_NO_NAME\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"EntityRef: expecting ';'\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference: no name\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReference: expecting ';'\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Undeclared entity error\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Undeclared entity warning\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Unparsed Entity\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_ENTITY_IS_EXTERNAL\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITY_IS_PARAMETER\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Unknown encoding\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Unsupported encoding\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"String not started expecting ' or \"\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"String not closed expecting \" or '\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Namespace declaration error\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"EntityValue: \" or ' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"EntityValue: \" or ' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"< in attribute\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Attribute not started\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Attribute not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Attribute without value\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Attribute redefined\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"SystemLiteral \" or ' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"SystemLiteral \" or ' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Comment not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Processing Instruction not started\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Processing Instruction not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"NOTATION: Name expected here\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"'>' required to close NOTATION declaration\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"'(' required to start ATTLIST enumeration\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"'(' required to start ATTLIST enumeration\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"MixedContentDecl : '|' or ')*' expected\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_MIXED_NOT_FINISHED\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"ELEMENT in DTD not started\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"ELEMENT in DTD not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML declaration not started\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML declaration not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_CONDSEC_NOT_STARTED\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML conditional section not closed\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Content error in the external subset\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"DOCTYPE not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Sequence ']]>' not allowed in content\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"CDATA not finished\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Reserved XML Name\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Space required\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_SEPARATOR_REQUIRED\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"NmToken expected in ATTLIST enumeration\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_NAME_REQUIRED\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"MixedContentDecl : '#PCDATA' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"SYSTEM or PUBLIC, the URI is missing\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PUBLIC, the Public Identifier is missing\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"< required\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"> required\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"</ required\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"= required\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Mismatched tag\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Tag not finished\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"standalone accepts only 'yes' or 'no'\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Invalid XML encoding name\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Comment must not contain '--' (double-hyphen)\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"Invalid encoding\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"external parsed entities cannot be standalone\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"XML conditional section '[' expected\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Entity value required\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"chunk is not well balanced\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"extra content at the end of well balanced chunk\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_ERR_ENTITY_CHAR_ERROR\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"PEReferences forbidden in internal subset\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"Detected an entity reference loop\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_ENTITY_BOUNDARY\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Invalid URI\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"Fragment not allowed\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_WAR_CATALOG_PI\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_ERR_NO_DTD\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"conditional section INCLUDE or IGNORE keyword expected\0" as *const u8
        as *const ::core::ffi::c_char as *const XML_Char,
    b"Version in XML Declaration missing\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_WAR_UNKNOWN_VERSION\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_WAR_LANG_VALUE\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"XML_WAR_NS_URI\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char,
    b"XML_WAR_NS_URI_RELATIVE\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
    b"Missing encoding in text declaration\0" as *const u8 as *const ::core::ffi::c_char
        as *const XML_Char,
];
#[no_mangle]
pub unsafe extern "C" fn php_XML_ErrorString(
    mut code: ::core::ffi::c_int,
) -> *const XML_Char {
    if code < 0 as ::core::ffi::c_int
        || code
            >= (::core::mem::size_of::<[*const XML_Char; 102]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const XML_Char>() as usize)
                as ::core::ffi::c_int
    {
        return b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
            as *const XML_Char;
    }
    return error_mapping[code as usize];
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_GetCurrentLineNumber(
    mut parser: XML_Parser,
) -> ::core::ffi::c_int {
    return (*(*(*parser).parser).input).line;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_GetCurrentColumnNumber(
    mut parser: XML_Parser,
) -> ::core::ffi::c_int {
    return (*(*(*parser).parser).input).col;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_GetCurrentByteIndex(
    mut parser: XML_Parser,
) -> ::core::ffi::c_long {
    return (*(*(*parser).parser).input)
        .consumed
        .wrapping_add(
            (*(*(*parser).parser).input)
                .cur
                .offset_from((*(*(*parser).parser).input).base) as ::core::ffi::c_long
                as ::core::ffi::c_ulong,
        ) as ::core::ffi::c_long;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_GetCurrentByteCount(
    mut parser: XML_Parser,
) -> ::core::ffi::c_int {
    return php_XML_GetCurrentByteIndex(parser) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_ExpatVersion() -> *const XML_Char {
    return b"1.0\0" as *const u8 as *const ::core::ffi::c_char as *const XML_Char;
}
#[no_mangle]
pub unsafe extern "C" fn php_XML_ParserFree(mut parser: XML_Parser) {
    if php_zend_type_core::value_is_nonzero((*parser).use_namespace) {
        if php_zend_type_core::ptr_is_present((*parser)._ns_separator.is_null()) {
            xmlFree
                .expect(
                    "non-null function pointer",
                )((*parser)._ns_separator as *mut ::core::ffi::c_void);
        }
    }
    if !(*(*parser).parser).myDoc.is_null() {
        xmlFreeDoc((*(*parser).parser).myDoc);
        (*(*parser).parser).myDoc = ::core::ptr::null_mut::<xmlDoc>();
    }
    xmlFreeParserCtxt((*parser).parser);
    _efree(parser as *mut ::core::ffi::c_void);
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
