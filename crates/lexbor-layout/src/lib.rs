#![forbid(unsafe_code)]

//! Shared `repr(C)` layout types for the lexbor core containers.
//! Every translated TU used to carry its own copy of these
//! definitions; TUs now alias the canonical types here instead.
//! Defining pointer-bearing layout types is safe code: only
//! dereferencing them needs unsafe, which stays in the adapters.

/// lexbor_array_t (lexbor/core/array.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborArray {
    pub list: *mut *mut core::ffi::c_void,
    pub size: usize,
    pub length: usize,
}

/// lexbor_mem_t (lexbor/core/mem.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMem {
    pub chunk: *mut LexborMemChunk,
    pub chunk_first: *mut LexborMemChunk,
    pub chunk_min_size: usize,
    pub chunk_length: usize,
}

/// lexbor_mem_chunk_t (lexbor/core/mem.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMemChunk {
    pub data: *mut u8,
    pub length: usize,
    pub size: usize,
    pub next: *mut LexborMemChunk,
    pub prev: *mut LexborMemChunk,
}

/// lexbor_dobject_t (lexbor/core/dobject.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborDobject {
    pub mem: *mut LexborMem,
    pub cache: *mut LexborArray,
    pub allocated: usize,
    pub struct_size: usize,
}

/// lexbor_bst_t (lexbor/core/bst.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborBst {
    pub dobject: *mut LexborDobject,
    pub root: *mut LexborBstEntry,
    pub tree_length: usize,
}

/// lexbor_bst_entry_t (lexbor/core/bst.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborBstEntry {
    pub value: *mut core::ffi::c_void,
    pub right: *mut LexborBstEntry,
    pub left: *mut LexborBstEntry,
    pub next: *mut LexborBstEntry,
    pub parent: *mut LexborBstEntry,
    pub size: usize,
}

/// lexbor_mraw_t (lexbor/core/mraw.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMraw {
    pub mem: *mut LexborMem,
    pub cache: *mut LexborBst,
    pub ref_count: usize,
}

/// lexbor_str_t (lexbor/core/str.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborStr {
    pub data: *mut u8,
    pub length: usize,
}

/// lexbor_hash_entry u union (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub union LexborHashEntryU {
    pub long_str: *mut u8,
    pub short_str: [u8; 17],
}

/// lexbor_hash_entry_t (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborHashEntry {
    pub u: LexborHashEntryU,
    pub length: usize,
    pub next: *mut LexborHashEntry,
}

/// lexbor_hash_t (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborHash {
    pub entries: *mut LexborDobject,
    pub mraw: *mut LexborMraw,
    pub table: *mut *mut LexborHashEntry,
    pub table_size: usize,
    pub struct_size: usize,
}

const _: () = {
    assert!(core::mem::size_of::<LexborArray>() == 24);
    assert!(core::mem::size_of::<LexborMem>() == 32);
    assert!(core::mem::size_of::<LexborMemChunk>() == 40);
    assert!(core::mem::size_of::<LexborDobject>() == 32);
    assert!(core::mem::size_of::<LexborBst>() == 24);
    assert!(core::mem::size_of::<LexborBstEntry>() == 48);
    assert!(core::mem::size_of::<LexborMraw>() == 24);
    assert!(core::mem::size_of::<LexborStr>() == 16);
    assert!(core::mem::size_of::<LexborHashEntryU>() == 24);
    assert!(core::mem::size_of::<LexborHashEntry>() == 40);
    assert!(core::mem::offset_of!(LexborHashEntry, next) == 32);
    assert!(core::mem::size_of::<LexborHash>() == 40);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lexbor_css_layout_sizes() {
        assert_eq!(core::mem::size_of::<LxbCssSyntaxDeclarationOffset>(), 40);
    }
    #[test]
    fn lexbor_layout_sizes() {
        assert_eq!(core::mem::size_of::<LexborHashEntry>(), 40);
        assert_eq!(core::mem::size_of::<LexborMemChunk>(), 40);
        assert_eq!(core::mem::offset_of!(LexborHash, table), 16);
    }
}

/// lexbor_avl_node_t (lexbor/core/avl.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborAvlNode {
    pub type_0: usize,
    pub height: core::ffi::c_short,
    pub value: *mut core::ffi::c_void,
    pub left: *mut LexborAvlNode,
    pub right: *mut LexborAvlNode,
    pub parent: *mut LexborAvlNode,
}

/// lexbor_array_obj_t (lexbor/core/array_obj.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborArrayObj {
    pub list: *mut u8,
    pub size: usize,
    pub length: usize,
    pub struct_size: usize,
}

const _: () = {
    assert!(core::mem::size_of::<LexborAvlNode>() == 48);
    assert!(core::mem::offset_of!(LexborAvlNode, value) == 16);
    assert!(core::mem::size_of::<LexborArrayObj>() == 32);
};

/// lxb_dom_event_target_t (lexbor/dom/interfaces/event_target.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbDomEventTarget {
    pub events: *mut core::ffi::c_void,
}

/// lxb_dom_node_t (lexbor/dom/interfaces/node.h).
#[repr(C)]
pub struct LxbDomNode<Doc> {
    pub event_target: LxbDomEventTarget,
    pub local_name: usize,
    pub prefix: usize,
    pub ns: usize,
    pub owner_document: *mut Doc,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub parent: *mut Self,
    pub first_child: *mut Self,
    pub last_child: *mut Self,
    pub user: *mut core::ffi::c_void,
    pub type_0: core::ffi::c_uint,
    pub line: usize,
}

/// lxb_dom_attr_t (lexbor/dom/interfaces/attr.h).
#[repr(C)]
pub struct LxbDomAttr<Doc, Str, Element> {
    pub node: LxbDomNode<Doc>,
    pub upper_name: usize,
    pub qualified_name: usize,
    pub value: *mut Str,
    pub owner: *mut Element,
    pub next: *mut Self,
    pub prev: *mut Self,
}

/// lxb_dom_element_t (lexbor/dom/interfaces/element.h).
#[repr(C)]
pub struct LxbDomElement<Doc, Str, Avl> {
    pub node: LxbDomNode<Doc>,
    pub upper_name: usize,
    pub qualified_name: usize,
    pub is_value: *mut Str,
    pub first_attr: *mut LxbDomAttr<Doc, Str, Self>,
    pub last_attr: *mut LxbDomAttr<Doc, Str, Self>,
    pub attr_id: *mut LxbDomAttr<Doc, Str, Self>,
    pub attr_class: *mut LxbDomAttr<Doc, Str, Self>,
    pub style: *mut Avl,
    pub list: *mut core::ffi::c_void,
    pub custom_state: core::ffi::c_uint,
}

/// lxb_dom_document_node_cb_t (lexbor/dom/interfaces/document.h).
#[repr(C)]
pub struct LxbDomDocumentNodeCb<Doc> {
    pub insert: Option<unsafe extern "C" fn(*mut LxbDomNode<Doc>) -> core::ffi::c_uint>,
    pub remove: Option<unsafe extern "C" fn(*mut LxbDomNode<Doc>) -> core::ffi::c_uint>,
    pub destroy: Option<unsafe extern "C" fn(*mut LxbDomNode<Doc>) -> core::ffi::c_uint>,
    pub set_value: Option<
        unsafe extern "C" fn(*mut LxbDomNode<Doc>, *const u8, usize) -> core::ffi::c_uint,
    >,
}

/// lxb_dom_document_t (lexbor/dom/interfaces/document.h).
#[repr(C)]
pub struct LxbDomDocument<DocType, Str, Avl, Mraw, Hash, Css> {
    pub node: LxbDomNode<Self>,
    pub compat_mode: core::ffi::c_uint,
    pub type_0: core::ffi::c_uint,
    pub doctype: *mut DocType,
    pub element: *mut LxbDomElement<Self, Str, Avl>,
    pub create_interface: Option<
        unsafe extern "C" fn(*mut Self, usize, usize) -> *mut core::ffi::c_void,
    >,
    pub clone_interface: Option<
        unsafe extern "C" fn(*mut Self, *const core::ffi::c_void) -> *mut core::ffi::c_void,
    >,
    pub destroy_interface: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut core::ffi::c_void,
    >,
    pub node_cb: *const LxbDomDocumentNodeCb<Self>,
    pub mraw: *mut Mraw,
    pub text: *mut Mraw,
    pub tags: *mut Hash,
    pub attrs: *mut Hash,
    pub prefix: *mut Hash,
    pub ns: *mut Hash,
    pub parser: *mut core::ffi::c_void,
    pub user: *mut core::ffi::c_void,
    pub css: *mut Css,
    pub tags_inherited: bool,
    pub ns_inherited: bool,
    pub scripting: bool,
}

/// Opaque lxb_dom_document_type_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbDomDocumentTypeOpaque {
    pub _unused: [u8; 0],
}

/// Opaque lxb_dom_document_css_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbDomDocumentCssOpaque {
    pub _unused: [u8; 0],
}

/// lxb_dom_attr_data_t (lexbor/dom/interfaces/attr.h).
#[repr(C)]
pub struct LxbDomAttrData<Entry> {
    pub entry: Entry,
    pub attr_id: usize,
    pub ref_count: usize,
    pub read_only: bool,
}

const _: () = {
    assert!(core::mem::size_of::<LxbDomEventTarget>() == 8);
    assert!(core::mem::size_of::<LxbDomNode<u8>>() == 104);
    assert!(core::mem::offset_of!(LxbDomNode<u8>, owner_document) == 32);
    assert!(core::mem::offset_of!(LxbDomNode<u8>, line) == 96);
    assert!(core::mem::size_of::<LxbDomAttr<u8, u8, u8>>() == 152);
    assert!(core::mem::size_of::<LxbDomElement<u8, u8, u8>>() == 184);
    assert!(core::mem::offset_of!(LxbDomElement<u8, u8, u8>, custom_state) == 176);
    assert!(core::mem::size_of::<LxbDomDocumentNodeCb<u8>>() == 32);
    assert!(core::mem::size_of::<LxbDomDocument<u8, u8, u8, u8, u8, u8>>() == 240);
    assert!(core::mem::offset_of!(LxbDomDocument<u8, u8, u8, u8, u8, u8>, css) == 224);
    assert!(core::mem::size_of::<LxbDomAttrData<LexborHashEntry>>() == 64);
};

impl<Doc> Copy for LxbDomNode<Doc> {}
impl<Doc> Clone for LxbDomNode<Doc> { fn clone(&self) -> Self { *self } }

impl<Doc, Str, Element> Copy for LxbDomAttr<Doc, Str, Element> {}
impl<Doc, Str, Element> Clone for LxbDomAttr<Doc, Str, Element> { fn clone(&self) -> Self { *self } }

impl<Doc, Str, Avl> Copy for LxbDomElement<Doc, Str, Avl> {}
impl<Doc, Str, Avl> Clone for LxbDomElement<Doc, Str, Avl> { fn clone(&self) -> Self { *self } }

impl<Doc> Copy for LxbDomDocumentNodeCb<Doc> {}
impl<Doc> Clone for LxbDomDocumentNodeCb<Doc> { fn clone(&self) -> Self { *self } }

impl<DocType, Str, Avl, Mraw, Hash, Css> Copy for LxbDomDocument<DocType, Str, Avl, Mraw, Hash, Css> {}
impl<DocType, Str, Avl, Mraw, Hash, Css> Clone for LxbDomDocument<DocType, Str, Avl, Mraw, Hash, Css> { fn clone(&self) -> Self { *self } }

impl<Entry: Copy> Copy for LxbDomAttrData<Entry> {}
impl<Entry: Copy> Clone for LxbDomAttrData<Entry> { fn clone(&self) -> Self { *self } }

/// Opaque lxb_html_tree_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlTreeOpaque {
    pub _unused: [u8; 0],
}

/// Opaque lxb_html_body_element_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlBodyElementOpaque {
    pub _unused: [u8; 0],
}

/// Opaque lxb_html_head_element_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlHeadElementOpaque {
    pub _unused: [u8; 0],
}

/// Opaque lxb_html_form_element_t as carried by most TUs.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlFormElementOpaque {
    pub _unused: [u8; 0],
}

/// lxb_html_document_parse_cb_t (lexbor/html/interfaces/document.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlDocumentParseCb<Tree, Node> {
    pub script: Option<unsafe extern "C" fn(*mut Tree, *mut Node) -> core::ffi::c_uint>,
    pub style: Option<unsafe extern "C" fn(*mut Tree, *mut Node) -> core::ffi::c_uint>,
}

/// lxb_html_document_t (lexbor/html/interfaces/document.h).
#[repr(C)]
pub struct LxbHtmlDocument<DomDoc, Head, Body, ParseCb> {
    pub dom_document: DomDoc,
    pub iframe_srcdoc: *mut core::ffi::c_void,
    pub head: *mut Head,
    pub body: *mut Body,
    pub parse_cb: *const ParseCb,
    pub done: Option<unsafe extern "C" fn(*mut Self) -> core::ffi::c_uint>,
    pub ready_state: core::ffi::c_uint,
    pub opt: core::ffi::c_uint,
}
impl<DomDoc: Copy, Head, Body, ParseCb> Copy for LxbHtmlDocument<DomDoc, Head, Body, ParseCb> {}
impl<DomDoc: Copy, Head, Body, ParseCb> Clone for LxbHtmlDocument<DomDoc, Head, Body, ParseCb> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_element_t (lexbor/html/interfaces/element.h).
#[repr(C)]
pub struct LxbHtmlElement<Element> {
    pub element: Element,
}
impl<Element: Copy> Copy for LxbHtmlElement<Element> {}
impl<Element: Copy> Clone for LxbHtmlElement<Element> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_token_attr_t (lexbor/html/token_attr.h).
#[repr(C)]
pub struct LxbHtmlTokenAttr<AttrData> {
    pub name_begin: *const u8,
    pub name_end: *const u8,
    pub value_begin: *const u8,
    pub value_end: *const u8,
    pub name: *const AttrData,
    pub value: *mut u8,
    pub value_size: usize,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub type_0: core::ffi::c_int,
}
impl<AttrData> Copy for LxbHtmlTokenAttr<AttrData> {}
impl<AttrData> Clone for LxbHtmlTokenAttr<AttrData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_token_t (lexbor/html/token.h).
#[repr(C)]
pub struct LxbHtmlToken<TokenAttr> {
    pub begin: *const u8,
    pub end: *const u8,
    pub line: usize,
    pub column: usize,
    pub text_start: *const u8,
    pub text_end: *const u8,
    pub attr_first: *mut TokenAttr,
    pub attr_last: *mut TokenAttr,
    pub base_element: *mut core::ffi::c_void,
    pub null_count: usize,
    pub tag_id: usize,
    pub type_0: core::ffi::c_int,
}
impl<TokenAttr> Copy for LxbHtmlToken<TokenAttr> {}
impl<TokenAttr> Clone for LxbHtmlToken<TokenAttr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_tokenizer_t (lexbor/html/tokenizer.h).
#[repr(C)]
pub struct LxbHtmlTokenizer<Token, Tree, Sbst> {
    pub state: Option<unsafe extern "C" fn(*mut Self, *const u8, *const u8) -> *const u8>,
    pub state_return: Option<unsafe extern "C" fn(*mut Self, *const u8, *const u8) -> *const u8>,
    pub callback_token_done: Option<
        unsafe extern "C" fn(*mut Self, *mut Token, *mut core::ffi::c_void) -> *mut Token,
    >,
    pub callback_token_ctx: *mut core::ffi::c_void,
    pub tags: *mut LexborHash,
    pub attrs: *mut LexborHash,
    pub attrs_mraw: *mut LexborMraw,
    pub mraw: *mut LexborMraw,
    pub token: *mut Token,
    pub dobj_token: *mut LexborDobject,
    pub dobj_token_attr: *mut LexborDobject,
    pub parse_errors: *mut LexborArrayObj,
    pub tree: *mut Tree,
    pub markup: *const u8,
    pub temp: *const u8,
    pub tmp_tag_id: usize,
    pub start: *mut u8,
    pub pos: *mut u8,
    pub end: *const u8,
    pub begin: *const u8,
    pub last: *const u8,
    pub current_line: usize,
    pub current_column: usize,
    pub entity: *const Sbst,
    pub entity_match: *const Sbst,
    pub entity_start: usize,
    pub entity_end: usize,
    pub entity_length: u32,
    pub entity_number: u32,
    pub is_attribute: bool,
    pub opt: core::ffi::c_uint,
    pub status: core::ffi::c_uint,
    pub is_eof: bool,
    pub utf8_buf: [u8; 4],
    pub utf8_buf_len: core::ffi::c_uint,
    pub base: *mut Self,
    pub ref_count: usize,
}
impl<Token, Tree, Sbst> Copy for LxbHtmlTokenizer<Token, Tree, Sbst> {}
impl<Token, Tree, Sbst> Clone for LxbHtmlTokenizer<Token, Tree, Sbst> {
    fn clone(&self) -> Self {
        *self
    }
}

