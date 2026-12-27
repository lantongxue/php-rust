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
    pub mode: Option<unsafe extern "C" fn(*mut Self, *mut Token) -> bool>,
    pub original_mode: Option<unsafe extern "C" fn(*mut Self, *mut Token) -> bool>,
    pub before_append_attr: Option<
        unsafe extern "C" fn(*mut Self, *mut Attr, *mut core::ffi::c_void) -> core::ffi::c_uint,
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
