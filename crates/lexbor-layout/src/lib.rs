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