const _: () = {
    assert!(core::mem::size_of::<LxbHtmlDocumentParseCb<u8, u8>>() == 16);
    assert!(
        core::mem::size_of::<
            LxbHtmlDocument<LxbDomDocument<u8, u8, u8, u8, u8, u8>, u8, u8, u8>,
        >() == 288
    );
    assert!(core::mem::size_of::<LxbHtmlTokenAttr<u8>>() == 80);
    assert!(core::mem::size_of::<LxbHtmlToken<u8>>() == 96);
    assert!(core::mem::size_of::<LxbHtmlTokenizer<u8, u8, u8>>() == 264);
    assert!(core::mem::offset_of!(LxbHtmlTokenizer<u8, u8, u8>, base) == 248);
};

/// lexbor_sbst_entry_static_t (lexbor/core/sbst.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborSbstEntryStatic {
    pub key: u8,
    pub value: [u8; 6],
    pub value_len: core::ffi::c_uchar,
    pub left: core::ffi::c_ushort,
    pub right: core::ffi::c_ushort,
    pub next: core::ffi::c_ushort,
}

const _: () = {
    assert!(core::mem::size_of::<LexborSbstEntryStatic>() == 14);
};

/// lxb_html_tree_pending_table_t (lexbor/html/tree.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LxbHtmlTreePendingTable {
    pub text_list: *mut LexborArrayObj,
    pub have_non_ws: bool,
}

/// lxb_html_tree_t full definition (lexbor/html/tree.h).
#[repr(C)]
pub struct LxbHtmlTree<Tokenizer, Document, Node, Form, Token, Attr> {
    pub tkz_ref: *mut Tokenizer,
    pub document: *mut Document,
    pub fragment: *mut Node,
    pub form: *mut Form,
    pub open_elements: *mut LexborArray,
    pub active_formatting: *mut LexborArray,
    pub template_insertion_modes: *mut LexborArrayObj,
    pub pending_table: LxbHtmlTreePendingTable,
    pub parse_errors: *mut LexborArrayObj,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: Option<unsafe fn(*mut Self, *mut Token) -> bool>,
    pub original_mode: Option<unsafe fn(*mut Self, *mut Token) -> bool>,
    pub before_append_attr: Option<
        unsafe fn(*mut Self, *mut Attr, *mut core::ffi::c_void) -> core::ffi::c_uint,
    >,
    pub status: core::ffi::c_uint,
    pub ref_count: usize,
}
impl<Tokenizer, Document, Node, Form, Token, Attr> Copy
    for LxbHtmlTree<Tokenizer, Document, Node, Form, Token, Attr>
{
}
impl<Tokenizer, Document, Node, Form, Token, Attr> Clone
    for LxbHtmlTree<Tokenizer, Document, Node, Form, Token, Attr>
{
    fn clone(&self) -> Self {
        *self
    }
}

const _: () = {
    assert!(core::mem::size_of::<LxbHtmlTreePendingTable>() == 16);
    assert!(core::mem::size_of::<LxbHtmlTree<u8, u8, u8, u8, u8, u8>>() == 128);
    assert!(core::mem::offset_of!(LxbHtmlTree<u8, u8, u8, u8, u8, u8>, mode) == 88);
};
/// Nominal lxb_html_document (round 185): parse_cb Self-cluster.
#[repr(C)]
pub struct NominalLxbHtmlDocument<DomDoc, Head, Body, Tree, Node> {
    pub dom_document: DomDoc,
    pub iframe_srcdoc: *mut core::ffi::c_void,
    pub head: *mut Head,
    pub body: *mut Body,
    pub parse_cb: *const LxbHtmlDocumentParseCb<Tree, Node>,
    pub done: Option<unsafe extern "C" fn(*mut Self) -> core::ffi::c_uint>,
    pub ready_state: core::ffi::c_uint,
    pub opt: core::ffi::c_uint,
}
impl<DomDoc: Copy, Head, Body, Tree, Node> Copy for NominalLxbHtmlDocument<DomDoc, Head, Body, Tree, Node> {}
impl<DomDoc: Copy, Head, Body, Tree, Node> Clone for NominalLxbHtmlDocument<DomDoc, Head, Body, Tree, Node> {
    fn clone(&self) -> Self { *self }
}
/// Nominal lxb_html_tree concrete cluster (round 185): tokenizer
/// Self-constructed breaking tree<->tokenizer alias cycle.
#[repr(C)]
pub struct NominalLxbHtmlTree<DomDoc, Head, Body, Node, Form, Token, Attr> {
    pub tkz_ref: *mut LxbHtmlTokenizer<Token, Self, LexborSbstEntryStatic>,
    pub document: *mut NominalLxbHtmlDocument<DomDoc, Head, Body, Self, Node>,
    pub fragment: *mut Node,
    pub form: *mut Form,
    pub open_elements: *mut LexborArray,
    pub active_formatting: *mut LexborArray,
    pub template_insertion_modes: *mut LexborArrayObj,
    pub pending_table: LxbHtmlTreePendingTable,
    pub parse_errors: *mut LexborArrayObj,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: Option<unsafe fn(*mut Self, *mut Token) -> bool>,
    pub original_mode: Option<unsafe fn(*mut Self, *mut Token) -> bool>,
    pub before_append_attr: Option<unsafe fn(*mut Self, *mut Attr, *mut core::ffi::c_void) -> core::ffi::c_uint>,
    pub status: core::ffi::c_uint,
    pub ref_count: usize,
}
impl<DomDoc, Head, Body, Node, Form, Token, Attr> Copy for NominalLxbHtmlTree<DomDoc, Head, Body, Node, Form, Token, Attr> {}
impl<DomDoc, Head, Body, Node, Form, Token, Attr> Clone for NominalLxbHtmlTree<DomDoc, Head, Body, Node, Form, Token, Attr> {
    fn clone(&self) -> Self { *self }
}
const _: () = {
    assert!(core::mem::size_of::<NominalLxbHtmlTree<u8, u8, u8, u8, u8, u8, u8>>() == 128);
    assert!(core::mem::offset_of!(NominalLxbHtmlTree<u8, u8, u8, u8, u8, u8, u8>, mode) == 88);
};

