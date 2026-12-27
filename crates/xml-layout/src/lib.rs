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
