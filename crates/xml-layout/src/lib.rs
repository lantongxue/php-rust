#![forbid(unsafe_code)]

//! Shared `repr(C)` layout types for libxml structures.
//! Every translated TU used to carry its own copy of these
//! definitions; TUs now alias the canonical types here instead.
//! Defining pointer-bearing layout types is safe code: only
//! dereferencing them needs unsafe, which stays in the adapters.

/// Opaque _xmlDict as carried by the TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XmlDict {
    pub _private: [u8; 0],
}

/// _xmlNs (libxml/tree.h).
#[repr(C)]
pub struct XmlNs<Doc> {
    pub next: *mut Self,
    pub type_0: core::ffi::c_uint,
    pub href: *const u8,
    pub prefix: *const u8,
    pub _private: *mut core::ffi::c_void,
    pub context: *mut Doc,
}
impl<Doc> Copy for XmlNs<Doc> {}
impl<Doc> Clone for XmlNs<Doc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlAttr (libxml/tree.h).
#[repr(C)]
pub struct XmlAttr<Doc> {
    pub _private: *mut core::ffi::c_void,
    pub type_0: core::ffi::c_uint,
    pub name: *const u8,
    pub children: *mut XmlNode<Doc, Self>,
    pub last: *mut XmlNode<Doc, Self>,
    pub parent: *mut XmlNode<Doc, Self>,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub doc: *mut Doc,
    pub ns: *mut XmlNs<Doc>,
    pub atype: core::ffi::c_uint,
    pub psvi: *mut core::ffi::c_void,
}
impl<Doc> Copy for XmlAttr<Doc> {}
impl<Doc> Clone for XmlAttr<Doc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlNode (libxml/tree.h).
#[repr(C)]
pub struct XmlNode<Doc, Attr> {
    pub _private: *mut core::ffi::c_void,
    pub type_0: core::ffi::c_uint,
    pub name: *const u8,
    pub children: *mut Self,
    pub last: *mut Self,
    pub parent: *mut Self,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub doc: *mut Doc,
    pub ns: *mut XmlNs<Doc>,
    pub content: *mut u8,
    pub properties: *mut Attr,
    pub nsDef: *mut XmlNs<Doc>,
    pub psvi: *mut core::ffi::c_void,
    pub line: core::ffi::c_ushort,
    pub extra: core::ffi::c_ushort,
}
impl<Doc, Attr> Copy for XmlNode<Doc, Attr> {}
impl<Doc, Attr> Clone for XmlNode<Doc, Attr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlDtd (libxml/tree.h).
#[repr(C)]
pub struct XmlDtd<Node, Doc> {
    pub _private: *mut core::ffi::c_void,
    pub type_0: core::ffi::c_uint,
    pub name: *const u8,
    pub children: *mut Node,
    pub last: *mut Node,
    pub parent: *mut Doc,
    pub next: *mut Node,
    pub prev: *mut Node,
    pub doc: *mut Doc,
    pub notations: *mut core::ffi::c_void,
    pub elements: *mut core::ffi::c_void,
    pub attributes: *mut core::ffi::c_void,
    pub entities: *mut core::ffi::c_void,
    pub ExternalID: *const u8,
    pub SystemID: *const u8,
    pub pentities: *mut core::ffi::c_void,
}
impl<Node, Doc> Copy for XmlDtd<Node, Doc> {}
impl<Node, Doc> Clone for XmlDtd<Node, Doc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlDoc (libxml/tree.h).
#[repr(C)]
pub struct XmlDoc<Dict> {
    pub _private: *mut core::ffi::c_void,
    pub type_0: core::ffi::c_uint,
    pub name: *mut core::ffi::c_char,
    pub children: *mut XmlNode<Self, XmlAttr<Self>>,
    pub last: *mut XmlNode<Self, XmlAttr<Self>>,
    pub parent: *mut XmlNode<Self, XmlAttr<Self>>,
    pub next: *mut XmlNode<Self, XmlAttr<Self>>,
    pub prev: *mut XmlNode<Self, XmlAttr<Self>>,
    pub doc: *mut Self,
    pub compression: core::ffi::c_int,
    pub standalone: core::ffi::c_int,
    pub intSubset: *mut XmlDtd<XmlNode<Self, XmlAttr<Self>>, Self>,
    pub extSubset: *mut XmlDtd<XmlNode<Self, XmlAttr<Self>>, Self>,
    pub oldNs: *mut XmlNs<Self>,
    pub version: *const u8,
    pub encoding: *const u8,
    pub ids: *mut core::ffi::c_void,
    pub refs: *mut core::ffi::c_void,
    pub URL: *const u8,
    pub charset: core::ffi::c_int,
    pub dict: *mut Dict,
    pub psvi: *mut core::ffi::c_void,
    pub parseFlags: core::ffi::c_int,
    pub properties: core::ffi::c_int,
}
impl<Dict> Copy for XmlDoc<Dict> {}
impl<Dict> Clone for XmlDoc<Dict> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _libxml_doc_props (ext/libxml/libxml.h).
#[repr(C)]
pub struct LibxmlDocProps<HashTable> {
    pub classmap: *mut HashTable,
    pub formatoutput: bool,
    pub validateonparse: bool,
    pub resolveexternals: bool,
    pub preservewhitespace: bool,
    pub substituteentities: bool,
    pub stricterror: bool,
    pub recover: bool,
}
impl<HashTable> Copy for LibxmlDocProps<HashTable> {}
impl<HashTable> Clone for LibxmlDocProps<HashTable> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_libxml_cache_tag (ext/libxml/libxml.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PhpLibxmlCacheTag {
    pub modification_nr: usize,
}

/// php_libxml_document_handlers (ext/libxml/libxml.h).
#[repr(C)]
pub struct PhpLibxmlDocumentHandlers<DocPtr, NodePtr, Str> {
    pub dump_node_to_str: Option<
        unsafe extern "C" fn(DocPtr, NodePtr, bool, *const core::ffi::c_char) -> *mut Str,
    >,
    pub dump_doc_to_str: Option<
        unsafe extern "C" fn(DocPtr, core::ffi::c_int, *const core::ffi::c_char) -> *mut Str,
    >,
    pub dump_node_to_file: Option<
        unsafe extern "C" fn(
            *const core::ffi::c_char,
            DocPtr,
            NodePtr,
            bool,
            *const core::ffi::c_char,
        ) -> i64,
    >,
    pub dump_doc_to_file: Option<
        unsafe extern "C" fn(
            *const core::ffi::c_char,
            DocPtr,
            bool,
            *const core::ffi::c_char,
        ) -> i64,
    >,
}
impl<DocPtr, NodePtr, Str> Copy for PhpLibxmlDocumentHandlers<DocPtr, NodePtr, Str> {}
impl<DocPtr, NodePtr, Str> Clone for PhpLibxmlDocumentHandlers<DocPtr, NodePtr, Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_libxml_private_data_header (ext/libxml/libxml.h).
#[repr(C)]
pub struct PhpLibxmlPrivateDataHeader<NodePtr> {
    pub dtor: Option<unsafe extern "C" fn(*mut Self)>,
    pub ns_hook: Option<unsafe extern "C" fn(*mut Self, NodePtr)>,
}
impl<NodePtr> Copy for PhpLibxmlPrivateDataHeader<NodePtr> {}
impl<NodePtr> Clone for PhpLibxmlPrivateDataHeader<NodePtr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_libxml_ref_obj (ext/libxml/libxml.h).
#[repr(C)]
pub struct PhpLibxmlRefObj<Props, Header, Handlers> {
    pub ptr: *mut core::ffi::c_void,
    pub doc_props: *mut Props,
    pub cache_tag: PhpLibxmlCacheTag,
    pub private_data: *mut Header,
    pub handlers: *const Handlers,
    pub refcount: core::ffi::c_uint,
    pub class_type_quirks_mode: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
impl<Props, Header, Handlers> Copy for PhpLibxmlRefObj<Props, Header, Handlers> {}
impl<Props, Header, Handlers> Clone for PhpLibxmlRefObj<Props, Header, Handlers> {
    fn clone(&self) -> Self {
        *self
    }
}

const _: () = {
    assert!(core::mem::size_of::<XmlNs<u8>>() == 48);
    assert!(core::mem::size_of::<XmlAttr<u8>>() == 96);
    assert!(core::mem::size_of::<XmlNode<u8, u8>>() == 120);
    assert!(core::mem::offset_of!(XmlNode<u8, u8>, properties) == 88);
    assert!(core::mem::size_of::<XmlDtd<u8, u8>>() == 128);
    assert!(core::mem::size_of::<XmlDoc<u8>>() == 176);
    assert!(core::mem::offset_of!(XmlDoc<u8>, dict) == 152);
    assert!(core::mem::size_of::<LibxmlDocProps<u8>>() == 16);
    assert!(core::mem::size_of::<PhpLibxmlCacheTag>() == 8);
    assert!(core::mem::size_of::<PhpLibxmlDocumentHandlers<usize, usize, u8>>() == 32);
    assert!(core::mem::size_of::<PhpLibxmlPrivateDataHeader<usize>>() == 16);
    assert!(core::mem::size_of::<PhpLibxmlRefObj<u8, u8, u8>>() == 48);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_layout_sizes() {
        assert_eq!(core::mem::size_of::<XmlDoc<u8>>(), 176);
        assert_eq!(core::mem::offset_of!(XmlNode<u8, u8>, nsDef), 96);
    }
}

impl<Props, Header, Handlers> PhpLibxmlRefObj<Props, Header, Handlers> {
    pub fn class_type(&self) -> core::ffi::c_uint {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 0) & 255) as core::ffi::c_uint
    }
    pub fn set_class_type(&mut self, value: core::ffi::c_uint) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
    pub fn quirks_mode(&self) -> core::ffi::c_uint {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 8) & 255) as core::ffi::c_uint
    }
    pub fn set_quirks_mode(&mut self, value: core::ffi::c_uint) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 8)) | ((value & 255) << 8);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
}