/// lxb_css_syntax_token (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxToken<LxbCssSyntaxTokenU, LxbCssSyntaxTokenType, Uintptr> {
    pub types: LxbCssSyntaxTokenU,
    pub type_0: LxbCssSyntaxTokenType,
    pub offset: Uintptr,
    pub cloned: bool,
    pub next: *mut Self,
}
impl<LxbCssSyntaxTokenU: Copy, LxbCssSyntaxTokenType: Copy, Uintptr: Copy> Copy for LxbCssSyntaxToken<LxbCssSyntaxTokenU, LxbCssSyntaxTokenType, Uintptr> {}
impl<LxbCssSyntaxTokenU: Copy, LxbCssSyntaxTokenType: Copy, Uintptr: Copy> Clone for LxbCssSyntaxToken<LxbCssSyntaxTokenU, LxbCssSyntaxTokenType, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_u (shared layout, round 80).
#[repr(C)]
pub union LxbCssSyntaxTokenU<LxbCssSyntaxTokenBase: Copy, LxbCssSyntaxTokenComment: Copy, LxbCssSyntaxTokenNumber: Copy, LxbCssSyntaxTokenDimension: Copy, LxbCssSyntaxTokenPercentage: Copy, LxbCssSyntaxTokenHash: Copy, LxbCssSyntaxTokenString: Copy, LxbCssSyntaxTokenBadString: Copy, LxbCssSyntaxTokenDelim: Copy, LxbCssSyntaxTokenUnicodeRange: Copy, LxbCssSyntaxTokenLParenthesis: Copy, LxbCssSyntaxTokenRParenthesis: Copy, LxbCssSyntaxTokenCdc: Copy, LxbCssSyntaxTokenFunction: Copy, LxbCssSyntaxTokenIdent: Copy, LxbCssSyntaxTokenUrl: Copy, LxbCssSyntaxTokenBadUrl: Copy, LxbCssSyntaxTokenAtKeyword: Copy, LxbCssSyntaxTokenWhitespace: Copy, LxbCssSyntaxTokenTerminated: Copy> {
    pub base: LxbCssSyntaxTokenBase,
    pub comment: LxbCssSyntaxTokenComment,
    pub number: LxbCssSyntaxTokenNumber,
    pub dimension: LxbCssSyntaxTokenDimension,
    pub percentage: LxbCssSyntaxTokenPercentage,
    pub hash: LxbCssSyntaxTokenHash,
    pub string: LxbCssSyntaxTokenString,
    pub bad_string: LxbCssSyntaxTokenBadString,
    pub delim: LxbCssSyntaxTokenDelim,
    pub unicode_range: LxbCssSyntaxTokenUnicodeRange,
    pub lparenthesis: LxbCssSyntaxTokenLParenthesis,
    pub rparenthesis: LxbCssSyntaxTokenRParenthesis,
    pub cdc: LxbCssSyntaxTokenCdc,
    pub function: LxbCssSyntaxTokenFunction,
    pub ident: LxbCssSyntaxTokenIdent,
    pub url: LxbCssSyntaxTokenUrl,
    pub bad_url: LxbCssSyntaxTokenBadUrl,
    pub at_keyword: LxbCssSyntaxTokenAtKeyword,
    pub whitespace: LxbCssSyntaxTokenWhitespace,
    pub terminated: LxbCssSyntaxTokenTerminated,
}
impl<LxbCssSyntaxTokenBase: Copy, LxbCssSyntaxTokenComment: Copy, LxbCssSyntaxTokenNumber: Copy, LxbCssSyntaxTokenDimension: Copy, LxbCssSyntaxTokenPercentage: Copy, LxbCssSyntaxTokenHash: Copy, LxbCssSyntaxTokenString: Copy, LxbCssSyntaxTokenBadString: Copy, LxbCssSyntaxTokenDelim: Copy, LxbCssSyntaxTokenUnicodeRange: Copy, LxbCssSyntaxTokenLParenthesis: Copy, LxbCssSyntaxTokenRParenthesis: Copy, LxbCssSyntaxTokenCdc: Copy, LxbCssSyntaxTokenFunction: Copy, LxbCssSyntaxTokenIdent: Copy, LxbCssSyntaxTokenUrl: Copy, LxbCssSyntaxTokenBadUrl: Copy, LxbCssSyntaxTokenAtKeyword: Copy, LxbCssSyntaxTokenWhitespace: Copy, LxbCssSyntaxTokenTerminated: Copy> Copy for LxbCssSyntaxTokenU<LxbCssSyntaxTokenBase, LxbCssSyntaxTokenComment, LxbCssSyntaxTokenNumber, LxbCssSyntaxTokenDimension, LxbCssSyntaxTokenPercentage, LxbCssSyntaxTokenHash, LxbCssSyntaxTokenString, LxbCssSyntaxTokenBadString, LxbCssSyntaxTokenDelim, LxbCssSyntaxTokenUnicodeRange, LxbCssSyntaxTokenLParenthesis, LxbCssSyntaxTokenRParenthesis, LxbCssSyntaxTokenCdc, LxbCssSyntaxTokenFunction, LxbCssSyntaxTokenIdent, LxbCssSyntaxTokenUrl, LxbCssSyntaxTokenBadUrl, LxbCssSyntaxTokenAtKeyword, LxbCssSyntaxTokenWhitespace, LxbCssSyntaxTokenTerminated> {}
impl<LxbCssSyntaxTokenBase: Copy, LxbCssSyntaxTokenComment: Copy, LxbCssSyntaxTokenNumber: Copy, LxbCssSyntaxTokenDimension: Copy, LxbCssSyntaxTokenPercentage: Copy, LxbCssSyntaxTokenHash: Copy, LxbCssSyntaxTokenString: Copy, LxbCssSyntaxTokenBadString: Copy, LxbCssSyntaxTokenDelim: Copy, LxbCssSyntaxTokenUnicodeRange: Copy, LxbCssSyntaxTokenLParenthesis: Copy, LxbCssSyntaxTokenRParenthesis: Copy, LxbCssSyntaxTokenCdc: Copy, LxbCssSyntaxTokenFunction: Copy, LxbCssSyntaxTokenIdent: Copy, LxbCssSyntaxTokenUrl: Copy, LxbCssSyntaxTokenBadUrl: Copy, LxbCssSyntaxTokenAtKeyword: Copy, LxbCssSyntaxTokenWhitespace: Copy, LxbCssSyntaxTokenTerminated: Copy> Clone for LxbCssSyntaxTokenU<LxbCssSyntaxTokenBase, LxbCssSyntaxTokenComment, LxbCssSyntaxTokenNumber, LxbCssSyntaxTokenDimension, LxbCssSyntaxTokenPercentage, LxbCssSyntaxTokenHash, LxbCssSyntaxTokenString, LxbCssSyntaxTokenBadString, LxbCssSyntaxTokenDelim, LxbCssSyntaxTokenUnicodeRange, LxbCssSyntaxTokenLParenthesis, LxbCssSyntaxTokenRParenthesis, LxbCssSyntaxTokenCdc, LxbCssSyntaxTokenFunction, LxbCssSyntaxTokenIdent, LxbCssSyntaxTokenUrl, LxbCssSyntaxTokenBadUrl, LxbCssSyntaxTokenAtKeyword, LxbCssSyntaxTokenWhitespace, LxbCssSyntaxTokenTerminated> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_base (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenBase<LxbChar, Uintptr> {
    pub begin: *const LxbChar,
    pub length: usize,
    pub user_id: Uintptr,
}
impl<LxbChar, Uintptr: Copy> Copy for LxbCssSyntaxTokenBase<LxbChar, Uintptr> {}
impl<LxbChar, Uintptr: Copy> Clone for LxbCssSyntaxTokenBase<LxbChar, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_string (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenString<LxbCssSyntaxTokenBase, LxbChar> {
    pub base: LxbCssSyntaxTokenBase,
    pub data: *const LxbChar,
    pub length: usize,
}
impl<LxbCssSyntaxTokenBase: Copy, LxbChar> Copy for LxbCssSyntaxTokenString<LxbCssSyntaxTokenBase, LxbChar> {}
impl<LxbCssSyntaxTokenBase: Copy, LxbChar> Clone for LxbCssSyntaxTokenString<LxbCssSyntaxTokenBase, LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_unicode_range (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenUnicodeRange<LxbCssSyntaxTokenBase, LxbCodepoint> {
    pub base: LxbCssSyntaxTokenBase,
    pub start: LxbCodepoint,
    pub end: LxbCodepoint,
}
impl<LxbCssSyntaxTokenBase: Copy, LxbCodepoint: Copy> Copy for LxbCssSyntaxTokenUnicodeRange<LxbCssSyntaxTokenBase, LxbCodepoint> {}
impl<LxbCssSyntaxTokenBase: Copy, LxbCodepoint: Copy> Clone for LxbCssSyntaxTokenUnicodeRange<LxbCssSyntaxTokenBase, LxbCodepoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_delim (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenDelim<LxbCssSyntaxTokenBase, LxbCodepoint> {
    pub base: LxbCssSyntaxTokenBase,
    pub character: LxbCodepoint,
}
impl<LxbCssSyntaxTokenBase: Copy, LxbCodepoint: Copy> Copy for LxbCssSyntaxTokenDelim<LxbCssSyntaxTokenBase, LxbCodepoint> {}
impl<LxbCssSyntaxTokenBase: Copy, LxbCodepoint: Copy> Clone for LxbCssSyntaxTokenDelim<LxbCssSyntaxTokenBase, LxbCodepoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_number (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenNumber<LxbCssSyntaxTokenBase> {
    pub base: LxbCssSyntaxTokenBase,
    pub num: core::ffi::c_double,
    pub is_float: bool,
    pub have_sign: bool,
}
impl<LxbCssSyntaxTokenBase: Copy> Copy for LxbCssSyntaxTokenNumber<LxbCssSyntaxTokenBase> {}
impl<LxbCssSyntaxTokenBase: Copy> Clone for LxbCssSyntaxTokenNumber<LxbCssSyntaxTokenBase> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_token_dimension (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenDimension<LxbCssSyntaxTokenNumber, LxbCssSyntaxTokenString> {
    pub num: LxbCssSyntaxTokenNumber,
    pub str_0: LxbCssSyntaxTokenString,
}
impl<LxbCssSyntaxTokenNumber: Copy, LxbCssSyntaxTokenString: Copy> Copy for LxbCssSyntaxTokenDimension<LxbCssSyntaxTokenNumber, LxbCssSyntaxTokenString> {}
impl<LxbCssSyntaxTokenNumber: Copy, LxbCssSyntaxTokenString: Copy> Clone for LxbCssSyntaxTokenDimension<LxbCssSyntaxTokenNumber, LxbCssSyntaxTokenString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_tokenizer (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxTokenizer<LexborDobject, LexborArrayObj, LexborMraw, LxbCssSyntaxToken, LxbChar, LxbStatus> {
    pub tokens: *mut LexborDobject,
    pub parse_errors: *mut LexborArrayObj,
    pub mraw: *mut LexborMraw,
    pub first: *mut LxbCssSyntaxToken,
    pub last: *mut LxbCssSyntaxToken,
    pub in_begin: *const LxbChar,
    pub in_end: *const LxbChar,
    pub in_p: *const LxbChar,
    pub start: *mut LxbChar,
    pub pos: *mut LxbChar,
    pub end: *const LxbChar,
    pub offset: usize,
    pub opt: core::ffi::c_uint,
    pub status: LxbStatus,
    pub with_comment: bool,
    pub with_unicode_range: bool,
}
impl<LexborDobject, LexborArrayObj, LexborMraw, LxbCssSyntaxToken, LxbChar, LxbStatus: Copy> Copy for LxbCssSyntaxTokenizer<LexborDobject, LexborArrayObj, LexborMraw, LxbCssSyntaxToken, LxbChar, LxbStatus> {}
impl<LexborDobject, LexborArrayObj, LexborMraw, LxbCssSyntaxToken, LxbChar, LxbStatus: Copy> Clone for LxbCssSyntaxTokenizer<LexborDobject, LexborArrayObj, LexborMraw, LxbCssSyntaxToken, LxbChar, LxbStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector_list (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSelectorList<LxbCssSelector, LxbCssMemory, LxbCssSelectorSpecificity> {
    pub first: *mut LxbCssSelector,
    pub last: *mut LxbCssSelector,
    pub parent: *mut LxbCssSelector,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub memory: *mut LxbCssMemory,
    pub specificity: LxbCssSelectorSpecificity,
}
impl<LxbCssSelector, LxbCssMemory, LxbCssSelectorSpecificity: Copy> Copy for LxbCssSelectorList<LxbCssSelector, LxbCssMemory, LxbCssSelectorSpecificity> {}
impl<LxbCssSelector, LxbCssMemory, LxbCssSelectorSpecificity: Copy> Clone for LxbCssSelectorList<LxbCssSelector, LxbCssMemory, LxbCssSelectorSpecificity> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_memory (shared layout, round 80).
#[repr(C)]
pub struct LxbCssMemory<LexborDobject, LexborMraw> {
    pub objs: *mut LexborDobject,
    pub mraw: *mut LexborMraw,
    pub tree: *mut LexborMraw,
    pub ref_count: usize,
}
impl<LexborDobject, LexborMraw> Copy for LxbCssMemory<LexborDobject, LexborMraw> {}
impl<LexborDobject, LexborMraw> Clone for LxbCssMemory<LexborDobject, LexborMraw> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSelector<LxbCssSelectorType, LxbCssSelectorCombinator, LexborStr, LxbCssSelectorU, LxbCssSelectorList> {
    pub type_0: LxbCssSelectorType,
    pub combinator: LxbCssSelectorCombinator,
    pub name: LexborStr,
    pub ns: LexborStr,
    pub u: LxbCssSelectorU,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub list: *mut LxbCssSelectorList,
}
impl<LxbCssSelectorType: Copy, LxbCssSelectorCombinator: Copy, LexborStr: Copy, LxbCssSelectorU: Copy, LxbCssSelectorList> Copy for LxbCssSelector<LxbCssSelectorType, LxbCssSelectorCombinator, LexborStr, LxbCssSelectorU, LxbCssSelectorList> {}
impl<LxbCssSelectorType: Copy, LxbCssSelectorCombinator: Copy, LexborStr: Copy, LxbCssSelectorU: Copy, LxbCssSelectorList> Clone for LxbCssSelector<LxbCssSelectorType, LxbCssSelectorCombinator, LexborStr, LxbCssSelectorU, LxbCssSelectorList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector_u (shared layout, round 80).
#[repr(C)]
pub union LxbCssSelectorU<LxbCssSelectorAttribute: Copy, LxbCssSelectorPseudo: Copy> {
    pub attribute: LxbCssSelectorAttribute,
    pub pseudo: LxbCssSelectorPseudo,
}
impl<LxbCssSelectorAttribute: Copy, LxbCssSelectorPseudo: Copy> Copy for LxbCssSelectorU<LxbCssSelectorAttribute, LxbCssSelectorPseudo> {}
impl<LxbCssSelectorAttribute: Copy, LxbCssSelectorPseudo: Copy> Clone for LxbCssSelectorU<LxbCssSelectorAttribute, LxbCssSelectorPseudo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector_pseudo_t (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSelectorPseudo {
    pub type_0: core::ffi::c_uint,
    pub data: *mut core::ffi::c_void,
}
impl Copy for LxbCssSelectorPseudo {}
impl Clone for LxbCssSelectorPseudo {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector_attribute_t (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSelectorAttribute<LxbCssSelectorMatch, LxbCssSelectorModifier, LexborStr> {
    pub match_0: LxbCssSelectorMatch,
    pub modifier: LxbCssSelectorModifier,
    pub value: LexborStr,
}
impl<LxbCssSelectorMatch: Copy, LxbCssSelectorModifier: Copy, LexborStr: Copy> Copy for LxbCssSelectorAttribute<LxbCssSelectorMatch, LxbCssSelectorModifier, LexborStr> {}
impl<LxbCssSelectorMatch: Copy, LxbCssSelectorModifier: Copy, LexborStr: Copy> Clone for LxbCssSelectorAttribute<LxbCssSelectorMatch, LxbCssSelectorModifier, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_log_t (shared layout, round 80).
#[repr(C)]
pub struct LxbCssLog<LexborArrayObj, LexborMraw> {
    pub messages: LexborArrayObj,
    pub mraw: *mut LexborMraw,
    pub self_mraw: bool,
}
impl<LexborArrayObj: Copy, LexborMraw> Copy for LxbCssLog<LexborArrayObj, LexborMraw> {}
impl<LexborArrayObj: Copy, LexborMraw> Clone for LxbCssLog<LexborArrayObj, LexborMraw> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_parser (shared layout, round 80).
#[repr(C)]
pub struct LxbCssParser<LxbCssSyntaxTokenizer, LxbCssSelectors, LxbCssMemory, LxbCssSyntaxRule, LxbCssParserState, LxbCssSyntaxTokenType, LxbCssSyntaxToken, LexborStr, LxbCssLog, LxbCssParserStage, LxbCssSyntaxDeclarationOffset, LxbStatus> {
    pub tkz: *mut LxbCssSyntaxTokenizer,
    pub selectors: *mut LxbCssSelectors,
    pub memory: *mut LxbCssMemory,
    pub rules_begin: *mut LxbCssSyntaxRule,
    pub rules_end: *mut LxbCssSyntaxRule,
    pub rules: *mut LxbCssSyntaxRule,
    pub states_begin: *mut LxbCssParserState,
    pub states_end: *mut LxbCssParserState,
    pub states: *mut LxbCssParserState,
    pub types_begin: *mut LxbCssSyntaxTokenType,
    pub types_end: *mut LxbCssSyntaxTokenType,
    pub types_pos: *mut LxbCssSyntaxTokenType,
    pub token_end: LxbCssSyntaxToken,
    pub str_0: LexborStr,
    pub str_size: usize,
    pub log: *mut LxbCssLog,
    pub stage: LxbCssParserStage,
    pub offset: LxbCssSyntaxDeclarationOffset,
    pub loop_0: bool,
    pub fake_null: bool,
    pub my_tkz: bool,
    pub status: LxbStatus,
}
impl<LxbCssSyntaxTokenizer, LxbCssSelectors, LxbCssMemory, LxbCssSyntaxRule, LxbCssParserState, LxbCssSyntaxTokenType, LxbCssSyntaxToken: Copy, LexborStr: Copy, LxbCssLog, LxbCssParserStage: Copy, LxbCssSyntaxDeclarationOffset: Copy, LxbStatus: Copy> Copy for LxbCssParser<LxbCssSyntaxTokenizer, LxbCssSelectors, LxbCssMemory, LxbCssSyntaxRule, LxbCssParserState, LxbCssSyntaxTokenType, LxbCssSyntaxToken, LexborStr, LxbCssLog, LxbCssParserStage, LxbCssSyntaxDeclarationOffset, LxbStatus> {}
impl<LxbCssSyntaxTokenizer, LxbCssSelectors, LxbCssMemory, LxbCssSyntaxRule, LxbCssParserState, LxbCssSyntaxTokenType, LxbCssSyntaxToken: Copy, LexborStr: Copy, LxbCssLog, LxbCssParserStage: Copy, LxbCssSyntaxDeclarationOffset: Copy, LxbStatus: Copy> Clone for LxbCssParser<LxbCssSyntaxTokenizer, LxbCssSelectors, LxbCssMemory, LxbCssSyntaxRule, LxbCssParserState, LxbCssSyntaxTokenType, LxbCssSyntaxToken, LexborStr, LxbCssLog, LxbCssParserStage, LxbCssSyntaxDeclarationOffset, LxbStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_declaration_offset (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxDeclarationOffset {
    pub value_begin: usize,
    pub value_end: usize,
    pub important_begin: usize,
    pub important_end: usize,
    pub end: usize,
}
impl Copy for LxbCssSyntaxDeclarationOffset {}
impl Clone for LxbCssSyntaxDeclarationOffset {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_parser_state (shared layout, round 80).
#[repr(C)]
pub struct LxbCssParserState<LxbCssParserStateF> {
    pub state: LxbCssParserStateF,
    pub context: *mut core::ffi::c_void,
    pub root: bool,
}
impl<LxbCssParserStateF: Copy> Copy for LxbCssParserState<LxbCssParserStateF> {}
impl<LxbCssParserStateF: Copy> Clone for LxbCssParserState<LxbCssParserStateF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_rule (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxRule<Un, LxbCssSyntaxStateF, LxbCssParserStateF, LxbCssSyntaxTokenType> {
    pub phase: LxbCssSyntaxStateF,
    pub state: LxbCssParserStateF,
    pub back: LxbCssSyntaxStateF,
    pub back_state: LxbCssParserStateF,
    pub context: *mut core::ffi::c_void,
    pub context_old: *mut core::ffi::c_void,
    pub returned: *mut core::ffi::c_void,
    pub cbx: Un,
    pub offset: usize,
    pub deep: usize,
    pub begin: usize,
    pub block_end: LxbCssSyntaxTokenType,
    pub nested: bool,
    pub skip_consume: bool,
    pub important: bool,
    pub failed: bool,
}
impl<Un: Copy, LxbCssSyntaxStateF: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxTokenType: Copy> Copy for LxbCssSyntaxRule<Un, LxbCssSyntaxStateF, LxbCssParserStateF, LxbCssSyntaxTokenType> {}
impl<Un: Copy, LxbCssSyntaxStateF: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxTokenType: Copy> Clone for LxbCssSyntaxRule<Un, LxbCssSyntaxStateF, LxbCssParserStateF, LxbCssSyntaxTokenType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_pipe (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbPipe<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    pub cb: LxbCssSyntaxCbBase,
    pub prelude: LxbCssParserStateF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Copy for LxbCssSyntaxCbPipe<LxbCssSyntaxCbBase, LxbCssParserStateF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Clone for LxbCssSyntaxCbPipe<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_base (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbBase<LxbCssParserStateF, LxbCssSyntaxCbDoneF> {
    pub failed: LxbCssParserStateF,
    pub end: LxbCssSyntaxCbDoneF,
}
impl<LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy> Copy for LxbCssSyntaxCbBase<LxbCssParserStateF, LxbCssSyntaxCbDoneF> {}
impl<LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy> Clone for LxbCssSyntaxCbBase<LxbCssParserStateF, LxbCssSyntaxCbDoneF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_block (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbBlock<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginDeclarationsF, LxbCssSyntaxBeginQualifiedRuleF> {
    pub cb: LxbCssSyntaxCbBase,
    pub next: LxbCssParserStateF,
    pub at_rule: LxbCssSyntaxBeginAtRuleF,
    pub declarations: LxbCssSyntaxBeginDeclarationsF,
    pub qualified_rule: LxbCssSyntaxBeginQualifiedRuleF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxBeginAtRuleF: Copy, LxbCssSyntaxBeginDeclarationsF: Copy, LxbCssSyntaxBeginQualifiedRuleF: Copy> Copy for LxbCssSyntaxCbBlock<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginDeclarationsF, LxbCssSyntaxBeginQualifiedRuleF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxBeginAtRuleF: Copy, LxbCssSyntaxBeginDeclarationsF: Copy, LxbCssSyntaxBeginQualifiedRuleF: Copy> Clone for LxbCssSyntaxCbBlock<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginDeclarationsF, LxbCssSyntaxBeginQualifiedRuleF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_qualified_rule (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbQualifiedRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {
    pub cb: LxbCssSyntaxCbBase,
    pub prelude: LxbCssParserStateF,
    pub prelude_end: LxbCssSyntaxCbDoneF,
    pub block: LxbCssSyntaxBeginBlockF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy, LxbCssSyntaxBeginBlockF: Copy> Copy for LxbCssSyntaxCbQualifiedRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy, LxbCssSyntaxBeginBlockF: Copy> Clone for LxbCssSyntaxCbQualifiedRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_declarations (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbDeclarations<LxbCssSyntaxCbBase, LxbCssSyntaxDeclarationNameF, LxbCssSyntaxDeclarationEndF> {
    pub cb: LxbCssSyntaxCbBase,
    pub name: LxbCssSyntaxDeclarationNameF,
    pub end: LxbCssSyntaxDeclarationEndF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssSyntaxDeclarationNameF: Copy, LxbCssSyntaxDeclarationEndF: Copy> Copy for LxbCssSyntaxCbDeclarations<LxbCssSyntaxCbBase, LxbCssSyntaxDeclarationNameF, LxbCssSyntaxDeclarationEndF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssSyntaxDeclarationNameF: Copy, LxbCssSyntaxDeclarationEndF: Copy> Clone for LxbCssSyntaxCbDeclarations<LxbCssSyntaxCbBase, LxbCssSyntaxDeclarationNameF, LxbCssSyntaxDeclarationEndF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_at_rule (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbAtRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {
    pub cb: LxbCssSyntaxCbBase,
    pub prelude: LxbCssParserStateF,
    pub prelude_end: LxbCssSyntaxCbDoneF,
    pub block: LxbCssSyntaxBeginBlockF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy, LxbCssSyntaxBeginBlockF: Copy> Copy for LxbCssSyntaxCbAtRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxCbDoneF: Copy, LxbCssSyntaxBeginBlockF: Copy> Clone for LxbCssSyntaxCbAtRule<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxCbDoneF, LxbCssSyntaxBeginBlockF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_function (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbFunction<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    pub cb: LxbCssSyntaxCbBase,
    pub value: LxbCssParserStateF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Copy for LxbCssSyntaxCbFunction<LxbCssSyntaxCbBase, LxbCssParserStateF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Clone for LxbCssSyntaxCbFunction<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_components (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbComponents<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    pub cb: LxbCssSyntaxCbBase,
    pub prelude: LxbCssParserStateF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Copy for LxbCssSyntaxCbComponents<LxbCssSyntaxCbBase, LxbCssParserStateF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy> Clone for LxbCssSyntaxCbComponents<LxbCssSyntaxCbBase, LxbCssParserStateF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_cb_list_rules (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSyntaxCbListRules<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginQualifiedRuleF> {
    pub cb: LxbCssSyntaxCbBase,
    pub next: LxbCssParserStateF,
    pub at_rule: LxbCssSyntaxBeginAtRuleF,
    pub qualified_rule: LxbCssSyntaxBeginQualifiedRuleF,
}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxBeginAtRuleF: Copy, LxbCssSyntaxBeginQualifiedRuleF: Copy> Copy for LxbCssSyntaxCbListRules<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginQualifiedRuleF> {}
impl<LxbCssSyntaxCbBase: Copy, LxbCssParserStateF: Copy, LxbCssSyntaxBeginAtRuleF: Copy, LxbCssSyntaxBeginQualifiedRuleF: Copy> Clone for LxbCssSyntaxCbListRules<LxbCssSyntaxCbBase, LxbCssParserStateF, LxbCssSyntaxBeginAtRuleF, LxbCssSyntaxBeginQualifiedRuleF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selectors (shared layout, round 80).
#[repr(C)]
pub struct LxbCssSelectors<LxbCssSelectorList, LxbCssSelector, LxbCssSelectorCombinator, Uintptr> {
    pub list: *mut LxbCssSelectorList,
    pub list_last: *mut LxbCssSelectorList,
    pub parent: *mut LxbCssSelector,
    pub combinator: LxbCssSelectorCombinator,
    pub comb_default: LxbCssSelectorCombinator,
    pub error: Uintptr,
    pub status: bool,
    pub err_in_function: bool,
    pub failed: bool,
}
impl<LxbCssSelectorList, LxbCssSelector, LxbCssSelectorCombinator: Copy, Uintptr: Copy> Copy for LxbCssSelectors<LxbCssSelectorList, LxbCssSelector, LxbCssSelectorCombinator, Uintptr> {}
impl<LxbCssSelectorList, LxbCssSelector, LxbCssSelectorCombinator: Copy, Uintptr: Copy> Clone for LxbCssSelectors<LxbCssSelectorList, LxbCssSelector, LxbCssSelectorCombinator, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_comment (shared layout, round 81).
#[repr(C)]
pub struct LxbDomComment {
    pub _unused: [u8; 0],
}
impl Copy for LxbDomComment {}
impl Clone for LxbDomComment {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_character_data (shared layout, round 81).
#[repr(C)]
pub struct LxbDomCharacterData<LxbDomNode, LexborStr> {
    pub node: LxbDomNode,
    pub data: LexborStr,
}
impl<LxbDomNode: Copy, LexborStr: Copy> Copy for LxbDomCharacterData<LxbDomNode, LexborStr> {}
impl<LxbDomNode: Copy, LexborStr: Copy> Clone for LxbDomCharacterData<LxbDomNode, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_document_fragment (shared layout, round 81).
#[repr(C)]
pub struct LxbDomDocumentFragment<LxbDomNode, LxbDomElement> {
    pub node: LxbDomNode,
    pub host: *mut LxbDomElement,
}
impl<LxbDomNode: Copy, LxbDomElement> Copy for LxbDomDocumentFragment<LxbDomNode, LxbDomElement> {}
impl<LxbDomNode: Copy, LxbDomElement> Clone for LxbDomDocumentFragment<LxbDomNode, LxbDomElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_document_type (shared layout, round 81).
#[repr(C)]
pub struct LxbDomDocumentType<LxbDomNode, LxbDomAttrId, LexborStr> {
    pub node: LxbDomNode,
    pub name: LxbDomAttrId,
    pub public_id: LexborStr,
    pub system_id: LexborStr,
}
impl<LxbDomNode: Copy, LxbDomAttrId: Copy, LexborStr: Copy> Copy for LxbDomDocumentType<LxbDomNode, LxbDomAttrId, LexborStr> {}
impl<LxbDomNode: Copy, LxbDomAttrId: Copy, LexborStr: Copy> Clone for LxbDomDocumentType<LxbDomNode, LxbDomAttrId, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_tokenizer_error_t (shared layout, round 81).
#[repr(C)]
pub struct LxbHtmlTokenizerError<LxbChar, LxbHtmlTokenizerErrorId> {
    pub pos: *const LxbChar,
    pub id: LxbHtmlTokenizerErrorId,
}
impl<LxbChar, LxbHtmlTokenizerErrorId: Copy> Copy for LxbHtmlTokenizerError<LxbChar, LxbHtmlTokenizerErrorId> {}
impl<LxbChar, LxbHtmlTokenizerErrorId: Copy> Clone for LxbHtmlTokenizerError<LxbChar, LxbHtmlTokenizerErrorId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_tag_data_t (shared layout, round 81).
#[repr(C)]
pub struct LxbTagData<LexborHashEntry, LxbTagId> {
    pub entry: LexborHashEntry,
    pub tag_id: LxbTagId,
    pub ref_count: usize,
    pub read_only: bool,
}
impl<LexborHashEntry: Copy, LxbTagId: Copy> Copy for LxbTagData<LexborHashEntry, LxbTagId> {}
impl<LexborHashEntry: Copy, LxbTagId: Copy> Clone for LxbTagData<LexborHashEntry, LxbTagId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_encode_t (shared layout, round 81).
#[repr(C)]
pub struct LxbEncodingEncode<LxbEncodingData, LxbChar> {
    pub encoding_data: *const LxbEncodingData,
    pub buffer_out: *mut LxbChar,
    pub buffer_length: usize,
    pub buffer_used: usize,
    pub replace_to: *const LxbChar,
    pub replace_len: usize,
    pub state: core::ffi::c_uint,
}
impl<LxbEncodingData, LxbChar> Copy for LxbEncodingEncode<LxbEncodingData, LxbChar> {}
impl<LxbEncodingData, LxbChar> Clone for LxbEncodingEncode<LxbEncodingData, LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_data (shared layout, round 81).
#[repr(C)]
pub struct LxbEncodingData<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {
    pub encoding: LxbEncoding,
    pub encode: LxbEncodingEncodeF,
    pub decode: LxbEncodingDecodeF,
    pub encode_single: LxbEncodingEncodeSingleF,
    pub decode_single: LxbEncodingDecodeSingleF,
    pub name: *mut LxbChar,
}
impl<LxbEncoding: Copy, LxbEncodingEncodeF: Copy, LxbEncodingDecodeF: Copy, LxbEncodingEncodeSingleF: Copy, LxbEncodingDecodeSingleF: Copy, LxbChar> Copy for LxbEncodingData<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {}
impl<LxbEncoding: Copy, LxbEncodingEncodeF: Copy, LxbEncodingDecodeF: Copy, LxbEncodingEncodeSingleF: Copy, LxbEncodingDecodeSingleF: Copy, LxbChar> Clone for LxbEncodingData<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_decode_t (shared layout, round 81).
#[repr(C)]
pub struct LxbEncodingDecode<Un, LxbEncodingData, LxbCodepoint, LxbStatus> {
    pub encoding_data: *const LxbEncodingData,
    pub buffer_out: *mut LxbCodepoint,
    pub buffer_length: usize,
    pub buffer_used: usize,
    pub replace_to: *const LxbCodepoint,
    pub replace_len: usize,
    pub codepoint: LxbCodepoint,
    pub second_codepoint: LxbCodepoint,
    pub prepend: bool,
    pub have_error: bool,
    pub status: LxbStatus,
    pub u: Un,
}
impl<Un: Copy, LxbEncodingData, LxbCodepoint: Copy, LxbStatus: Copy> Copy for LxbEncodingDecode<Un, LxbEncodingData, LxbCodepoint, LxbStatus> {}
impl<Un: Copy, LxbEncodingData, LxbCodepoint: Copy, LxbStatus: Copy> Clone for LxbEncodingDecode<Un, LxbEncodingData, LxbCodepoint, LxbStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_shs_entry_t (shared layout, round 81).
#[repr(C)]
pub struct LexborShsEntry {
    pub key: *mut core::ffi::c_char,
    pub value: *mut core::ffi::c_void,
    pub key_len: usize,
    pub next: usize,
}
impl Copy for LexborShsEntry {}
impl Clone for LexborShsEntry {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_ctx_2022_jp_t (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingCtx2022Jp<LxbChar> {
    pub lead: LxbChar,
    pub prepand: LxbChar,
    pub state: core::ffi::c_uint,
    pub out_state: core::ffi::c_uint,
    pub out_flag: bool,
}
impl<LxbChar: Copy> Copy for LxbEncodingCtx2022Jp<LxbChar> {}
impl<LxbChar: Copy> Clone for LxbEncodingCtx2022Jp<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_ctx_euc_jp_t (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingCtxEucJp<LxbChar> {
    pub lead: LxbChar,
    pub is_jis0212: bool,
}
impl<LxbChar: Copy> Copy for LxbEncodingCtxEucJp<LxbChar> {}
impl<LxbChar: Copy> Clone for LxbEncodingCtxEucJp<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_ctx_gb18030_t (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingCtxGb18030<LxbChar> {
    pub first: LxbChar,
    pub second: LxbChar,
    pub third: LxbChar,
}
impl<LxbChar: Copy> Copy for LxbEncodingCtxGb18030<LxbChar> {}
impl<LxbChar: Copy> Clone for LxbEncodingCtxGb18030<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_ctx_utf_8_t (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingCtxUtf8<LxbChar> {
    pub need: core::ffi::c_uint,
    pub lower: LxbChar,
    pub upper: LxbChar,
}
impl<LxbChar: Copy> Copy for LxbEncodingCtxUtf8<LxbChar> {}
impl<LxbChar: Copy> Clone for LxbEncodingCtxUtf8<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_text (shared layout, round 83).
#[repr(C)]
pub struct LxbDomText<LxbDomCharacterData> {
    pub char_data: LxbDomCharacterData,
}
impl<LxbDomCharacterData: Copy> Copy for LxbDomText<LxbDomCharacterData> {}
impl<LxbDomCharacterData: Copy> Clone for LxbDomText<LxbDomCharacterData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRule<LxbCssRuleType, Next, LxbCssMemory> {
    pub type_0: LxbCssRuleType,
    pub next: *mut Next,
    pub prev: *mut Next,
    pub parent: *mut Next,
    pub memory: *mut LxbCssMemory,
    pub ref_count: usize,
}
impl<LxbCssRuleType: Copy, Next, LxbCssMemory> Copy for LxbCssRule<LxbCssRuleType, Next, LxbCssMemory> {}
impl<LxbCssRuleType: Copy, Next, LxbCssMemory> Clone for LxbCssRule<LxbCssRuleType, Next, LxbCssMemory> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_log_message_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssLogMessage<LexborStr, LxbCssLogType> {
    pub text: LexborStr,
    pub type_0: LxbCssLogType,
}
impl<LexborStr: Copy, LxbCssLogType: Copy> Copy for LxbCssLogMessage<LexborStr, LxbCssLogType> {}
impl<LexborStr: Copy, LxbCssLogType: Copy> Clone for LxbCssLogMessage<LexborStr, LxbCssLogType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_head_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlHeadElement {
    _private: [u8; 0],
}
impl Copy for LxbHtmlHeadElement {}
impl Clone for LxbHtmlHeadElement {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_form_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlFormElement {
    _private: [u8; 0],
}
impl Copy for LxbHtmlFormElement {}
impl Clone for LxbHtmlFormElement {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule_list (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleList<LxbCssRule> {
    pub rule: LxbCssRule,
    pub first: *mut LxbCssRule,
    pub last: *mut LxbCssRule,
}
impl<LxbCssRule: Copy> Copy for LxbCssRuleList<LxbCssRule> {}
impl<LxbCssRule: Copy> Clone for LxbCssRuleList<LxbCssRule> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_lch_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorLch<LxbCssValueNumberPercentage, LxbCssValueHue> {
    pub l: LxbCssValueNumberPercentage,
    pub c: LxbCssValueNumberPercentage,
    pub h: LxbCssValueHue,
    pub a: LxbCssValueNumberPercentage,
}
impl<LxbCssValueNumberPercentage: Copy, LxbCssValueHue: Copy> Copy for LxbCssValueColorLch<LxbCssValueNumberPercentage, LxbCssValueHue> {}
impl<LxbCssValueNumberPercentage: Copy, LxbCssValueHue: Copy> Clone for LxbCssValueColorLch<LxbCssValueNumberPercentage, LxbCssValueHue> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_number_percentage_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueNumberPercentage<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssValueNumberPercentage<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssValueNumberPercentage<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_percentage_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValuePercentage {
    pub num: core::ffi::c_double,
    pub is_float: bool,
}
impl Copy for LxbCssValuePercentage {}
impl Clone for LxbCssValuePercentage {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_hue_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueHue<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssValueHue<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssValueHue<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_angle_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueAngle<LxbCssUnitAngle> {
    pub num: core::ffi::c_double,
    pub is_float: bool,
    pub unit: LxbCssUnitAngle,
}
impl<LxbCssUnitAngle: Copy> Copy for LxbCssValueAngle<LxbCssUnitAngle> {}
impl<LxbCssUnitAngle: Copy> Clone for LxbCssValueAngle<LxbCssUnitAngle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_lab_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorLab<LxbCssValueNumberPercentage> {
    pub l: LxbCssValueNumberPercentage,
    pub a: LxbCssValueNumberPercentage,
    pub b: LxbCssValueNumberPercentage,
    pub alpha: LxbCssValueNumberPercentage,
}
impl<LxbCssValueNumberPercentage: Copy> Copy for LxbCssValueColorLab<LxbCssValueNumberPercentage> {}
impl<LxbCssValueNumberPercentage: Copy> Clone for LxbCssValueColorLab<LxbCssValueNumberPercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_hsla_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorHsla<LxbCssValueHue, LxbCssValuePercentageType, LxbCssValueNumberPercentage> {
    pub h: LxbCssValueHue,
    pub s: LxbCssValuePercentageType,
    pub l: LxbCssValuePercentageType,
    pub a: LxbCssValueNumberPercentage,
    pub old: bool,
}
impl<LxbCssValueHue: Copy, LxbCssValuePercentageType: Copy, LxbCssValueNumberPercentage: Copy> Copy for LxbCssValueColorHsla<LxbCssValueHue, LxbCssValuePercentageType, LxbCssValueNumberPercentage> {}
impl<LxbCssValueHue: Copy, LxbCssValuePercentageType: Copy, LxbCssValueNumberPercentage: Copy> Clone for LxbCssValueColorHsla<LxbCssValueHue, LxbCssValuePercentageType, LxbCssValueNumberPercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_percentage_type_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValuePercentageType<LxbCssValueType, LxbCssValuePercentage> {
    pub type_0: LxbCssValueType,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueType: Copy, LxbCssValuePercentage: Copy> Copy for LxbCssValuePercentageType<LxbCssValueType, LxbCssValuePercentage> {}
impl<LxbCssValueType: Copy, LxbCssValuePercentage: Copy> Clone for LxbCssValuePercentageType<LxbCssValueType, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_rgba_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorRgba<LxbCssValueNumberPercentage> {
    pub r: LxbCssValueNumberPercentage,
    pub g: LxbCssValueNumberPercentage,
    pub b: LxbCssValueNumberPercentage,
    pub a: LxbCssValueNumberPercentage,
    pub old: bool,
}
impl<LxbCssValueNumberPercentage: Copy> Copy for LxbCssValueColorRgba<LxbCssValueNumberPercentage> {}
impl<LxbCssValueNumberPercentage: Copy> Clone for LxbCssValueColorRgba<LxbCssValueNumberPercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_hex_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorHex<LxbCssValueColorHexRgba, LxbCssValueColorHexType> {
    pub rgba: LxbCssValueColorHexRgba,
    pub type_0: LxbCssValueColorHexType,
}
impl<LxbCssValueColorHexRgba: Copy, LxbCssValueColorHexType: Copy> Copy for LxbCssValueColorHex<LxbCssValueColorHexRgba, LxbCssValueColorHexType> {}
impl<LxbCssValueColorHexRgba: Copy, LxbCssValueColorHexType: Copy> Clone for LxbCssValueColorHex<LxbCssValueColorHexRgba, LxbCssValueColorHexType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_color_hex_rgba_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueColorHexRgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
impl Copy for LxbCssValueColorHexRgba {}
impl Clone for LxbCssValueColorHexRgba {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_integer_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueInteger {
    pub num: core::ffi::c_long,
}
impl Copy for LxbCssValueInteger {}
impl Clone for LxbCssValueInteger {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_length_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueLength<LxbCssUnit> {
    pub num: core::ffi::c_double,
    pub is_float: bool,
    pub unit: LxbCssUnit,
}
impl<LxbCssUnit: Copy> Copy for LxbCssValueLength<LxbCssUnit> {}
impl<LxbCssUnit: Copy> Clone for LxbCssValueLength<LxbCssUnit> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_value_length_type_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssValueLengthType<LxbCssValueType, LxbCssValueLength> {
    pub type_0: LxbCssValueType,
    pub length: LxbCssValueLength,
}
impl<LxbCssValueType: Copy, LxbCssValueLength: Copy> Copy for LxbCssValueLengthType<LxbCssValueType, LxbCssValueLength> {}
impl<LxbCssValueType: Copy, LxbCssValueLength: Copy> Clone for LxbCssValueLengthType<LxbCssValueType, LxbCssValueLength> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_ns_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbNsData<LexborHashEntry, LxbNsId> {
    pub entry: LexborHashEntry,
    pub ns_id: LxbNsId,
    pub ref_count: usize,
    pub read_only: bool,
}
impl<LexborHashEntry: Copy, LxbNsId: Copy> Copy for LxbNsData<LexborHashEntry, LxbNsId> {}
impl<LexborHashEntry: Copy, LxbNsId: Copy> Clone for LxbNsData<LexborHashEntry, LxbNsId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_processing_instruction (shared layout, round 83).
#[repr(C)]
pub struct LxbDomProcessingInstruction<LxbDomCharacterData, LexborStr> {
    pub char_data: LxbDomCharacterData,
    pub target: LexborStr,
}
impl<LxbDomCharacterData: Copy, LexborStr: Copy> Copy for LxbDomProcessingInstruction<LxbDomCharacterData, LexborStr> {}
impl<LxbDomCharacterData: Copy, LexborStr: Copy> Clone for LxbDomProcessingInstruction<LxbDomCharacterData, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_body_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlBodyElement {
    _private: [u8; 0],
}
impl Copy for LxbHtmlBodyElement {}
impl Clone for LxbHtmlBodyElement {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_template_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlTemplateElement<LxbHtmlElement, LxbDomDocumentFragment> {
    pub element: LxbHtmlElement,
    pub content: *mut LxbDomDocumentFragment,
}
impl<LxbHtmlElement: Copy, LxbDomDocumentFragment> Copy for LxbHtmlTemplateElement<LxbHtmlElement, LxbDomDocumentFragment> {}
impl<LxbHtmlElement: Copy, LxbDomDocumentFragment> Clone for LxbHtmlTemplateElement<LxbHtmlElement, LxbDomDocumentFragment> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_hash_insert (shared layout, round 83).
#[repr(C)]
pub struct LexborHashInsert<LexborHashIdF, LexborHashCmpF, LexborHashCopyF> {
    pub hash: LexborHashIdF,
    pub cmp: LexborHashCmpF,
    pub copy: LexborHashCopyF,
}
impl<LexborHashIdF: Copy, LexborHashCmpF: Copy, LexborHashCopyF: Copy> Copy for LexborHashInsert<LexborHashIdF, LexborHashCmpF, LexborHashCopyF> {}
impl<LexborHashIdF: Copy, LexborHashCmpF: Copy, LexborHashCopyF: Copy> Clone for LexborHashInsert<LexborHashIdF, LexborHashCmpF, LexborHashCopyF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property__custom_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyCustom<LexborStr> {
    pub name: LexborStr,
    pub value: LexborStr,
}
impl<LexborStr: Copy> Copy for LxbCssPropertyCustom<LexborStr> {}
impl<LexborStr: Copy> Clone for LxbCssPropertyCustom<LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property__undef_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyUndef<LxbCssPropertyType, LexborStr> {
    pub type_0: LxbCssPropertyType,
    pub value: LexborStr,
}
impl<LxbCssPropertyType: Copy, LexborStr: Copy> Copy for LxbCssPropertyUndef<LxbCssPropertyType, LexborStr> {}
impl<LxbCssPropertyType: Copy, LexborStr: Copy> Clone for LxbCssPropertyUndef<LxbCssPropertyType, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_align_content_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyAlignContent<LxbCssAlignContentType> {
    pub type_0: LxbCssAlignContentType,
}
impl<LxbCssAlignContentType: Copy> Copy for LxbCssPropertyAlignContent<LxbCssAlignContentType> {}
impl<LxbCssAlignContentType: Copy> Clone for LxbCssPropertyAlignContent<LxbCssAlignContentType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_align_items_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyAlignItems<LxbCssAlignItemsType> {
    pub type_0: LxbCssAlignItemsType,
}
impl<LxbCssAlignItemsType: Copy> Copy for LxbCssPropertyAlignItems<LxbCssAlignItemsType> {}
impl<LxbCssAlignItemsType: Copy> Clone for LxbCssPropertyAlignItems<LxbCssAlignItemsType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_align_self_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyAlignSelf<LxbCssAlignSelfType> {
    pub type_0: LxbCssAlignSelfType,
}
impl<LxbCssAlignSelfType: Copy> Copy for LxbCssPropertyAlignSelf<LxbCssAlignSelfType> {}
impl<LxbCssAlignSelfType: Copy> Clone for LxbCssPropertyAlignSelf<LxbCssAlignSelfType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_alignment_baseline_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyAlignmentBaseline<LxbCssAlignmentBaselineType> {
    pub type_0: LxbCssAlignmentBaselineType,
}
impl<LxbCssAlignmentBaselineType: Copy> Copy for LxbCssPropertyAlignmentBaseline<LxbCssAlignmentBaselineType> {}
impl<LxbCssAlignmentBaselineType: Copy> Clone for LxbCssPropertyAlignmentBaseline<LxbCssAlignmentBaselineType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_baseline_shift_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyBaselineShift<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssPropertyBaselineShift<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssPropertyBaselineShift<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_baseline_source_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyBaselineSource<LxbCssBaselineSourceType> {
    pub type_0: LxbCssBaselineSourceType,
}
impl<LxbCssBaselineSourceType: Copy> Copy for LxbCssPropertyBaselineSource<LxbCssBaselineSourceType> {}
impl<LxbCssBaselineSourceType: Copy> Clone for LxbCssPropertyBaselineSource<LxbCssBaselineSourceType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_border_left_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyBorderLeft<LxbCssValueType, LxbCssValueLengthType, LxbCssValueColor> {
    pub style: LxbCssValueType,
    pub width: LxbCssValueLengthType,
    pub color: LxbCssValueColor,
}
impl<LxbCssValueType: Copy, LxbCssValueLengthType: Copy, LxbCssValueColor: Copy> Copy for LxbCssPropertyBorderLeft<LxbCssValueType, LxbCssValueLengthType, LxbCssValueColor> {}
impl<LxbCssValueType: Copy, LxbCssValueLengthType: Copy, LxbCssValueColor: Copy> Clone for LxbCssPropertyBorderLeft<LxbCssValueType, LxbCssValueLengthType, LxbCssValueColor> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_box_sizing_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyBoxSizing<LxbCssBoxSizingType> {
    pub type_0: LxbCssBoxSizingType,
}
impl<LxbCssBoxSizingType: Copy> Copy for LxbCssPropertyBoxSizing<LxbCssBoxSizingType> {}
impl<LxbCssBoxSizingType: Copy> Clone for LxbCssPropertyBoxSizing<LxbCssBoxSizingType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_clear_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyClear<LxbCssClearType> {
    pub type_0: LxbCssClearType,
}
impl<LxbCssClearType: Copy> Copy for LxbCssPropertyClear<LxbCssClearType> {}
impl<LxbCssClearType: Copy> Clone for LxbCssPropertyClear<LxbCssClearType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_direction_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyDirection<LxbCssDirectionType> {
    pub type_0: LxbCssDirectionType,
}
impl<LxbCssDirectionType: Copy> Copy for LxbCssPropertyDirection<LxbCssDirectionType> {}
impl<LxbCssDirectionType: Copy> Clone for LxbCssPropertyDirection<LxbCssDirectionType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_display_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyDisplay<LxbCssDisplayType> {
    pub a: LxbCssDisplayType,
    pub b: LxbCssDisplayType,
    pub c: LxbCssDisplayType,
}
impl<LxbCssDisplayType: Copy> Copy for LxbCssPropertyDisplay<LxbCssDisplayType> {}
impl<LxbCssDisplayType: Copy> Clone for LxbCssPropertyDisplay<LxbCssDisplayType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_dominant_baseline_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyDominantBaseline<LxbCssDominantBaselineType> {
    pub type_0: LxbCssDominantBaselineType,
}
impl<LxbCssDominantBaselineType: Copy> Copy for LxbCssPropertyDominantBaseline<LxbCssDominantBaselineType> {}
impl<LxbCssDominantBaselineType: Copy> Clone for LxbCssPropertyDominantBaseline<LxbCssDominantBaselineType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_family_name (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFamilyName<Un> {
    pub generic: bool,
    pub u: Un,
    pub next: *mut Self,
    pub prev: *mut Self,
}
impl<Un: Copy> Copy for LxbCssPropertyFamilyName<Un> {}
impl<Un: Copy> Clone for LxbCssPropertyFamilyName<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_flex_direction_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFlexDirection<LxbCssFlexDirectionType> {
    pub type_0: LxbCssFlexDirectionType,
}
impl<LxbCssFlexDirectionType: Copy> Copy for LxbCssPropertyFlexDirection<LxbCssFlexDirectionType> {}
impl<LxbCssFlexDirectionType: Copy> Clone for LxbCssPropertyFlexDirection<LxbCssFlexDirectionType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_flex_flow_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFlexFlow<LxbCssFlexDirectionType, LxbCssFlexWrapType> {
    pub type_direction: LxbCssFlexDirectionType,
    pub wrap: LxbCssFlexWrapType,
}
impl<LxbCssFlexDirectionType: Copy, LxbCssFlexWrapType: Copy> Copy for LxbCssPropertyFlexFlow<LxbCssFlexDirectionType, LxbCssFlexWrapType> {}
impl<LxbCssFlexDirectionType: Copy, LxbCssFlexWrapType: Copy> Clone for LxbCssPropertyFlexFlow<LxbCssFlexDirectionType, LxbCssFlexWrapType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_flex_shrink_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFlexShrink<LxbCssValueType, LxbCssValueNumber> {
    pub type_0: LxbCssValueType,
    pub number: LxbCssValueNumber,
}
impl<LxbCssValueType: Copy, LxbCssValueNumber: Copy> Copy for LxbCssPropertyFlexShrink<LxbCssValueType, LxbCssValueNumber> {}
impl<LxbCssValueType: Copy, LxbCssValueNumber: Copy> Clone for LxbCssPropertyFlexShrink<LxbCssValueType, LxbCssValueNumber> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_flex_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFlex<LxbCssFlexType, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis> {
    pub type_0: LxbCssFlexType,
    pub grow: LxbCssPropertyFlexGrow,
    pub shrink: LxbCssPropertyFlexShrink,
    pub basis: LxbCssPropertyFlexBasis,
}
impl<LxbCssFlexType: Copy, LxbCssPropertyFlexGrow: Copy, LxbCssPropertyFlexShrink: Copy, LxbCssPropertyFlexBasis: Copy> Copy for LxbCssPropertyFlex<LxbCssFlexType, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis> {}
impl<LxbCssFlexType: Copy, LxbCssPropertyFlexGrow: Copy, LxbCssPropertyFlexShrink: Copy, LxbCssPropertyFlexBasis: Copy> Clone for LxbCssPropertyFlex<LxbCssFlexType, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_flex_wrap_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFlexWrap<LxbCssFlexWrapType> {
    pub type_0: LxbCssFlexWrapType,
}
impl<LxbCssFlexWrapType: Copy> Copy for LxbCssPropertyFlexWrap<LxbCssFlexWrapType> {}
impl<LxbCssFlexWrapType: Copy> Clone for LxbCssPropertyFlexWrap<LxbCssFlexWrapType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_float_reference_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFloatReference<LxbCssFloatReferenceType> {
    pub type_0: LxbCssFloatReferenceType,
}
impl<LxbCssFloatReferenceType: Copy> Copy for LxbCssPropertyFloatReference<LxbCssFloatReferenceType> {}
impl<LxbCssFloatReferenceType: Copy> Clone for LxbCssPropertyFloatReference<LxbCssFloatReferenceType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_float_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFloat<LxbCssFloatType, LxbCssValueLengthType> {
    pub type_0: LxbCssFloatType,
    pub length: LxbCssValueLengthType,
    pub snap_type: LxbCssFloatType,
}
impl<LxbCssFloatType: Copy, LxbCssValueLengthType: Copy> Copy for LxbCssPropertyFloat<LxbCssFloatType, LxbCssValueLengthType> {}
impl<LxbCssFloatType: Copy, LxbCssValueLengthType: Copy> Clone for LxbCssPropertyFloat<LxbCssFloatType, LxbCssValueLengthType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_font_family_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFontFamily<LxbCssPropertyFamilyName> {
    pub first: *mut LxbCssPropertyFamilyName,
    pub last: *mut LxbCssPropertyFamilyName,
    pub count: usize,
}
impl<LxbCssPropertyFamilyName> Copy for LxbCssPropertyFontFamily<LxbCssPropertyFamilyName> {}
impl<LxbCssPropertyFamilyName> Clone for LxbCssPropertyFontFamily<LxbCssPropertyFamilyName> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_font_size_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFontSize<LxbCssValueType, LxbCssValueLengthPercentage> {
    pub type_0: LxbCssValueType,
    pub length: LxbCssValueLengthPercentage,
}
impl<LxbCssValueType: Copy, LxbCssValueLengthPercentage: Copy> Copy for LxbCssPropertyFontSize<LxbCssValueType, LxbCssValueLengthPercentage> {}
impl<LxbCssValueType: Copy, LxbCssValueLengthPercentage: Copy> Clone for LxbCssPropertyFontSize<LxbCssValueType, LxbCssValueLengthPercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_font_style_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyFontStyle<LxbCssValueType, LxbCssValueAngle> {
    pub type_0: LxbCssValueType,
    pub angle: LxbCssValueAngle,
}
impl<LxbCssValueType: Copy, LxbCssValueAngle: Copy> Copy for LxbCssPropertyFontStyle<LxbCssValueType, LxbCssValueAngle> {}
impl<LxbCssValueType: Copy, LxbCssValueAngle: Copy> Clone for LxbCssPropertyFontStyle<LxbCssValueType, LxbCssValueAngle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_hanging_punctuation_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyHangingPunctuation<LxbCssHangingPunctuationType> {
    pub type_first: LxbCssHangingPunctuationType,
    pub force_allow: LxbCssHangingPunctuationType,
    pub last: LxbCssHangingPunctuationType,
}
impl<LxbCssHangingPunctuationType: Copy> Copy for LxbCssPropertyHangingPunctuation<LxbCssHangingPunctuationType> {}
impl<LxbCssHangingPunctuationType: Copy> Clone for LxbCssPropertyHangingPunctuation<LxbCssHangingPunctuationType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_hyphens_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyHyphens<LxbCssHyphensType> {
    pub type_0: LxbCssHyphensType,
}
impl<LxbCssHyphensType: Copy> Copy for LxbCssPropertyHyphens<LxbCssHyphensType> {}
impl<LxbCssHyphensType: Copy> Clone for LxbCssPropertyHyphens<LxbCssHyphensType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_justify_content_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyJustifyContent<LxbCssJustifyContentType> {
    pub type_0: LxbCssJustifyContentType,
}
impl<LxbCssJustifyContentType: Copy> Copy for LxbCssPropertyJustifyContent<LxbCssJustifyContentType> {}
impl<LxbCssJustifyContentType: Copy> Clone for LxbCssPropertyJustifyContent<LxbCssJustifyContentType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_line_break_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyLineBreak<LxbCssLineBreakType> {
    pub type_0: LxbCssLineBreakType,
}
impl<LxbCssLineBreakType: Copy> Copy for LxbCssPropertyLineBreak<LxbCssLineBreakType> {}
impl<LxbCssLineBreakType: Copy> Clone for LxbCssPropertyLineBreak<LxbCssLineBreakType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_line_height_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyLineHeight<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssPropertyLineHeight<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssPropertyLineHeight<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_margin_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyMargin<LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft> {
    pub top: LxbCssPropertyMarginTop,
    pub right: LxbCssPropertyMarginRight,
    pub bottom: LxbCssPropertyMarginBottom,
    pub left: LxbCssPropertyMarginLeft,
}
impl<LxbCssPropertyMarginTop: Copy, LxbCssPropertyMarginRight: Copy, LxbCssPropertyMarginBottom: Copy, LxbCssPropertyMarginLeft: Copy> Copy for LxbCssPropertyMargin<LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft> {}
impl<LxbCssPropertyMarginTop: Copy, LxbCssPropertyMarginRight: Copy, LxbCssPropertyMarginBottom: Copy, LxbCssPropertyMarginLeft: Copy> Clone for LxbCssPropertyMargin<LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_overflow_block_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyOverflowBlock<LxbCssOverflowBlockType> {
    pub type_0: LxbCssOverflowBlockType,
}
impl<LxbCssOverflowBlockType: Copy> Copy for LxbCssPropertyOverflowBlock<LxbCssOverflowBlockType> {}
impl<LxbCssOverflowBlockType: Copy> Clone for LxbCssPropertyOverflowBlock<LxbCssOverflowBlockType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_overflow_inline_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyOverflowInline<LxbCssOverflowInlineType> {
    pub type_0: LxbCssOverflowInlineType,
}
impl<LxbCssOverflowInlineType: Copy> Copy for LxbCssPropertyOverflowInline<LxbCssOverflowInlineType> {}
impl<LxbCssOverflowInlineType: Copy> Clone for LxbCssPropertyOverflowInline<LxbCssOverflowInlineType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_overflow_wrap_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyOverflowWrap<LxbCssOverflowWrapType> {
    pub type_0: LxbCssOverflowWrapType,
}
impl<LxbCssOverflowWrapType: Copy> Copy for LxbCssPropertyOverflowWrap<LxbCssOverflowWrapType> {}
impl<LxbCssOverflowWrapType: Copy> Clone for LxbCssPropertyOverflowWrap<LxbCssOverflowWrapType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_overflow_x_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyOverflowX<LxbCssOverflowXType> {
    pub type_0: LxbCssOverflowXType,
}
impl<LxbCssOverflowXType: Copy> Copy for LxbCssPropertyOverflowX<LxbCssOverflowXType> {}
impl<LxbCssOverflowXType: Copy> Clone for LxbCssPropertyOverflowX<LxbCssOverflowXType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_overflow_y_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyOverflowY<LxbCssOverflowYType> {
    pub type_0: LxbCssOverflowYType,
}
impl<LxbCssOverflowYType: Copy> Copy for LxbCssPropertyOverflowY<LxbCssOverflowYType> {}
impl<LxbCssOverflowYType: Copy> Clone for LxbCssPropertyOverflowY<LxbCssOverflowYType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_padding_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyPadding<LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft> {
    pub top: LxbCssPropertyPaddingTop,
    pub right: LxbCssPropertyPaddingRight,
    pub bottom: LxbCssPropertyPaddingBottom,
    pub left: LxbCssPropertyPaddingLeft,
}
impl<LxbCssPropertyPaddingTop: Copy, LxbCssPropertyPaddingRight: Copy, LxbCssPropertyPaddingBottom: Copy, LxbCssPropertyPaddingLeft: Copy> Copy for LxbCssPropertyPadding<LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft> {}
impl<LxbCssPropertyPaddingTop: Copy, LxbCssPropertyPaddingRight: Copy, LxbCssPropertyPaddingBottom: Copy, LxbCssPropertyPaddingLeft: Copy> Clone for LxbCssPropertyPadding<LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_position_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyPosition<LxbCssPositionType> {
    pub type_0: LxbCssPositionType,
}
impl<LxbCssPositionType: Copy> Copy for LxbCssPropertyPosition<LxbCssPositionType> {}
impl<LxbCssPositionType: Copy> Clone for LxbCssPropertyPosition<LxbCssPositionType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_tab_size_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTabSize<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssPropertyTabSize<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssPropertyTabSize<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_align_all_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextAlignAll<LxbCssTextAlignAllType> {
    pub type_0: LxbCssTextAlignAllType,
}
impl<LxbCssTextAlignAllType: Copy> Copy for LxbCssPropertyTextAlignAll<LxbCssTextAlignAllType> {}
impl<LxbCssTextAlignAllType: Copy> Clone for LxbCssPropertyTextAlignAll<LxbCssTextAlignAllType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_align_last_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextAlignLast<LxbCssTextAlignLastType> {
    pub type_0: LxbCssTextAlignLastType,
}
impl<LxbCssTextAlignLastType: Copy> Copy for LxbCssPropertyTextAlignLast<LxbCssTextAlignLastType> {}
impl<LxbCssTextAlignLastType: Copy> Clone for LxbCssPropertyTextAlignLast<LxbCssTextAlignLastType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_align_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextAlign<LxbCssTextAlignType> {
    pub type_0: LxbCssTextAlignType,
}
impl<LxbCssTextAlignType: Copy> Copy for LxbCssPropertyTextAlign<LxbCssTextAlignType> {}
impl<LxbCssTextAlignType: Copy> Clone for LxbCssPropertyTextAlign<LxbCssTextAlignType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_combine_upright_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextCombineUpright<LxbCssTextCombineUprightType, LxbCssValueInteger> {
    pub type_0: LxbCssTextCombineUprightType,
    pub digits: LxbCssValueInteger,
}
impl<LxbCssTextCombineUprightType: Copy, LxbCssValueInteger: Copy> Copy for LxbCssPropertyTextCombineUpright<LxbCssTextCombineUprightType, LxbCssValueInteger> {}
impl<LxbCssTextCombineUprightType: Copy, LxbCssValueInteger: Copy> Clone for LxbCssPropertyTextCombineUpright<LxbCssTextCombineUprightType, LxbCssValueInteger> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_decoration_color_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextDecorationColor<Un, LxbCssValueType> {
    pub type_0: LxbCssValueType,
    pub u: Un,
}
impl<Un: Copy, LxbCssValueType: Copy> Copy for LxbCssPropertyTextDecorationColor<Un, LxbCssValueType> {}
impl<Un: Copy, LxbCssValueType: Copy> Clone for LxbCssPropertyTextDecorationColor<Un, LxbCssValueType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_decoration_line_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextDecorationLine<LxbCssTextDecorationLineType> {
    pub type_0: LxbCssTextDecorationLineType,
    pub underline: LxbCssTextDecorationLineType,
    pub overline: LxbCssTextDecorationLineType,
    pub line_through: LxbCssTextDecorationLineType,
    pub blink: LxbCssTextDecorationLineType,
}
impl<LxbCssTextDecorationLineType: Copy> Copy for LxbCssPropertyTextDecorationLine<LxbCssTextDecorationLineType> {}
impl<LxbCssTextDecorationLineType: Copy> Clone for LxbCssPropertyTextDecorationLine<LxbCssTextDecorationLineType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_decoration_style_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextDecorationStyle<LxbCssTextDecorationStyleType> {
    pub type_0: LxbCssTextDecorationStyleType,
}
impl<LxbCssTextDecorationStyleType: Copy> Copy for LxbCssPropertyTextDecorationStyle<LxbCssTextDecorationStyleType> {}
impl<LxbCssTextDecorationStyleType: Copy> Clone for LxbCssPropertyTextDecorationStyle<LxbCssTextDecorationStyleType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_decoration_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextDecoration<LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor> {
    pub line: LxbCssPropertyTextDecorationLine,
    pub style: LxbCssPropertyTextDecorationStyle,
    pub color: LxbCssPropertyTextDecorationColor,
}
impl<LxbCssPropertyTextDecorationLine: Copy, LxbCssPropertyTextDecorationStyle: Copy, LxbCssPropertyTextDecorationColor: Copy> Copy for LxbCssPropertyTextDecoration<LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor> {}
impl<LxbCssPropertyTextDecorationLine: Copy, LxbCssPropertyTextDecorationStyle: Copy, LxbCssPropertyTextDecorationColor: Copy> Clone for LxbCssPropertyTextDecoration<LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_indent_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextIndent<LxbCssValueLengthPercentage, LxbCssTextIndentType> {
    pub length: LxbCssValueLengthPercentage,
    pub type_0: LxbCssTextIndentType,
    pub hanging: LxbCssTextIndentType,
    pub each_line: LxbCssTextIndentType,
}
impl<LxbCssValueLengthPercentage: Copy, LxbCssTextIndentType: Copy> Copy for LxbCssPropertyTextIndent<LxbCssValueLengthPercentage, LxbCssTextIndentType> {}
impl<LxbCssValueLengthPercentage: Copy, LxbCssTextIndentType: Copy> Clone for LxbCssPropertyTextIndent<LxbCssValueLengthPercentage, LxbCssTextIndentType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_justify_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextJustify<LxbCssTextJustifyType> {
    pub type_0: LxbCssTextJustifyType,
}
impl<LxbCssTextJustifyType: Copy> Copy for LxbCssPropertyTextJustify<LxbCssTextJustifyType> {}
impl<LxbCssTextJustifyType: Copy> Clone for LxbCssPropertyTextJustify<LxbCssTextJustifyType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_orientation_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextOrientation<LxbCssTextOrientationType> {
    pub type_0: LxbCssTextOrientationType,
}
impl<LxbCssTextOrientationType: Copy> Copy for LxbCssPropertyTextOrientation<LxbCssTextOrientationType> {}
impl<LxbCssTextOrientationType: Copy> Clone for LxbCssPropertyTextOrientation<LxbCssTextOrientationType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_overflow_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextOverflow<LxbCssTextOverflowType> {
    pub type_0: LxbCssTextOverflowType,
}
impl<LxbCssTextOverflowType: Copy> Copy for LxbCssPropertyTextOverflow<LxbCssTextOverflowType> {}
impl<LxbCssTextOverflowType: Copy> Clone for LxbCssPropertyTextOverflow<LxbCssTextOverflowType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_text_transform_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyTextTransform<LxbCssTextTransformType> {
    pub type_case: LxbCssTextTransformType,
    pub full_width: LxbCssTextTransformType,
    pub full_size_kana: LxbCssTextTransformType,
}
impl<LxbCssTextTransformType: Copy> Copy for LxbCssPropertyTextTransform<LxbCssTextTransformType> {}
impl<LxbCssTextTransformType: Copy> Clone for LxbCssPropertyTextTransform<LxbCssTextTransformType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_unicode_bidi_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyUnicodeBidi<LxbCssUnicodeBidiType> {
    pub type_0: LxbCssUnicodeBidiType,
}
impl<LxbCssUnicodeBidiType: Copy> Copy for LxbCssPropertyUnicodeBidi<LxbCssUnicodeBidiType> {}
impl<LxbCssUnicodeBidiType: Copy> Clone for LxbCssPropertyUnicodeBidi<LxbCssUnicodeBidiType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_vertical_align_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyVerticalAlign<LxbCssVerticalAlignType, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift> {
    pub type_0: LxbCssVerticalAlignType,
    pub alignment: LxbCssPropertyAlignmentBaseline,
    pub shift: LxbCssPropertyBaselineShift,
}
impl<LxbCssVerticalAlignType: Copy, LxbCssPropertyAlignmentBaseline: Copy, LxbCssPropertyBaselineShift: Copy> Copy for LxbCssPropertyVerticalAlign<LxbCssVerticalAlignType, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift> {}
impl<LxbCssVerticalAlignType: Copy, LxbCssPropertyAlignmentBaseline: Copy, LxbCssPropertyBaselineShift: Copy> Clone for LxbCssPropertyVerticalAlign<LxbCssVerticalAlignType, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_visibility_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyVisibility<LxbCssVisibilityType> {
    pub type_0: LxbCssVisibilityType,
}
impl<LxbCssVisibilityType: Copy> Copy for LxbCssPropertyVisibility<LxbCssVisibilityType> {}
impl<LxbCssVisibilityType: Copy> Clone for LxbCssPropertyVisibility<LxbCssVisibilityType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_white_space_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWhiteSpace<LxbCssWhiteSpaceType> {
    pub type_0: LxbCssWhiteSpaceType,
}
impl<LxbCssWhiteSpaceType: Copy> Copy for LxbCssPropertyWhiteSpace<LxbCssWhiteSpaceType> {}
impl<LxbCssWhiteSpaceType: Copy> Clone for LxbCssPropertyWhiteSpace<LxbCssWhiteSpaceType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_word_break_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWordBreak<LxbCssWordBreakType> {
    pub type_0: LxbCssWordBreakType,
}
impl<LxbCssWordBreakType: Copy> Copy for LxbCssPropertyWordBreak<LxbCssWordBreakType> {}
impl<LxbCssWordBreakType: Copy> Clone for LxbCssPropertyWordBreak<LxbCssWordBreakType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_word_wrap_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWordWrap<LxbCssWordWrapType> {
    pub type_0: LxbCssWordWrapType,
}
impl<LxbCssWordWrapType: Copy> Copy for LxbCssPropertyWordWrap<LxbCssWordWrapType> {}
impl<LxbCssWordWrapType: Copy> Clone for LxbCssPropertyWordWrap<LxbCssWordWrapType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_wrap_flow_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWrapFlow<LxbCssWrapFlowType> {
    pub type_0: LxbCssWrapFlowType,
}
impl<LxbCssWrapFlowType: Copy> Copy for LxbCssPropertyWrapFlow<LxbCssWrapFlowType> {}
impl<LxbCssWrapFlowType: Copy> Clone for LxbCssPropertyWrapFlow<LxbCssWrapFlowType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_wrap_through_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWrapThrough<LxbCssWrapThroughType> {
    pub type_0: LxbCssWrapThroughType,
}
impl<LxbCssWrapThroughType: Copy> Copy for LxbCssPropertyWrapThrough<LxbCssWrapThroughType> {}
impl<LxbCssWrapThroughType: Copy> Clone for LxbCssPropertyWrapThrough<LxbCssWrapThroughType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_writing_mode_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyWritingMode<LxbCssWritingModeType> {
    pub type_0: LxbCssWritingModeType,
}
impl<LxbCssWritingModeType: Copy> Copy for LxbCssPropertyWritingMode<LxbCssWritingModeType> {}
impl<LxbCssWritingModeType: Copy> Clone for LxbCssPropertyWritingMode<LxbCssWritingModeType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_property_z_index_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssPropertyZIndex<LxbCssValueType, LxbCssValueInteger> {
    pub type_0: LxbCssValueType,
    pub integer: LxbCssValueInteger,
}
impl<LxbCssValueType: Copy, LxbCssValueInteger: Copy> Copy for LxbCssPropertyZIndex<LxbCssValueType, LxbCssValueInteger> {}
impl<LxbCssValueType: Copy, LxbCssValueInteger: Copy> Clone for LxbCssPropertyZIndex<LxbCssValueType, LxbCssValueInteger> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_ns_prefix_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbNsPrefixData<LexborHashEntry, LxbNsPrefixId> {
    pub entry: LexborHashEntry,
    pub prefix_id: LxbNsPrefixId,
    pub ref_count: usize,
    pub read_only: bool,
}
impl<LexborHashEntry: Copy, LxbNsPrefixId: Copy> Copy for LxbNsPrefixData<LexborHashEntry, LxbNsPrefixId> {}
impl<LexborHashEntry: Copy, LxbNsPrefixId: Copy> Clone for LxbNsPrefixData<LexborHashEntry, LxbNsPrefixId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_element (shared layout, round 83).
#[repr(C)]
pub struct LxbDomElementV2 {
    pub _unused: [u8; 0],
}
impl Copy for LxbDomElementV2 {}
impl Clone for LxbDomElementV2 {
    fn clone(&self) -> Self {
        *self
    }
}






/// lxb_dom_character_data (shared layout, round 83).
#[repr(C)]
pub struct LxbDomCharacterDataV2<LxbDomNode, LexborStr> {
    pub node: LxbDomNode,
    pub data: LexborStr,
}
impl<LxbDomNode: Copy, LexborStr: Copy> Copy for LxbDomCharacterDataV2<LxbDomNode, LexborStr> {}
impl<LxbDomNode: Copy, LexborStr: Copy> Clone for LxbDomCharacterDataV2<LxbDomNode, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_document_fragment (shared layout, round 83).
#[repr(C)]
pub struct LxbDomDocumentFragmentV2<LxbDomNode, LxbDomElement> {
    pub node: LxbDomNode,
    pub host: *mut LxbDomElement,
}
impl<LxbDomNode: Copy, LxbDomElement> Copy for LxbDomDocumentFragmentV2<LxbDomNode, LxbDomElement> {}
impl<LxbDomNode: Copy, LxbDomElement> Clone for LxbDomDocumentFragmentV2<LxbDomNode, LxbDomElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_comment (shared layout, round 83).
#[repr(C)]
pub struct LxbDomCommentV2 {
    pub _unused: [u8; 0],
}
impl Copy for LxbDomCommentV2 {}
impl Clone for LxbDomCommentV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_media_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlMediaElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlMediaElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlMediaElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_parser_t (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlParser<LxbHtmlTokenizer, LxbHtmlTree, LxbDomNode, LxbHtmlParserState, LxbStatus> {
    pub tkz: *mut LxbHtmlTokenizer,
    pub tree: *mut LxbHtmlTree,
    pub original_tree: *mut LxbHtmlTree,
    pub root: *mut LxbDomNode,
    pub form: *mut LxbDomNode,
    pub state: LxbHtmlParserState,
    pub status: LxbStatus,
    pub ref_count: usize,
}
impl<LxbHtmlTokenizer, LxbHtmlTree, LxbDomNode, LxbHtmlParserState: Copy, LxbStatus: Copy> Copy for LxbHtmlParser<LxbHtmlTokenizer, LxbHtmlTree, LxbDomNode, LxbHtmlParserState, LxbStatus> {}
impl<LxbHtmlTokenizer, LxbHtmlTree, LxbDomNode, LxbHtmlParserState: Copy, LxbStatus: Copy> Clone for LxbHtmlParser<LxbHtmlTokenizer, LxbHtmlTree, LxbDomNode, LxbHtmlParserState, LxbStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_tree_template_insertion_t (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlTreeTemplateInsertion<LxbHtmlTreeInsertionModeF> {
    pub mode: LxbHtmlTreeInsertionModeF,
}
impl<LxbHtmlTreeInsertionModeF: Copy> Copy for LxbHtmlTreeTemplateInsertion<LxbHtmlTreeInsertionModeF> {}
impl<LxbHtmlTreeInsertionModeF: Copy> Clone for LxbHtmlTreeTemplateInsertion<LxbHtmlTreeInsertionModeF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_tree_error_t (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlTreeError<LxbHtmlTreeErrorId> {
    pub id: LxbHtmlTreeErrorId,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}
impl<LxbHtmlTreeErrorId: Copy> Copy for LxbHtmlTreeError<LxbHtmlTreeErrorId> {}
impl<LxbHtmlTreeErrorId: Copy> Clone for LxbHtmlTreeError<LxbHtmlTreeErrorId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_cdata_section (shared layout, round 83).
#[repr(C)]
pub struct LxbDomCdataSection<LxbDomText> {
    pub text: LxbDomText,
}
impl<LxbDomText: Copy> Copy for LxbDomCdataSection<LxbDomText> {}
impl<LxbDomText: Copy> Clone for LxbDomCdataSection<LxbDomText> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_unicode_normalizer (shared layout, round 83).
#[repr(C)]
pub struct LxbUnicodeNormalizer<LxbUnicodeDeHandlerF, LxbUnicodeCoHandlerF, LxbUnicodeBuffer, LxbChar, LxbUnicodeQuickType> {
    pub decomposition: LxbUnicodeDeHandlerF,
    pub composition: LxbUnicodeCoHandlerF,
    pub starter: *mut LxbUnicodeBuffer,
    pub buf: *mut LxbUnicodeBuffer,
    pub end: *const LxbUnicodeBuffer,
    pub p: *mut LxbUnicodeBuffer,
    pub ican: *mut LxbUnicodeBuffer,
    pub tmp: [LxbChar; 4],
    pub tmp_lenght: u8,
    pub quick_ccc: u8,
    pub quick_type: LxbUnicodeQuickType,
    pub flush_cp: usize,
}
impl<LxbUnicodeDeHandlerF: Copy, LxbUnicodeCoHandlerF: Copy, LxbUnicodeBuffer, LxbChar: Copy, LxbUnicodeQuickType: Copy> Copy for LxbUnicodeNormalizer<LxbUnicodeDeHandlerF, LxbUnicodeCoHandlerF, LxbUnicodeBuffer, LxbChar, LxbUnicodeQuickType> {}
impl<LxbUnicodeDeHandlerF: Copy, LxbUnicodeCoHandlerF: Copy, LxbUnicodeBuffer, LxbChar: Copy, LxbUnicodeQuickType: Copy> Clone for LxbUnicodeNormalizer<LxbUnicodeDeHandlerF, LxbUnicodeCoHandlerF, LxbUnicodeBuffer, LxbChar, LxbUnicodeQuickType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_unicode_buffer_t (shared layout, round 83).
#[repr(C)]
pub struct LxbUnicodeBuffer<LxbCodepoint> {
    pub cp: LxbCodepoint,
    pub ccc: u8,
}
impl<LxbCodepoint: Copy> Copy for LxbUnicodeBuffer<LxbCodepoint> {}
impl<LxbCodepoint: Copy> Clone for LxbUnicodeBuffer<LxbCodepoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssData<LxbChar, Uintptr> {
    pub name: *mut LxbChar,
    pub length: usize,
    pub unique: Uintptr,
}
impl<LxbChar, Uintptr: Copy> Copy for LxbCssData<LxbChar, Uintptr> {}
impl<LxbChar, Uintptr: Copy> Clone for LxbCssData<LxbChar, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_hash_search (shared layout, round 83).
#[repr(C)]
pub struct LexborHashSearch<LexborHashIdF, LexborHashCmpF> {
    pub hash: LexborHashIdF,
    pub cmp: LexborHashCmpF,
}
impl<LexborHashIdF: Copy, LexborHashCmpF: Copy> Copy for LexborHashSearch<LexborHashIdF, LexborHashCmpF> {}
impl<LexborHashIdF: Copy, LexborHashCmpF: Copy> Clone for LexborHashSearch<LexborHashIdF, LexborHashCmpF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_anb_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssSyntaxAnb {
    pub a: core::ffi::c_long,
    pub b: core::ffi::c_long,
}
impl Copy for LxbCssSyntaxAnb {}
impl Clone for LxbCssSyntaxAnb {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule_declaration_list (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleDeclarationList<LxbCssRule> {
    pub rule: LxbCssRule,
    pub first: *mut LxbCssRule,
    pub last: *mut LxbCssRule,
    pub count: usize,
}
impl<LxbCssRule: Copy> Copy for LxbCssRuleDeclarationList<LxbCssRule> {}
impl<LxbCssRule: Copy> Clone for LxbCssRuleDeclarationList<LxbCssRule> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_entry_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssEntryData<LxbChar, Uintptr, LxbCssParserStateF, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {
    pub name: *mut LxbChar,
    pub length: usize,
    pub unique: Uintptr,
    pub state: LxbCssParserStateF,
    pub create: LxbCssStyleCreateF,
    pub destroy: LxbCssStyleDestroyF,
    pub serialize: LxbCssStyleSerializeF,
    pub initial: *mut core::ffi::c_void,
}
impl<LxbChar, Uintptr: Copy, LxbCssParserStateF: Copy, LxbCssStyleCreateF: Copy, LxbCssStyleDestroyF: Copy, LxbCssStyleSerializeF: Copy> Copy for LxbCssEntryData<LxbChar, Uintptr, LxbCssParserStateF, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {}
impl<LxbChar, Uintptr: Copy, LxbCssParserStateF: Copy, LxbCssStyleCreateF: Copy, LxbCssStyleDestroyF: Copy, LxbCssStyleSerializeF: Copy> Clone for LxbCssEntryData<LxbChar, Uintptr, LxbCssParserStateF, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule_declaration (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleDeclaration<Un, LxbCssRule, Uintptr, LxbCssRuleDeclarationOffset> {
    pub rule: LxbCssRule,
    pub type_0: Uintptr,
    pub u: Un,
    pub offset: LxbCssRuleDeclarationOffset,
    pub important: bool,
}
impl<Un: Copy, LxbCssRule: Copy, Uintptr: Copy, LxbCssRuleDeclarationOffset: Copy> Copy for LxbCssRuleDeclaration<Un, LxbCssRule, Uintptr, LxbCssRuleDeclarationOffset> {}
impl<Un: Copy, LxbCssRule: Copy, Uintptr: Copy, LxbCssRuleDeclarationOffset: Copy> Clone for LxbCssRuleDeclaration<Un, LxbCssRule, Uintptr, LxbCssRuleDeclarationOffset> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule_declaration_offset_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleDeclarationOffset {
    pub name_begin: usize,
    pub name_end: usize,
    pub value_begin: usize,
    pub value_end: usize,
    pub important_begin: usize,
    pub important_end: usize,
}
impl Copy for LxbCssRuleDeclarationOffset {}
impl Clone for LxbCssRuleDeclarationOffset {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule_at (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleAt<Un, LxbCssRule, Uintptr> {
    pub rule: LxbCssRule,
    pub type_0: Uintptr,
    pub u: Un,
    pub name_begin: usize,
    pub prelude_begin: usize,
    pub prelude_end: usize,
}
impl<Un: Copy, LxbCssRule: Copy, Uintptr: Copy> Copy for LxbCssRuleAt<Un, LxbCssRule, Uintptr> {}
impl<Un: Copy, LxbCssRule: Copy, Uintptr: Copy> Clone for LxbCssRuleAt<Un, LxbCssRule, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_at_rule_namespace_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssAtRuleNamespace<Uintptr> {
    pub reserved: Uintptr,
}
impl<Uintptr: Copy> Copy for LxbCssAtRuleNamespace<Uintptr> {}
impl<Uintptr: Copy> Clone for LxbCssAtRuleNamespace<Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_at_rule_media_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssAtRuleMedia<LxbCssRuleList> {
    pub block: *mut LxbCssRuleList,
}
impl<LxbCssRuleList> Copy for LxbCssAtRuleMedia<LxbCssRuleList> {}
impl<LxbCssRuleList> Clone for LxbCssAtRuleMedia<LxbCssRuleList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_at_rule_font_face_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssAtRuleFontFace<LxbCssRuleList> {
    pub block: *mut LxbCssRuleList,
}
impl<LxbCssRuleList> Copy for LxbCssAtRuleFontFace<LxbCssRuleList> {}
impl<LxbCssRuleList> Clone for LxbCssAtRuleFontFace<LxbCssRuleList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_at_rule__custom_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssAtRuleCustom<LexborStr, LxbCssRuleList> {
    pub name: LexborStr,
    pub prelude: LexborStr,
    pub block: *mut LxbCssRuleList,
}
impl<LexborStr: Copy, LxbCssRuleList> Copy for LxbCssAtRuleCustom<LexborStr, LxbCssRuleList> {}
impl<LexborStr: Copy, LxbCssRuleList> Clone for LxbCssAtRuleCustom<LexborStr, LxbCssRuleList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_at_rule__undef_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssAtRuleUndef<LxbCssAtRuleType, LexborStr, LxbCssRuleList> {
    pub type_0: LxbCssAtRuleType,
    pub prelude: LexborStr,
    pub block: *mut LxbCssRuleList,
}
impl<LxbCssAtRuleType: Copy, LexborStr: Copy, LxbCssRuleList> Copy for LxbCssAtRuleUndef<LxbCssAtRuleType, LexborStr, LxbCssRuleList> {}
impl<LxbCssAtRuleType: Copy, LexborStr: Copy, LxbCssRuleList> Clone for LxbCssAtRuleUndef<LxbCssAtRuleType, LexborStr, LxbCssRuleList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_form_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlFormElementV2<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlFormElementV2<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlFormElementV2<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_head_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlHeadElementV2<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlHeadElementV2<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlHeadElementV2<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_html_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlHtmlElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlHtmlElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlHtmlElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_script_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlScriptElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlScriptElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlScriptElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_title_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlTitleElement<LxbHtmlElement, LexborStr> {
    pub element: LxbHtmlElement,
    pub strict_text: *mut LexborStr,
}
impl<LxbHtmlElement: Copy, LexborStr> Copy for LxbHtmlTitleElement<LxbHtmlElement, LexborStr> {}
impl<LxbHtmlElement: Copy, LexborStr> Clone for LxbHtmlTitleElement<LxbHtmlElement, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_select_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlSelectElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlSelectElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlSelectElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_syntax_tokenizer_error_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssSyntaxTokenizerError<LxbChar, LxbCssSyntaxTokenizerErrorId> {
    pub pos: *const LxbChar,
    pub id: LxbCssSyntaxTokenizerErrorId,
}
impl<LxbChar, LxbCssSyntaxTokenizerErrorId: Copy> Copy for LxbCssSyntaxTokenizerError<LxbChar, LxbCssSyntaxTokenizerErrorId> {}
impl<LxbChar, LxbCssSyntaxTokenizerErrorId: Copy> Clone for LxbCssSyntaxTokenizerError<LxbChar, LxbCssSyntaxTokenizerErrorId> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_range_index_t (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingRangeIndex<LxbCodepoint> {
    pub index: core::ffi::c_uint,
    pub codepoint: LxbCodepoint,
}
impl<LxbCodepoint: Copy> Copy for LxbEncodingRangeIndex<LxbCodepoint> {}
impl<LxbCodepoint: Copy> Clone for LxbEncodingRangeIndex<LxbCodepoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selectors_pseudo_data_func_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssSelectorsPseudoDataFunc<LxbChar, LxbCssSelectorCombinator, LxbCssSyntaxCbFunction> {
    pub name: *mut LxbChar,
    pub length: usize,
    pub id: core::ffi::c_uint,
    pub empty: bool,
    pub combinator: LxbCssSelectorCombinator,
    pub cb: LxbCssSyntaxCbFunction,
    pub forgiving: bool,
    pub comma: bool,
}
impl<LxbChar, LxbCssSelectorCombinator: Copy, LxbCssSyntaxCbFunction: Copy> Copy for LxbCssSelectorsPseudoDataFunc<LxbChar, LxbCssSelectorCombinator, LxbCssSyntaxCbFunction> {}
impl<LxbChar, LxbCssSelectorCombinator: Copy, LxbCssSyntaxCbFunction: Copy> Clone for LxbCssSelectorsPseudoDataFunc<LxbChar, LxbCssSelectorCombinator, LxbCssSyntaxCbFunction> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selectors_pseudo_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssSelectorsPseudoData<LxbChar> {
    pub name: *mut LxbChar,
    pub length: usize,
    pub id: core::ffi::c_uint,
}
impl<LxbChar> Copy for LxbCssSelectorsPseudoData<LxbChar> {}
impl<LxbChar> Clone for LxbCssSelectorsPseudoData<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_entry_at_rule_data_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssEntryAtRuleData<LxbChar, Uintptr, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {
    pub name: *mut LxbChar,
    pub length: usize,
    pub unique: Uintptr,
    pub cbs: *const core::ffi::c_void,
    pub create: LxbCssStyleCreateF,
    pub destroy: LxbCssStyleDestroyF,
    pub serialize: LxbCssStyleSerializeF,
    pub initial: *mut core::ffi::c_void,
}
impl<LxbChar, Uintptr: Copy, LxbCssStyleCreateF: Copy, LxbCssStyleDestroyF: Copy, LxbCssStyleSerializeF: Copy> Copy for LxbCssEntryAtRuleData<LxbChar, Uintptr, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {}
impl<LxbChar, Uintptr: Copy, LxbCssStyleCreateF: Copy, LxbCssStyleDestroyF: Copy, LxbCssStyleSerializeF: Copy> Clone for LxbCssEntryAtRuleData<LxbChar, Uintptr, LxbCssStyleCreateF, LxbCssStyleDestroyF, LxbCssStyleSerializeF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_selector_anb_of_t (shared layout, round 83).
#[repr(C)]
pub struct LxbCssSelectorAnbOf<LxbCssSyntaxAnb, LxbCssSelectorList> {
    pub anb: LxbCssSyntaxAnb,
    pub of: *mut LxbCssSelectorList,
}
impl<LxbCssSyntaxAnb: Copy, LxbCssSelectorList> Copy for LxbCssSelectorAnbOf<LxbCssSyntaxAnb, LxbCssSelectorList> {}
impl<LxbCssSyntaxAnb: Copy, LxbCssSelectorList> Clone for LxbCssSelectorAnbOf<LxbCssSyntaxAnb, LxbCssSelectorList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_unicode_idna_t (shared layout, round 83).
#[repr(C)]
pub struct LxbUnicodeIdna<LxbUnicodeNormalizer> {
    pub normalizer: LxbUnicodeNormalizer,
}
impl<LxbUnicodeNormalizer: Copy> Copy for LxbUnicodeIdna<LxbUnicodeNormalizer> {}
impl<LxbUnicodeNormalizer: Copy> Clone for LxbUnicodeIdna<LxbUnicodeNormalizer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_plog_entry_t (shared layout, round 83).
#[repr(C)]
pub struct LexborPlogEntry<LxbChar> {
    pub data: *const LxbChar,
    pub context: *mut core::ffi::c_void,
    pub id: core::ffi::c_uint,
}
impl<LxbChar> Copy for LexborPlogEntry<LxbChar> {}
impl<LxbChar> Clone for LexborPlogEntry<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_plog_t (shared layout, round 83).
#[repr(C)]
pub struct LexborPlog<LexborArrayObj> {
    pub list: LexborArrayObj,
}
impl<LexborArrayObj: Copy> Copy for LexborPlog<LexborArrayObj> {}
impl<LexborArrayObj: Copy> Clone for LexborPlog<LexborArrayObj> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_option_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlOptionElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlOptionElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlOptionElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_selectedcontent_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlSelectedcontentElement<LxbHtmlElement> {
    pub element: LxbHtmlElement,
}
impl<LxbHtmlElement: Copy> Copy for LxbHtmlSelectedcontentElement<LxbHtmlElement> {}
impl<LxbHtmlElement: Copy> Clone for LxbHtmlSelectedcontentElement<LxbHtmlElement> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_comment (shared layout, round 83).
#[repr(C)]
pub struct LxbDomCommentV3<LxbDomCharacterData> {
    pub char_data: LxbDomCharacterData,
}
impl<LxbDomCharacterData: Copy> Copy for LxbDomCommentV3<LxbDomCharacterData> {}
impl<LxbDomCharacterData: Copy> Clone for LxbDomCommentV3<LxbDomCharacterData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_html_element (shared layout, round 83).
#[repr(C)]
pub struct LxbHtmlElementV2 {
    pub _unused: [u8; 0],
}
impl Copy for LxbHtmlElementV2 {}
impl Clone for LxbHtmlElementV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// lexbor_diyfp_t (shared layout, round 83).
#[repr(C)]
pub struct LexborDiyfp {
    pub significand: u64,
    pub exp: core::ffi::c_int,
}
impl Copy for LexborDiyfp {}
impl Clone for LexborDiyfp {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_document_css (shared layout, round 83).
#[repr(C)]
pub struct LxbDomDocumentCss {
    _private: [u8; 0],
}
impl Copy for LxbDomDocumentCss {}
impl Clone for LxbDomDocumentCss {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_dom_document_type (shared layout, round 83).
#[repr(C)]
pub struct LxbDomDocumentTypeV2<LxbDomNode, LxbDomAttrId, LexborStr> {
    pub node: LxbDomNode,
    pub name: LxbDomAttrId,
    pub public_id: LexborStr,
    pub system_id: LexborStr,
}
impl<LxbDomNode: Copy, LxbDomAttrId: Copy, LexborStr: Copy> Copy for LxbDomDocumentTypeV2<LxbDomNode, LxbDomAttrId, LexborStr> {}
impl<LxbDomNode: Copy, LxbDomAttrId: Copy, LexborStr: Copy> Clone for LxbDomDocumentTypeV2<LxbDomNode, LxbDomAttrId, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_encoding_data (shared layout, round 83).
#[repr(C)]
pub struct LxbEncodingDataV2<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {
    pub encoding: LxbEncoding,
    pub encode: LxbEncodingEncodeF,
    pub decode: LxbEncodingDecodeF,
    pub encode_single: LxbEncodingEncodeSingleF,
    pub decode_single: LxbEncodingDecodeSingleF,
    pub name: *mut LxbChar,
}
impl<LxbEncoding: Copy, LxbEncodingEncodeF: Copy, LxbEncodingDecodeF: Copy, LxbEncodingEncodeSingleF: Copy, LxbEncodingDecodeSingleF: Copy, LxbChar> Copy for LxbEncodingDataV2<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {}
impl<LxbEncoding: Copy, LxbEncodingEncodeF: Copy, LxbEncodingDecodeF: Copy, LxbEncodingEncodeSingleF: Copy, LxbEncodingDecodeSingleF: Copy, LxbChar> Clone for LxbEncodingDataV2<LxbEncoding, LxbEncodingEncodeF, LxbEncodingDecodeF, LxbEncodingEncodeSingleF, LxbEncodingDecodeSingleF, LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lxb_css_rule (shared layout, round 83).
#[repr(C)]
pub struct LxbCssRuleV2<LxbCssRuleType, LxbCssRule, LxbCssMemory> {
    pub type_0: LxbCssRuleType,
    pub next: *mut LxbCssRule,
    pub prev: *mut LxbCssRule,
    pub parent: *mut LxbCssRule,
    pub memory: *mut LxbCssMemory,
    pub ref_count: usize,
}
impl<LxbCssRuleType: Copy, LxbCssRule, LxbCssMemory> Copy for LxbCssRuleV2<LxbCssRuleType, LxbCssRule, LxbCssMemory> {}
impl<LxbCssRuleType: Copy, LxbCssRule, LxbCssMemory> Clone for LxbCssRuleV2<LxbCssRuleType, LxbCssRule, LxbCssMemory> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Nominal lxb_css_selector_list (round 162).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssSelectorList<Selector, Memory> {
    pub first: *mut Selector,
    pub last: *mut Selector,
    pub parent: *mut Selector,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub memory: *mut Memory,
    pub specificity: u32,
}
/// Nominal lxb_css_selector (round 162): list points back via Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssSelector<Str, U, Memory> {
    pub type_0: core::ffi::c_uint,
    pub combinator: core::ffi::c_uint,
    pub name: Str,
    pub ns: Str,
    pub u: U,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub list: *mut NominalLxbCssSelectorList<Self, Memory>,
}

/// Nominal css syntax rule (round 185).
#[repr(C)]
pub struct NominalLxbCssSyntaxRule2<Parser, Token, Cbx, BlockEnd> {
    pub phase: Option<unsafe fn(*mut Parser, *const Token, *mut Self) -> *const Token>,
    pub state: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void) -> bool>,
    pub back: Option<unsafe fn(*mut Parser, *const Token, *mut Self) -> *const Token>,
    pub back_state: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void) -> bool>,
    pub context: *mut core::ffi::c_void,
    pub context_old: *mut core::ffi::c_void,
    pub returned: *mut core::ffi::c_void,
    pub cbx: Cbx,
    pub offset: usize,
    pub deep: usize,
    pub begin: usize,
    pub block_end: BlockEnd,
    pub nested: bool,
    pub skip_consume: bool,
    pub important: bool,
    pub failed: bool,
}
impl<Parser, Token, Cbx: Copy, BlockEnd: Copy> Copy for NominalLxbCssSyntaxRule2<Parser, Token, Cbx, BlockEnd> {}
impl<Parser, Token, Cbx: Copy, BlockEnd: Copy> Clone for NominalLxbCssSyntaxRule2<Parser, Token, Cbx, BlockEnd> {
    fn clone(&self) -> Self { *self }
}
/// Nominal lxb_css_parser concrete cluster (round 185): rule/state
/// Self-constructed breaking parser<->rule/state alias cycles.
#[repr(C)]
pub struct NominalLxbCssParser2<Tkz, Selectors, Memory, Token, Str, Log, Stage, Offset, Status, Types> {
    pub tkz: *mut Tkz,
    pub selectors: *mut Selectors,
    pub memory: *mut Memory,
    pub rules_begin: *mut NominalLxbCssSyntaxRule2<Self, Token, NominalLxbCssCbx<Self, Token, Status, Offset>, Types>,
    pub rules_end: *mut NominalLxbCssSyntaxRule2<Self, Token, NominalLxbCssCbx<Self, Token, Status, Offset>, Types>,
    pub rules: *mut NominalLxbCssSyntaxRule2<Self, Token, NominalLxbCssCbx<Self, Token, Status, Offset>, Types>,
    pub states_begin: *mut LxbCssParserState<Option<unsafe fn(*mut Self, *const Token, *mut core::ffi::c_void) -> bool>>,
    pub states_end: *mut LxbCssParserState<Option<unsafe fn(*mut Self, *const Token, *mut core::ffi::c_void) -> bool>>,
    pub states: *mut LxbCssParserState<Option<unsafe fn(*mut Self, *const Token, *mut core::ffi::c_void) -> bool>>,
    pub types_begin: *mut Types,
    pub types_end: *mut Types,
    pub types_pos: *mut Types,
    pub token_end: Token,
    pub str_0: Str,
    pub str_size: usize,
    pub log: *mut Log,
    pub stage: Stage,
    pub offset: Offset,
    pub loop_0: bool,
    pub fake_null: bool,
    pub my_tkz: bool,
    pub status: Status,
}
impl<Tkz, Selectors, Memory, Token: Copy, Str: Copy, Log, Stage: Copy, Offset: Copy, Status: Copy, Types> Copy for NominalLxbCssParser2<Tkz, Selectors, Memory, Token, Str, Log, Stage, Offset, Status, Types> {}
impl<Tkz, Selectors, Memory, Token: Copy, Str: Copy, Log, Stage: Copy, Offset: Copy, Status: Copy, Types> Clone for NominalLxbCssParser2<Tkz, Selectors, Memory, Token, Str, Log, Stage, Offset, Status, Types> {
    fn clone(&self) -> Self { *self }
}
/// Nominal lxb_css_syntax_cb_block (round 185).
#[repr(C)]
pub struct NominalLxbCssSyntaxCbBlock2<Parser, Token, AtRule, Decl, Qual, Status> {
    pub cb: LxbCssSyntaxCbBase<Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void) -> bool>, Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void, bool) -> Status>>,
    pub next: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void) -> bool>,
    pub at_rule: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const AtRule>,
    pub declarations: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const Decl>,
    pub qualified_rule: Option<unsafe fn(*mut Parser, *const Token, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const Qual>,
}
impl<Parser, Token, AtRule, Decl, Qual, Status> Copy for NominalLxbCssSyntaxCbBlock2<Parser, Token, AtRule, Decl, Qual, Status> {}
impl<Parser, Token, AtRule, Decl, Qual, Status> Clone for NominalLxbCssSyntaxCbBlock2<Parser, Token, AtRule, Decl, Qual, Status> {
    fn clone(&self) -> Self { *self }
}

/// Nominal css cb cluster (round 185).
pub type NominalLxbCssStateF<P, T> = Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void) -> bool>;
pub type NominalLxbCssDoneF<P, T, S> = Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, bool) -> S>;
pub type NominalLxbCssCbBase<P, T, S> = LxbCssSyntaxCbBase<NominalLxbCssStateF<P, T>, NominalLxbCssDoneF<P, T, S>>;
#[repr(C)]
pub struct NominalLxbCssCbAtRule<P, T, S, Offset> {
    pub cb: NominalLxbCssCbBase<P, T, S>,
    pub prelude: NominalLxbCssStateF<P, T>,
    pub prelude_end: NominalLxbCssDoneF<P, T, S>,
    pub block: Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const NominalLxbCssSyntaxCbBlock2<P, T, Self, NominalLxbCssCbDeclarations<P, T, S, Offset>, NominalLxbCssCbQualifiedRule<P, T, S, Offset>, S>>,
}
impl<P, T, S, Offset> Copy for NominalLxbCssCbAtRule<P, T, S, Offset> {}
impl<P, T, S, Offset> Clone for NominalLxbCssCbAtRule<P, T, S, Offset> { fn clone(&self) -> Self { *self } }
#[repr(C)]
pub struct NominalLxbCssCbQualifiedRule<P, T, S, Offset> {
    pub cb: NominalLxbCssCbBase<P, T, S>,
    pub prelude: NominalLxbCssStateF<P, T>,
    pub prelude_end: NominalLxbCssDoneF<P, T, S>,
    pub block: Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const NominalLxbCssSyntaxCbBlock2<P, T, NominalLxbCssCbAtRule<P, T, S, Offset>, NominalLxbCssCbDeclarations<P, T, S, Offset>, Self, S>>,
}
impl<P, T, S, Offset> Copy for NominalLxbCssCbQualifiedRule<P, T, S, Offset> {}
impl<P, T, S, Offset> Clone for NominalLxbCssCbQualifiedRule<P, T, S, Offset> { fn clone(&self) -> Self { *self } }
pub type NominalLxbCssCbDeclarations<P, T, S, Offset> = LxbCssSyntaxCbDeclarations<NominalLxbCssCbBase<P, T, S>, Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> NominalLxbCssStateF<P, T>>, Option<unsafe fn(*mut P, *mut core::ffi::c_void, *mut core::ffi::c_void, *const T, *mut Offset, bool, bool) -> S>>;
pub type NominalLxbCssCbListRules<P, T, S, Offset> = LxbCssSyntaxCbListRules<NominalLxbCssCbBase<P, T, S>, NominalLxbCssStateF<P, T>, Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const NominalLxbCssCbAtRule<P, T, S, Offset>>, Option<unsafe fn(*mut P, *const T, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> *const NominalLxbCssCbQualifiedRule<P, T, S, Offset>>>;
pub type NominalLxbCssCbComponents<P, T, S> = LxbCssSyntaxCbComponents<NominalLxbCssCbBase<P, T, S>, NominalLxbCssStateF<P, T>>;
pub type NominalLxbCssCbFunction<P, T, S> = LxbCssSyntaxCbFunction<NominalLxbCssCbBase<P, T, S>, NominalLxbCssStateF<P, T>>;
pub type NominalLxbCssCbPipe<P, T, S> = LxbCssSyntaxCbPipe<NominalLxbCssCbBase<P, T, S>, NominalLxbCssStateF<P, T>>;
/// Nominal cbx union (round 185).
#[repr(C)]
pub union NominalLxbCssCbx<P, T, S, Offset> {
    pub cb: *const NominalLxbCssCbBase<P, T, S>,
    pub list_rules: *const NominalLxbCssCbListRules<P, T, S, Offset>,
    pub at_rule: *const NominalLxbCssCbAtRule<P, T, S, Offset>,
    pub qualified_rule: *const NominalLxbCssCbQualifiedRule<P, T, S, Offset>,
    pub components: *const NominalLxbCssCbComponents<P, T, S>,
    pub declarations: *const NominalLxbCssCbDeclarations<P, T, S, Offset>,
    pub func: *const NominalLxbCssCbFunction<P, T, S>,
    pub block: *const NominalLxbCssSyntaxCbBlock2<P, T, NominalLxbCssCbAtRule<P, T, S, Offset>, NominalLxbCssCbDeclarations<P, T, S, Offset>, NominalLxbCssCbQualifiedRule<P, T, S, Offset>, S>,
    pub pipe: *const NominalLxbCssCbPipe<P, T, S>,
    pub user: *mut core::ffi::c_void,
}
impl<P, T, S, Offset> Copy for NominalLxbCssCbx<P, T, S, Offset> {}
impl<P, T, S, Offset> Clone for NominalLxbCssCbx<P, T, S, Offset> {
    fn clone(&self) -> Self { *self }
}

/// Nominal lxb_encoding_data concrete cluster (round 185).
#[repr(C)]
pub struct NominalLxbEncodingData2<Un, Char, Codepoint, Status> {
    pub encoding: core::ffi::c_uint,
    pub encode: Option<unsafe fn(*mut LxbEncodingEncode<Self, Char>, *mut *const Codepoint, *const Codepoint) -> Status>,
    pub decode: Option<unsafe fn(*mut LxbEncodingDecode<Un, Self, Codepoint, Status>, *mut *const Char, *const Char) -> Status>,
    pub encode_single: Option<unsafe fn(*mut LxbEncodingEncode<Self, Char>, *mut *mut Char, *const Char, Codepoint) -> i8>,
    pub decode_single: Option<unsafe fn(*mut LxbEncodingDecode<Un, Self, Codepoint, Status>, *mut *const Char, *const Char) -> Codepoint>,
    pub name: *mut Char,
}
impl<Un, Char, Codepoint, Status> Copy for NominalLxbEncodingData2<Un, Char, Codepoint, Status> {}
impl<Un, Char, Codepoint, Status> Clone for NominalLxbEncodingData2<Un, Char, Codepoint, Status> {
    fn clone(&self) -> Self { *self }
}

/// Nominal lxb_dom_document_type concrete cluster (round 186).
/// node field Self-constructs the document type to break the
/// node -> document -> doctype -> node alias cycle E0391.
#[repr(C)]
pub struct NominalLxbDomDocumentType2<Mraw, Hash, Css> {
    pub node: LxbDomNode<LxbDomDocument<Self, LexborStr, LexborAvlNode, Mraw, Hash, Css>>,
    pub name: usize,
    pub public_id: LexborStr,
    pub system_id: LexborStr,
}
impl<Mraw, Hash, Css> Copy for NominalLxbDomDocumentType2<Mraw, Hash, Css> {}
impl<Mraw, Hash, Css> Clone for NominalLxbDomDocumentType2<Mraw, Hash, Css> {
    fn clone(&self) -> Self { *self }
}
const _: () = {
    assert!(core::mem::size_of::<NominalLxbDomDocumentType2<u8, u8, u8>>() == 144);
    assert!(core::mem::offset_of!(NominalLxbDomDocumentType2<u8, u8, u8>, name) == 104);
};

/// Nominal lxb_unicode_normalizer concrete cluster (round 186):
/// decomposition handler Self-constructs to break handler cycle.
#[repr(C)]
pub struct NominalLxbUnicodeNormalizer2<Codepoint, Char> {
    pub decomposition: Option<unsafe fn(*mut Self, Codepoint, *mut *mut LxbUnicodeBuffer<Codepoint>, *mut *const LxbUnicodeBuffer<Codepoint>) -> *mut LxbUnicodeBuffer<Codepoint>>,
    pub composition: Option<unsafe fn(*mut LxbUnicodeBuffer<Codepoint>, *mut LxbUnicodeBuffer<Codepoint>, *mut LxbUnicodeBuffer<Codepoint>)>,
    pub starter: *mut LxbUnicodeBuffer<Codepoint>,
    pub buf: *mut LxbUnicodeBuffer<Codepoint>,
    pub end: *const LxbUnicodeBuffer<Codepoint>,
    pub p: *mut LxbUnicodeBuffer<Codepoint>,
    pub ican: *mut LxbUnicodeBuffer<Codepoint>,
    pub tmp: [Char; 4],
    pub tmp_lenght: u8,
    pub quick_ccc: u8,
    pub quick_type: u8,
    pub flush_cp: usize,
}
impl<Codepoint, Char: Copy> Copy for NominalLxbUnicodeNormalizer2<Codepoint, Char> {}
impl<Codepoint, Char: Copy> Clone for NominalLxbUnicodeNormalizer2<Codepoint, Char> {
    fn clone(&self) -> Self { *self }
}