/// _xmlHashTable (shared layout, round 81).
#[repr(C)]
pub struct Xmlhashtable {
    _private: [u8; 0],
}
impl Copy for Xmlhashtable {}
impl Clone for Xmlhashtable {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlCharEncodingHandler (shared layout, round 81).
#[repr(C)]
pub struct Xmlcharencodinghandler<Xmlcharencodinginputfunc, Xmlcharencodingoutputfunc, Iconv, Uconv> {
    pub name: *mut core::ffi::c_char,
    pub input: Xmlcharencodinginputfunc,
    pub output: Xmlcharencodingoutputfunc,
    pub iconv_in: Iconv,
    pub iconv_out: Iconv,
    pub uconv_in: *mut Uconv,
    pub uconv_out: *mut Uconv,
}
impl<Xmlcharencodinginputfunc: Copy, Xmlcharencodingoutputfunc: Copy, Iconv: Copy, Uconv> Copy for Xmlcharencodinghandler<Xmlcharencodinginputfunc, Xmlcharencodingoutputfunc, Iconv, Uconv> {}
impl<Xmlcharencodinginputfunc: Copy, Xmlcharencodingoutputfunc: Copy, Iconv: Copy, Uconv> Clone for Xmlcharencodinghandler<Xmlcharencodinginputfunc, Xmlcharencodingoutputfunc, Iconv, Uconv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlError (shared layout, round 81).
#[repr(C)]
pub struct Xmlerror<Xmlerrorlevel> {
    pub domain: core::ffi::c_int,
    pub code: core::ffi::c_int,
    pub message: *mut core::ffi::c_char,
    pub level: Xmlerrorlevel,
    pub file: *mut core::ffi::c_char,
    pub line: core::ffi::c_int,
    pub str1: *mut core::ffi::c_char,
    pub str2: *mut core::ffi::c_char,
    pub str3: *mut core::ffi::c_char,
    pub int1: core::ffi::c_int,
    pub int2: core::ffi::c_int,
    pub ctxt: *mut core::ffi::c_void,
    pub node: *mut core::ffi::c_void,
}
impl<Xmlerrorlevel: Copy> Copy for Xmlerror<Xmlerrorlevel> {}
impl<Xmlerrorlevel: Copy> Clone for Xmlerror<Xmlerrorlevel> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlBuf (shared layout, round 81).
#[repr(C)]
pub struct Xmlbuf {
    _private: [u8; 0],
}
impl Copy for Xmlbuf {}
impl Clone for Xmlbuf {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlEntity (shared layout, round 81).
#[repr(C)]
pub struct Xmlentity<Xmlelementtype, Xmlchar, Xmlnode, Xmldtd, Xmldoc, Xmlentitytype> {
    pub _private: *mut core::ffi::c_void,
    pub type_0: Xmlelementtype,
    pub name: *const Xmlchar,
    pub children: *mut Xmlnode,
    pub last: *mut Xmlnode,
    pub parent: *mut Xmldtd,
    pub next: *mut Xmlnode,
    pub prev: *mut Xmlnode,
    pub doc: *mut Xmldoc,
    pub orig: *mut Xmlchar,
    pub content: *mut Xmlchar,
    pub length: core::ffi::c_int,
    pub etype: Xmlentitytype,
    pub ExternalID: *const Xmlchar,
    pub SystemID: *const Xmlchar,
    pub nexte: *mut Self,
    pub URI: *const Xmlchar,
    pub owner: core::ffi::c_int,
    pub checked: core::ffi::c_int,
    pub flags: core::ffi::c_int,
    pub expandedSize: core::ffi::c_ulong,
}
impl<Xmlelementtype: Copy, Xmlchar, Xmlnode, Xmldtd, Xmldoc, Xmlentitytype: Copy> Copy for Xmlentity<Xmlelementtype, Xmlchar, Xmlnode, Xmldtd, Xmldoc, Xmlentitytype> {}
impl<Xmlelementtype: Copy, Xmlchar, Xmlnode, Xmldtd, Xmldoc, Xmlentitytype: Copy> Clone for Xmlentity<Xmlelementtype, Xmlchar, Xmlnode, Xmldtd, Xmldoc, Xmlentitytype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlParserInputBuffer (shared layout, round 81).
#[repr(C)]
pub struct Xmlparserinputbuffer<Xmlinputreadcallback, Xmlinputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {
    pub context: *mut core::ffi::c_void,
    pub readcallback: Xmlinputreadcallback,
    pub closecallback: Xmlinputclosecallback,
    pub encoder: Xmlcharencodinghandlerptr,
    pub buffer: Xmlbufptr,
    pub raw: Xmlbufptr,
    pub compressed: core::ffi::c_int,
    pub error: core::ffi::c_int,
    pub rawconsumed: core::ffi::c_ulong,
}
impl<Xmlinputreadcallback: Copy, Xmlinputclosecallback: Copy, Xmlcharencodinghandlerptr: Copy, Xmlbufptr: Copy> Copy for Xmlparserinputbuffer<Xmlinputreadcallback, Xmlinputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {}
impl<Xmlinputreadcallback: Copy, Xmlinputclosecallback: Copy, Xmlcharencodinghandlerptr: Copy, Xmlbufptr: Copy> Clone for Xmlparserinputbuffer<Xmlinputreadcallback, Xmlinputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlOutputBuffer (shared layout, round 81).
#[repr(C)]
pub struct Xmloutputbuffer<Xmloutputwritecallback, Xmloutputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {
    pub context: *mut core::ffi::c_void,
    pub writecallback: Xmloutputwritecallback,
    pub closecallback: Xmloutputclosecallback,
    pub encoder: Xmlcharencodinghandlerptr,
    pub buffer: Xmlbufptr,
    pub conv: Xmlbufptr,
    pub written: core::ffi::c_int,
    pub error: core::ffi::c_int,
}
impl<Xmloutputwritecallback: Copy, Xmloutputclosecallback: Copy, Xmlcharencodinghandlerptr: Copy, Xmlbufptr: Copy> Copy for Xmloutputbuffer<Xmloutputwritecallback, Xmloutputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {}
impl<Xmloutputwritecallback: Copy, Xmloutputclosecallback: Copy, Xmlcharencodinghandlerptr: Copy, Xmlbufptr: Copy> Clone for Xmloutputbuffer<Xmloutputwritecallback, Xmloutputclosecallback, Xmlcharencodinghandlerptr, Xmlbufptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlEnumeration (shared layout, round 81).
#[repr(C)]
pub struct Xmlenumeration<Xmlchar> {
    pub next: *mut Self,
    pub name: *const Xmlchar,
}
impl<Xmlchar> Copy for Xmlenumeration<Xmlchar> {}
impl<Xmlchar> Clone for Xmlenumeration<Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlAutomataState (shared layout, round 81).
#[repr(C)]
pub struct Xmlautomatastate {
    _private: [u8; 0],
}
impl Copy for Xmlautomatastate {}
impl Clone for Xmlautomatastate {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlAutomata (shared layout, round 81).
#[repr(C)]
pub struct Xmlautomata {
    _private: [u8; 0],
}
impl Copy for Xmlautomata {}
impl Clone for Xmlautomata {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlValidState (shared layout, round 81).
#[repr(C)]
pub struct Xmlvalidstate {
    _private: [u8; 0],
}
impl Copy for Xmlvalidstate {}
impl Clone for Xmlvalidstate {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlParserInput (shared layout, round 81).
#[repr(C)]
pub struct Xmlparserinput<Xmlparserinputbufferptr, Xmlchar, Xmlparserinputdeallocate, Xmlentityptr> {
    pub buf: Xmlparserinputbufferptr,
    pub filename: *const core::ffi::c_char,
    pub directory: *const core::ffi::c_char,
    pub base: *const Xmlchar,
    pub cur: *const Xmlchar,
    pub end: *const Xmlchar,
    pub length: core::ffi::c_int,
    pub line: core::ffi::c_int,
    pub col: core::ffi::c_int,
    pub consumed: core::ffi::c_ulong,
    pub free: Xmlparserinputdeallocate,
    pub encoding: *const Xmlchar,
    pub version: *const Xmlchar,
    pub standalone: core::ffi::c_int,
    pub id: core::ffi::c_int,
    pub parentConsumed: core::ffi::c_ulong,
    pub entity: Xmlentityptr,
}
impl<Xmlparserinputbufferptr: Copy, Xmlchar, Xmlparserinputdeallocate: Copy, Xmlentityptr: Copy> Copy for Xmlparserinput<Xmlparserinputbufferptr, Xmlchar, Xmlparserinputdeallocate, Xmlentityptr> {}
impl<Xmlparserinputbufferptr: Copy, Xmlchar, Xmlparserinputdeallocate: Copy, Xmlentityptr: Copy> Clone for Xmlparserinput<Xmlparserinputbufferptr, Xmlchar, Xmlparserinputdeallocate, Xmlentityptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlValidCtxt (shared layout, round 81).
#[repr(C)]
pub struct Xmlvalidctxt<Xmlvalidityerrorfunc, Xmlvaliditywarningfunc, Xmlnodeptr, Xmldocptr, Xmlvalidstate, Xmlautomataptr, Xmlautomatastateptr> {
    pub userData: *mut core::ffi::c_void,
    pub error: Xmlvalidityerrorfunc,
    pub warning: Xmlvaliditywarningfunc,
    pub node: Xmlnodeptr,
    pub nodeNr: core::ffi::c_int,
    pub nodeMax: core::ffi::c_int,
    pub nodeTab: *mut Xmlnodeptr,
    pub finishDtd: core::ffi::c_uint,
    pub doc: Xmldocptr,
    pub valid: core::ffi::c_int,
    pub vstate: *mut Xmlvalidstate,
    pub vstateNr: core::ffi::c_int,
    pub vstateMax: core::ffi::c_int,
    pub vstateTab: *mut Xmlvalidstate,
    pub am: Xmlautomataptr,
    pub state: Xmlautomatastateptr,
}
impl<Xmlvalidityerrorfunc: Copy, Xmlvaliditywarningfunc: Copy, Xmlnodeptr: Copy, Xmldocptr: Copy, Xmlvalidstate, Xmlautomataptr: Copy, Xmlautomatastateptr: Copy> Copy for Xmlvalidctxt<Xmlvalidityerrorfunc, Xmlvaliditywarningfunc, Xmlnodeptr, Xmldocptr, Xmlvalidstate, Xmlautomataptr, Xmlautomatastateptr> {}
impl<Xmlvalidityerrorfunc: Copy, Xmlvaliditywarningfunc: Copy, Xmlnodeptr: Copy, Xmldocptr: Copy, Xmlvalidstate, Xmlautomataptr: Copy, Xmlautomatastateptr: Copy> Clone for Xmlvalidctxt<Xmlvalidityerrorfunc, Xmlvaliditywarningfunc, Xmlnodeptr, Xmldocptr, Xmlvalidstate, Xmlautomataptr, Xmlautomatastateptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlSAXHandler (shared layout, round 81).
#[repr(C)]
pub struct Xmlsaxhandler<Internalsubsetsaxfunc, Isstandalonesaxfunc, Hasinternalsubsetsaxfunc, Hasexternalsubsetsaxfunc, Resolveentitysaxfunc, Getentitysaxfunc, Entitydeclsaxfunc, Notationdeclsaxfunc, Attributedeclsaxfunc, Elementdeclsaxfunc, Unparsedentitydeclsaxfunc, Setdocumentlocatorsaxfunc, Startdocumentsaxfunc, Enddocumentsaxfunc, Startelementsaxfunc, Endelementsaxfunc, Referencesaxfunc, Characterssaxfunc, Ignorablewhitespacesaxfunc, Processinginstructionsaxfunc, Commentsaxfunc, Warningsaxfunc, Errorsaxfunc, Fatalerrorsaxfunc, Getparameterentitysaxfunc, Cdatablocksaxfunc, Externalsubsetsaxfunc, Startelementnssax2func, Endelementnssax2func, Xmlstructurederrorfunc> {
    pub internalSubset: Internalsubsetsaxfunc,
    pub isStandalone: Isstandalonesaxfunc,
    pub hasInternalSubset: Hasinternalsubsetsaxfunc,
    pub hasExternalSubset: Hasexternalsubsetsaxfunc,
    pub resolveEntity: Resolveentitysaxfunc,
    pub getEntity: Getentitysaxfunc,
    pub entityDecl: Entitydeclsaxfunc,
    pub notationDecl: Notationdeclsaxfunc,
    pub attributeDecl: Attributedeclsaxfunc,
    pub elementDecl: Elementdeclsaxfunc,
    pub unparsedEntityDecl: Unparsedentitydeclsaxfunc,
    pub setDocumentLocator: Setdocumentlocatorsaxfunc,
    pub startDocument: Startdocumentsaxfunc,
    pub endDocument: Enddocumentsaxfunc,
    pub startElement: Startelementsaxfunc,
    pub endElement: Endelementsaxfunc,
    pub reference: Referencesaxfunc,
    pub characters: Characterssaxfunc,
    pub ignorableWhitespace: Ignorablewhitespacesaxfunc,
    pub processingInstruction: Processinginstructionsaxfunc,
    pub comment: Commentsaxfunc,
    pub warning: Warningsaxfunc,
    pub error: Errorsaxfunc,
    pub fatalError: Fatalerrorsaxfunc,
    pub getParameterEntity: Getparameterentitysaxfunc,
    pub cdataBlock: Cdatablocksaxfunc,
    pub externalSubset: Externalsubsetsaxfunc,
    pub initialized: core::ffi::c_uint,
    pub _private: *mut core::ffi::c_void,
    pub startElementNs: Startelementnssax2func,
    pub endElementNs: Endelementnssax2func,
    pub serror: Xmlstructurederrorfunc,
}
impl<Internalsubsetsaxfunc: Copy, Isstandalonesaxfunc: Copy, Hasinternalsubsetsaxfunc: Copy, Hasexternalsubsetsaxfunc: Copy, Resolveentitysaxfunc: Copy, Getentitysaxfunc: Copy, Entitydeclsaxfunc: Copy, Notationdeclsaxfunc: Copy, Attributedeclsaxfunc: Copy, Elementdeclsaxfunc: Copy, Unparsedentitydeclsaxfunc: Copy, Setdocumentlocatorsaxfunc: Copy, Startdocumentsaxfunc: Copy, Enddocumentsaxfunc: Copy, Startelementsaxfunc: Copy, Endelementsaxfunc: Copy, Referencesaxfunc: Copy, Characterssaxfunc: Copy, Ignorablewhitespacesaxfunc: Copy, Processinginstructionsaxfunc: Copy, Commentsaxfunc: Copy, Warningsaxfunc: Copy, Errorsaxfunc: Copy, Fatalerrorsaxfunc: Copy, Getparameterentitysaxfunc: Copy, Cdatablocksaxfunc: Copy, Externalsubsetsaxfunc: Copy, Startelementnssax2func: Copy, Endelementnssax2func: Copy, Xmlstructurederrorfunc: Copy> Copy for Xmlsaxhandler<Internalsubsetsaxfunc, Isstandalonesaxfunc, Hasinternalsubsetsaxfunc, Hasexternalsubsetsaxfunc, Resolveentitysaxfunc, Getentitysaxfunc, Entitydeclsaxfunc, Notationdeclsaxfunc, Attributedeclsaxfunc, Elementdeclsaxfunc, Unparsedentitydeclsaxfunc, Setdocumentlocatorsaxfunc, Startdocumentsaxfunc, Enddocumentsaxfunc, Startelementsaxfunc, Endelementsaxfunc, Referencesaxfunc, Characterssaxfunc, Ignorablewhitespacesaxfunc, Processinginstructionsaxfunc, Commentsaxfunc, Warningsaxfunc, Errorsaxfunc, Fatalerrorsaxfunc, Getparameterentitysaxfunc, Cdatablocksaxfunc, Externalsubsetsaxfunc, Startelementnssax2func, Endelementnssax2func, Xmlstructurederrorfunc> {}
impl<Internalsubsetsaxfunc: Copy, Isstandalonesaxfunc: Copy, Hasinternalsubsetsaxfunc: Copy, Hasexternalsubsetsaxfunc: Copy, Resolveentitysaxfunc: Copy, Getentitysaxfunc: Copy, Entitydeclsaxfunc: Copy, Notationdeclsaxfunc: Copy, Attributedeclsaxfunc: Copy, Elementdeclsaxfunc: Copy, Unparsedentitydeclsaxfunc: Copy, Setdocumentlocatorsaxfunc: Copy, Startdocumentsaxfunc: Copy, Enddocumentsaxfunc: Copy, Startelementsaxfunc: Copy, Endelementsaxfunc: Copy, Referencesaxfunc: Copy, Characterssaxfunc: Copy, Ignorablewhitespacesaxfunc: Copy, Processinginstructionsaxfunc: Copy, Commentsaxfunc: Copy, Warningsaxfunc: Copy, Errorsaxfunc: Copy, Fatalerrorsaxfunc: Copy, Getparameterentitysaxfunc: Copy, Cdatablocksaxfunc: Copy, Externalsubsetsaxfunc: Copy, Startelementnssax2func: Copy, Endelementnssax2func: Copy, Xmlstructurederrorfunc: Copy> Clone for Xmlsaxhandler<Internalsubsetsaxfunc, Isstandalonesaxfunc, Hasinternalsubsetsaxfunc, Hasexternalsubsetsaxfunc, Resolveentitysaxfunc, Getentitysaxfunc, Entitydeclsaxfunc, Notationdeclsaxfunc, Attributedeclsaxfunc, Elementdeclsaxfunc, Unparsedentitydeclsaxfunc, Setdocumentlocatorsaxfunc, Startdocumentsaxfunc, Enddocumentsaxfunc, Startelementsaxfunc, Endelementsaxfunc, Referencesaxfunc, Characterssaxfunc, Ignorablewhitespacesaxfunc, Processinginstructionsaxfunc, Commentsaxfunc, Warningsaxfunc, Errorsaxfunc, Fatalerrorsaxfunc, Getparameterentitysaxfunc, Cdatablocksaxfunc, Externalsubsetsaxfunc, Startelementnssax2func, Endelementnssax2func, Xmlstructurederrorfunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlSAXLocator (shared layout, round 81).
#[repr(C)]
pub struct Xmlsaxlocator<Xmlchar> {
    pub getPublicId: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> *const Xmlchar,
    >,
    pub getSystemId: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> *const Xmlchar,
    >,
    pub getLineNumber: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int,
    >,
    pub getColumnNumber: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int,
    >,
}
impl<Xmlchar> Copy for Xmlsaxlocator<Xmlchar> {}
impl<Xmlchar> Clone for Xmlsaxlocator<Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlElementContent (shared layout, round 81).
#[repr(C)]
pub struct Xmlelementcontent<Xmlelementcontenttype, Xmlelementcontentoccur, Xmlchar> {
    pub type_0: Xmlelementcontenttype,
    pub ocur: Xmlelementcontentoccur,
    pub name: *const Xmlchar,
    pub c1: *mut Self,
    pub c2: *mut Self,
    pub parent: *mut Self,
    pub prefix: *const Xmlchar,
}
impl<Xmlelementcontenttype: Copy, Xmlelementcontentoccur: Copy, Xmlchar> Copy for Xmlelementcontent<Xmlelementcontenttype, Xmlelementcontentoccur, Xmlchar> {}
impl<Xmlelementcontenttype: Copy, Xmlelementcontentoccur: Copy, Xmlchar> Clone for Xmlelementcontent<Xmlelementcontenttype, Xmlelementcontentoccur, Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathCompExpr (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathcompexpr {
    _private: [u8; 0],
}
impl Copy for Xmlxpathcompexpr {}
impl Clone for Xmlxpathcompexpr {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathContext (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathcontext<Xmldocptr, Xmlnodeptr, Xmlhashtableptr, Xmlxpathtypeptr, Xmlxpathaxisptr, Xmlnsptr, Xmlxpathvariablelookupfunc, Xmlchar, Xmlxpathfunclookupfunc, Xmlstructurederrorfunc, Xmlerror, Xmldictptr> {
    pub doc: Xmldocptr,
    pub node: Xmlnodeptr,
    pub nb_variables_unused: core::ffi::c_int,
    pub max_variables_unused: core::ffi::c_int,
    pub varHash: Xmlhashtableptr,
    pub nb_types: core::ffi::c_int,
    pub max_types: core::ffi::c_int,
    pub types: Xmlxpathtypeptr,
    pub nb_funcs_unused: core::ffi::c_int,
    pub max_funcs_unused: core::ffi::c_int,
    pub funcHash: Xmlhashtableptr,
    pub nb_axis: core::ffi::c_int,
    pub max_axis: core::ffi::c_int,
    pub axis: Xmlxpathaxisptr,
    pub namespaces: *mut Xmlnsptr,
    pub nsNr: core::ffi::c_int,
    pub user: *mut core::ffi::c_void,
    pub contextSize: core::ffi::c_int,
    pub proximityPosition: core::ffi::c_int,
    pub xptr: core::ffi::c_int,
    pub here: Xmlnodeptr,
    pub origin: Xmlnodeptr,
    pub nsHash: Xmlhashtableptr,
    pub varLookupFunc: Xmlxpathvariablelookupfunc,
    pub varLookupData: *mut core::ffi::c_void,
    pub extra: *mut core::ffi::c_void,
    pub function: *const Xmlchar,
    pub functionURI: *const Xmlchar,
    pub funcLookupFunc: Xmlxpathfunclookupfunc,
    pub funcLookupData: *mut core::ffi::c_void,
    pub tmpNsList: *mut Xmlnsptr,
    pub tmpNsNr: core::ffi::c_int,
    pub userData: *mut core::ffi::c_void,
    pub error: Xmlstructurederrorfunc,
    pub lastError: Xmlerror,
    pub debugNode: Xmlnodeptr,
    pub dict: Xmldictptr,
    pub flags: core::ffi::c_int,
    pub cache: *mut core::ffi::c_void,
    pub opLimit: core::ffi::c_ulong,
    pub opCount: core::ffi::c_ulong,
    pub depth: core::ffi::c_int,
}
impl<Xmldocptr: Copy, Xmlnodeptr: Copy, Xmlhashtableptr: Copy, Xmlxpathtypeptr: Copy, Xmlxpathaxisptr: Copy, Xmlnsptr, Xmlxpathvariablelookupfunc: Copy, Xmlchar, Xmlxpathfunclookupfunc: Copy, Xmlstructurederrorfunc: Copy, Xmlerror: Copy, Xmldictptr: Copy> Copy for Xmlxpathcontext<Xmldocptr, Xmlnodeptr, Xmlhashtableptr, Xmlxpathtypeptr, Xmlxpathaxisptr, Xmlnsptr, Xmlxpathvariablelookupfunc, Xmlchar, Xmlxpathfunclookupfunc, Xmlstructurederrorfunc, Xmlerror, Xmldictptr> {}
impl<Xmldocptr: Copy, Xmlnodeptr: Copy, Xmlhashtableptr: Copy, Xmlxpathtypeptr: Copy, Xmlxpathaxisptr: Copy, Xmlnsptr, Xmlxpathvariablelookupfunc: Copy, Xmlchar, Xmlxpathfunclookupfunc: Copy, Xmlstructurederrorfunc: Copy, Xmlerror: Copy, Xmldictptr: Copy> Clone for Xmlxpathcontext<Xmldocptr, Xmlnodeptr, Xmlhashtableptr, Xmlxpathtypeptr, Xmlxpathaxisptr, Xmlnsptr, Xmlxpathvariablelookupfunc, Xmlchar, Xmlxpathfunclookupfunc, Xmlstructurederrorfunc, Xmlerror, Xmldictptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathParserContext (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathparsercontext<Xmlchar, Xmlxpathcontextptr, Xmlxpathobjectptr, Xmlxpathcompexprptr, Xmlnodeptr> {
    pub cur: *const Xmlchar,
    pub base: *const Xmlchar,
    pub error: core::ffi::c_int,
    pub context: Xmlxpathcontextptr,
    pub value: Xmlxpathobjectptr,
    pub valueNr: core::ffi::c_int,
    pub valueMax: core::ffi::c_int,
    pub valueTab: *mut Xmlxpathobjectptr,
    pub comp: Xmlxpathcompexprptr,
    pub xptr: core::ffi::c_int,
    pub ancestor: Xmlnodeptr,
    pub valueFrame: core::ffi::c_int,
}
impl<Xmlchar, Xmlxpathcontextptr: Copy, Xmlxpathobjectptr: Copy, Xmlxpathcompexprptr: Copy, Xmlnodeptr: Copy> Copy for Xmlxpathparsercontext<Xmlchar, Xmlxpathcontextptr, Xmlxpathobjectptr, Xmlxpathcompexprptr, Xmlnodeptr> {}
impl<Xmlchar, Xmlxpathcontextptr: Copy, Xmlxpathobjectptr: Copy, Xmlxpathcompexprptr: Copy, Xmlnodeptr: Copy> Clone for Xmlxpathparsercontext<Xmlchar, Xmlxpathcontextptr, Xmlxpathobjectptr, Xmlxpathcompexprptr, Xmlnodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathObject (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathobject<Xmlxpathobjecttype, Xmlnodesetptr, Xmlchar> {
    pub type_0: Xmlxpathobjecttype,
    pub nodesetval: Xmlnodesetptr,
    pub boolval: core::ffi::c_int,
    pub floatval: core::ffi::c_double,
    pub stringval: *mut Xmlchar,
    pub user: *mut core::ffi::c_void,
    pub index: core::ffi::c_int,
    pub user2: *mut core::ffi::c_void,
    pub index2: core::ffi::c_int,
}
impl<Xmlxpathobjecttype: Copy, Xmlnodesetptr: Copy, Xmlchar> Copy for Xmlxpathobject<Xmlxpathobjecttype, Xmlnodesetptr, Xmlchar> {}
impl<Xmlxpathobjecttype: Copy, Xmlnodesetptr: Copy, Xmlchar> Clone for Xmlxpathobject<Xmlxpathobjecttype, Xmlnodesetptr, Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlNodeSet (shared layout, round 83).
#[repr(C)]
pub struct Xmlnodeset<Xmlnodeptr> {
    pub nodeNr: core::ffi::c_int,
    pub nodeMax: core::ffi::c_int,
    pub nodeTab: *mut Xmlnodeptr,
}
impl<Xmlnodeptr> Copy for Xmlnodeset<Xmlnodeptr> {}
impl<Xmlnodeptr> Clone for Xmlnodeset<Xmlnodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathAxis (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathaxis<Xmlchar, Xmlxpathaxisfunc> {
    pub name: *const Xmlchar,
    pub func: Xmlxpathaxisfunc,
}
impl<Xmlchar, Xmlxpathaxisfunc: Copy> Copy for Xmlxpathaxis<Xmlchar, Xmlxpathaxisfunc> {}
impl<Xmlchar, Xmlxpathaxisfunc: Copy> Clone for Xmlxpathaxis<Xmlchar, Xmlxpathaxisfunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlXPathType (shared layout, round 83).
#[repr(C)]
pub struct Xmlxpathtype<Xmlchar, Xmlxpathconvertfunc> {
    pub name: *const Xmlchar,
    pub func: Xmlxpathconvertfunc,
}
impl<Xmlchar, Xmlxpathconvertfunc: Copy> Copy for Xmlxpathtype<Xmlchar, Xmlxpathconvertfunc> {}
impl<Xmlchar, Xmlxpathconvertfunc: Copy> Clone for Xmlxpathtype<Xmlchar, Xmlxpathconvertfunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlStartTag (shared layout, round 83).
#[repr(C)]
pub struct Xmlstarttag {
    _private: [u8; 0],
}
impl Copy for Xmlstarttag {}
impl Clone for Xmlstarttag {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlParserCtxt (shared layout, round 83).
#[repr(C)]
pub struct Xmlparserctxt<Xmlsaxhandler, Xmldocptr, Xmlchar, Xmlparserinputptr, Xmlnodeptr, Xmlparsernodeinfoseq, Xmlvalidctxt, Xmlparserinputstate, Xmldictptr, Xmlstarttag, Xmlhashtableptr, Xmlattrptr, Xmlerror, Xmlparsermode, Xmlparsernodeinfo> {
    pub sax: *mut Xmlsaxhandler,
    pub userData: *mut core::ffi::c_void,
    pub myDoc: Xmldocptr,
    pub wellFormed: core::ffi::c_int,
    pub replaceEntities: core::ffi::c_int,
    pub version: *const Xmlchar,
    pub encoding: *const Xmlchar,
    pub standalone: core::ffi::c_int,
    pub html: core::ffi::c_int,
    pub input: Xmlparserinputptr,
    pub inputNr: core::ffi::c_int,
    pub inputMax: core::ffi::c_int,
    pub inputTab: *mut Xmlparserinputptr,
    pub node: Xmlnodeptr,
    pub nodeNr: core::ffi::c_int,
    pub nodeMax: core::ffi::c_int,
    pub nodeTab: *mut Xmlnodeptr,
    pub record_info: core::ffi::c_int,
    pub node_seq: Xmlparsernodeinfoseq,
    pub errNo: core::ffi::c_int,
    pub hasExternalSubset: core::ffi::c_int,
    pub hasPErefs: core::ffi::c_int,
    pub external: core::ffi::c_int,
    pub valid: core::ffi::c_int,
    pub validate: core::ffi::c_int,
    pub vctxt: Xmlvalidctxt,
    pub instate: Xmlparserinputstate,
    pub token: core::ffi::c_int,
    pub directory: *mut core::ffi::c_char,
    pub name: *const Xmlchar,
    pub nameNr: core::ffi::c_int,
    pub nameMax: core::ffi::c_int,
    pub nameTab: *mut *const Xmlchar,
    pub nbChars: core::ffi::c_long,
    pub checkIndex: core::ffi::c_long,
    pub keepBlanks: core::ffi::c_int,
    pub disableSAX: core::ffi::c_int,
    pub inSubset: core::ffi::c_int,
    pub intSubName: *const Xmlchar,
    pub extSubURI: *mut Xmlchar,
    pub extSubSystem: *mut Xmlchar,
    pub space: *mut core::ffi::c_int,
    pub spaceNr: core::ffi::c_int,
    pub spaceMax: core::ffi::c_int,
    pub spaceTab: *mut core::ffi::c_int,
    pub depth: core::ffi::c_int,
    pub entity: Xmlparserinputptr,
    pub charset: core::ffi::c_int,
    pub nodelen: core::ffi::c_int,
    pub nodemem: core::ffi::c_int,
    pub pedantic: core::ffi::c_int,
    pub _private: *mut core::ffi::c_void,
    pub loadsubset: core::ffi::c_int,
    pub linenumbers: core::ffi::c_int,
    pub catalogs: *mut core::ffi::c_void,
    pub recovery: core::ffi::c_int,
    pub progressive: core::ffi::c_int,
    pub dict: Xmldictptr,
    pub atts: *mut *const Xmlchar,
    pub maxatts: core::ffi::c_int,
    pub docdict: core::ffi::c_int,
    pub str_xml: *const Xmlchar,
    pub str_xmlns: *const Xmlchar,
    pub str_xml_ns: *const Xmlchar,
    pub sax2: core::ffi::c_int,
    pub nsNr: core::ffi::c_int,
    pub nsMax: core::ffi::c_int,
    pub nsTab: *mut *const Xmlchar,
    pub attallocs: *mut core::ffi::c_int,
    pub pushTab: *mut Xmlstarttag,
    pub attsDefault: Xmlhashtableptr,
    pub attsSpecial: Xmlhashtableptr,
    pub nsWellFormed: core::ffi::c_int,
    pub options: core::ffi::c_int,
    pub dictNames: core::ffi::c_int,
    pub freeElemsNr: core::ffi::c_int,
    pub freeElems: Xmlnodeptr,
    pub freeAttrsNr: core::ffi::c_int,
    pub freeAttrs: Xmlattrptr,
    pub lastError: Xmlerror,
    pub parseMode: Xmlparsermode,
    pub nbentities: core::ffi::c_ulong,
    pub sizeentities: core::ffi::c_ulong,
    pub nodeInfo: *mut Xmlparsernodeinfo,
    pub nodeInfoNr: core::ffi::c_int,
    pub nodeInfoMax: core::ffi::c_int,
    pub nodeInfoTab: *mut Xmlparsernodeinfo,
    pub input_id: core::ffi::c_int,
    pub sizeentcopy: core::ffi::c_ulong,
}
impl<Xmlsaxhandler, Xmldocptr: Copy, Xmlchar, Xmlparserinputptr: Copy, Xmlnodeptr: Copy, Xmlparsernodeinfoseq: Copy, Xmlvalidctxt: Copy, Xmlparserinputstate: Copy, Xmldictptr: Copy, Xmlstarttag, Xmlhashtableptr: Copy, Xmlattrptr: Copy, Xmlerror: Copy, Xmlparsermode: Copy, Xmlparsernodeinfo> Copy for Xmlparserctxt<Xmlsaxhandler, Xmldocptr, Xmlchar, Xmlparserinputptr, Xmlnodeptr, Xmlparsernodeinfoseq, Xmlvalidctxt, Xmlparserinputstate, Xmldictptr, Xmlstarttag, Xmlhashtableptr, Xmlattrptr, Xmlerror, Xmlparsermode, Xmlparsernodeinfo> {}
impl<Xmlsaxhandler, Xmldocptr: Copy, Xmlchar, Xmlparserinputptr: Copy, Xmlnodeptr: Copy, Xmlparsernodeinfoseq: Copy, Xmlvalidctxt: Copy, Xmlparserinputstate: Copy, Xmldictptr: Copy, Xmlstarttag, Xmlhashtableptr: Copy, Xmlattrptr: Copy, Xmlerror: Copy, Xmlparsermode: Copy, Xmlparsernodeinfo> Clone for Xmlparserctxt<Xmlsaxhandler, Xmldocptr, Xmlchar, Xmlparserinputptr, Xmlnodeptr, Xmlparsernodeinfoseq, Xmlvalidctxt, Xmlparserinputstate, Xmldictptr, Xmlstarttag, Xmlhashtableptr, Xmlattrptr, Xmlerror, Xmlparsermode, Xmlparsernodeinfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlParserNodeInfo (shared layout, round 83).
#[repr(C)]
pub struct Xmlparsernodeinfo<Xmlnode> {
    pub node: *const Xmlnode,
    pub begin_pos: core::ffi::c_ulong,
    pub begin_line: core::ffi::c_ulong,
    pub end_pos: core::ffi::c_ulong,
    pub end_line: core::ffi::c_ulong,
}
impl<Xmlnode> Copy for Xmlparsernodeinfo<Xmlnode> {}
impl<Xmlnode> Clone for Xmlparsernodeinfo<Xmlnode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlParserNodeInfoSeq (shared layout, round 83).
#[repr(C)]
pub struct Xmlparsernodeinfoseq<Xmlparsernodeinfo> {
    pub maximum: core::ffi::c_ulong,
    pub length: core::ffi::c_ulong,
    pub buffer: *mut Xmlparsernodeinfo,
}
impl<Xmlparsernodeinfo> Copy for Xmlparsernodeinfoseq<Xmlparsernodeinfo> {}
impl<Xmlparsernodeinfo> Clone for Xmlparsernodeinfoseq<Xmlparsernodeinfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Nominal _xmlXPathParserContext (round 186): context Self-constructs
/// NominalXmlXPathContext to break context -> funcLookup -> function ->
/// parser -> context alias cycle.
#[repr(C)]
pub struct NominalXmlXPathParserContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {
    pub cur: *const Char,
    pub base: *const Char,
    pub error: core::ffi::c_int,
    pub context: *mut NominalXmlXPathContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict>,
    pub value: ObjectPtr,
    pub valueNr: core::ffi::c_int,
    pub valueMax: core::ffi::c_int,
    pub valueTab: *mut ObjectPtr,
    pub comp: CompPtr,
    pub xptr: core::ffi::c_int,
    pub ancestor: Node,
    pub valueFrame: core::ffi::c_int,
}
impl<Doc, Node: Copy, Hash, Type, Ns, Char, ObjectPtr: Copy, CompPtr: Copy, VarFunc, ErrorFunc, XmlError, Dict> Copy for NominalXmlXPathParserContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {}
impl<Doc, Node: Copy, Hash, Type, Ns, Char, ObjectPtr: Copy, CompPtr: Copy, VarFunc, ErrorFunc, XmlError, Dict> Clone for NominalXmlXPathParserContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {
    fn clone(&self) -> Self { *self }
}
/// Nominal _xmlXPathContext (round 186).
#[repr(C)]
pub struct NominalXmlXPathContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {
    pub doc: Doc,
    pub node: Node,
    pub nb_variables_unused: core::ffi::c_int,
    pub max_variables_unused: core::ffi::c_int,
    pub varHash: Hash,
    pub nb_types: core::ffi::c_int,
    pub max_types: core::ffi::c_int,
    pub types: Type,
    pub nb_funcs_unused: core::ffi::c_int,
    pub max_funcs_unused: core::ffi::c_int,
    pub funcHash: Hash,
    pub nb_axis: core::ffi::c_int,
    pub max_axis: core::ffi::c_int,
    pub axis: *mut NominalXmlXPathAxis<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict>,
    pub namespaces: *mut Ns,
    pub nsNr: core::ffi::c_int,
    pub user: *mut core::ffi::c_void,
    pub contextSize: core::ffi::c_int,
    pub proximityPosition: core::ffi::c_int,
    pub xptr: core::ffi::c_int,
    pub here: Node,
    pub origin: Node,
    pub nsHash: Hash,
    pub varLookupFunc: VarFunc,
    pub varLookupData: *mut core::ffi::c_void,
    pub extra: *mut core::ffi::c_void,
    pub function: *const Char,
    pub functionURI: *const Char,
    pub funcLookupFunc: Option<unsafe fn(*mut core::ffi::c_void, *const Char, *const Char) -> Option<unsafe fn(*mut NominalXmlXPathParserContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict>, core::ffi::c_int)>>,
    pub funcLookupData: *mut core::ffi::c_void,
    pub tmpNsList: *mut Ns,
    pub tmpNsNr: core::ffi::c_int,
    pub userData: *mut core::ffi::c_void,
    pub error: ErrorFunc,
    pub lastError: XmlError,
    pub debugNode: Node,
    pub dict: Dict,
    pub flags: core::ffi::c_int,
    pub cache: *mut core::ffi::c_void,
    pub opLimit: core::ffi::c_ulong,
    pub opCount: core::ffi::c_ulong,
    pub depth: core::ffi::c_int,
}
impl<Doc: Copy, Node: Copy, Hash: Copy, Type: Copy, Ns, Char, ObjectPtr, CompPtr, VarFunc: Copy, ErrorFunc: Copy, XmlError: Copy, Dict: Copy> Copy for NominalXmlXPathContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {}
impl<Doc: Copy, Node: Copy, Hash: Copy, Type: Copy, Ns, Char, ObjectPtr, CompPtr, VarFunc: Copy, ErrorFunc: Copy, XmlError: Copy, Dict: Copy> Clone for NominalXmlXPathContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {
    fn clone(&self) -> Self { *self }
}

/// Nominal _xmlXPathAxis (round 186): func Self-constructs parser type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalXmlXPathAxis<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict> {
    pub name: *const Char,
    pub func: Option<unsafe fn(*mut NominalXmlXPathParserContext<Doc, Node, Hash, Type, Ns, Char, ObjectPtr, CompPtr, VarFunc, ErrorFunc, XmlError, Dict>, ObjectPtr) -> ObjectPtr>,
}
