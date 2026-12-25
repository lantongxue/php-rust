#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct lxb_html_tree {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_css {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_type {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_body_element {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_head_element {
    pub _unused: [u8; 0],
}
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_realloc(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        new_size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_strip_collapse_whitespace(target: *mut lexbor_str_t);
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lxb_html_tree_t = lxb_html_tree;
pub type lxb_tag_id_t = uintptr_t;
pub type lxb_ns_id_t = uintptr_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node {
    pub event_target: lxb_dom_event_target_t,
    pub local_name: uintptr_t,
    pub prefix: uintptr_t,
    pub ns: uintptr_t,
    pub owner_document: *mut lxb_dom_document_t,
    pub next: *mut lxb_dom_node_t,
    pub prev: *mut lxb_dom_node_t,
    pub parent: *mut lxb_dom_node_t,
    pub first_child: *mut lxb_dom_node_t,
    pub last_child: *mut lxb_dom_node_t,
    pub user: *mut ::core::ffi::c_void,
    pub type_0: lxb_dom_node_type_t,
    pub line: size_t,
}
pub type lxb_dom_node_type_t = ::core::ffi::c_uint;
pub const LXB_DOM_NODE_TYPE_LAST_ENTRY: lxb_dom_node_type_t = 15;
pub const LXB_DOM_NODE_TYPE_SHADOW_ROOT: lxb_dom_node_type_t = 14;
pub const LXB_DOM_NODE_TYPE_CHARACTER_DATA: lxb_dom_node_type_t = 13;
pub const LXB_DOM_NODE_TYPE_NOTATION: lxb_dom_node_type_t = 12;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT: lxb_dom_node_type_t = 11;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_TYPE: lxb_dom_node_type_t = 10;
pub const LXB_DOM_NODE_TYPE_DOCUMENT: lxb_dom_node_type_t = 9;
pub const LXB_DOM_NODE_TYPE_COMMENT: lxb_dom_node_type_t = 8;
pub const LXB_DOM_NODE_TYPE_PROCESSING_INSTRUCTION: lxb_dom_node_type_t = 7;
pub const LXB_DOM_NODE_TYPE_ENTITY: lxb_dom_node_type_t = 6;
pub const LXB_DOM_NODE_TYPE_ENTITY_REFERENCE: lxb_dom_node_type_t = 5;
pub const LXB_DOM_NODE_TYPE_CDATA_SECTION: lxb_dom_node_type_t = 4;
pub const LXB_DOM_NODE_TYPE_TEXT: lxb_dom_node_type_t = 3;
pub const LXB_DOM_NODE_TYPE_ATTRIBUTE: lxb_dom_node_type_t = 2;
pub const LXB_DOM_NODE_TYPE_ELEMENT: lxb_dom_node_type_t = 1;
pub const LXB_DOM_NODE_TYPE_UNDEF: lxb_dom_node_type_t = 0;
pub type lxb_dom_node_t = lxb_dom_node;
pub type lxb_dom_document_t = lxb_dom_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document {
    pub node: lxb_dom_node_t,
    pub compat_mode: lxb_dom_document_cmode_t,
    pub type_0: lxb_dom_document_dtype_t,
    pub doctype: *mut lxb_dom_document_type_t,
    pub element: *mut lxb_dom_element_t,
    pub create_interface: lxb_dom_interface_create_f,
    pub clone_interface: lxb_dom_interface_clone_f,
    pub destroy_interface: lxb_dom_interface_destroy_f,
    pub node_cb: *const lxb_dom_document_node_cb_t,
    pub mraw: *mut lexbor_mraw_t,
    pub text: *mut lexbor_mraw_t,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub prefix: *mut lexbor_hash_t,
    pub ns: *mut lexbor_hash_t,
    pub parser: *mut ::core::ffi::c_void,
    pub user: *mut ::core::ffi::c_void,
    pub css: *mut lxb_dom_document_css_t,
    pub tags_inherited: bool,
    pub ns_inherited: bool,
    pub scripting: bool,
}
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lexbor_hash_t = lexbor_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash {
    pub entries: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub table: *mut *mut lexbor_hash_entry_t,
    pub table_size: size_t,
    pub struct_size: size_t,
}
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_node_cb_t {
    pub insert: lxb_dom_node_cb_insert_f,
    pub remove: lxb_dom_node_cb_remove_f,
    pub destroy: lxb_dom_node_cb_destroy_f,
    pub set_value: lxb_dom_node_cb_set_value_f,
}
pub type lxb_dom_node_cb_set_value_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t, *const lxb_char_t, size_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_destroy_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_remove_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_insert_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_interface_destroy_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_t = ();
pub type lxb_dom_interface_clone_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_create_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        lxb_tag_id_t,
        lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_element_t = lxb_dom_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_element {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub is_value: *mut lexbor_str_t,
    pub first_attr: *mut lxb_dom_attr_t,
    pub last_attr: *mut lxb_dom_attr_t,
    pub attr_id: *mut lxb_dom_attr_t,
    pub attr_class: *mut lxb_dom_attr_t,
    pub style: *mut lexbor_avl_node_t,
    pub list: *mut ::core::ffi::c_void,
    pub custom_state: lxb_dom_element_custom_state_t,
}
pub type lxb_dom_element_custom_state_t = ::core::ffi::c_uint;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM: lxb_dom_element_custom_state_t = 3;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED: lxb_dom_element_custom_state_t = 2;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_FAILED: lxb_dom_element_custom_state_t = 1;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED: lxb_dom_element_custom_state_t = 0;
pub type lexbor_avl_node_t = lexbor_avl_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl_node {
    pub type_0: size_t,
    pub height: ::core::ffi::c_short,
    pub value: *mut ::core::ffi::c_void,
    pub left: *mut lexbor_avl_node_t,
    pub right: *mut lexbor_avl_node_t,
    pub parent: *mut lexbor_avl_node_t,
}
pub type lxb_dom_attr_t = lxb_dom_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub value: *mut lexbor_str_t,
    pub owner: *mut lxb_dom_element_t,
    pub next: *mut lxb_dom_attr_t,
    pub prev: *mut lxb_dom_attr_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_character_data {
    pub node: lxb_dom_node_t,
    pub data: lexbor_str_t,
}
pub type lxb_dom_character_data_t = lxb_dom_character_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_text {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_text_t = lxb_dom_text;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document {
    pub dom_document: lxb_dom_document_t,
    pub iframe_srcdoc: *mut ::core::ffi::c_void,
    pub head: *mut lxb_html_head_element_t,
    pub body: *mut lxb_html_body_element_t,
    pub parse_cb: *const lxb_html_document_parse_cb_t,
    pub done: lxb_html_document_done_cb_f,
    pub ready_state: lxb_html_document_ready_state_t,
    pub opt: lxb_html_document_opt_t,
}
pub type lxb_html_document_opt_t = ::core::ffi::c_uint;
pub type lxb_html_document_ready_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_DOCUMENT_READY_STATE_COMPLETE: lxb_html_document_ready_state_t = 3;
pub const LXB_HTML_DOCUMENT_READY_STATE_INTERACTIVE: lxb_html_document_ready_state_t = 2;
pub const LXB_HTML_DOCUMENT_READY_STATE_LOADING: lxb_html_document_ready_state_t = 1;
pub const LXB_HTML_DOCUMENT_READY_STATE_UNDEF: lxb_html_document_ready_state_t = 0;
pub type lxb_html_document_done_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_document_t) -> lxb_status_t,
>;
pub type lxb_html_document_t = lxb_html_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document_parse_cb_t {
    pub script: lxb_html_document_parse_cb_f,
    pub style: lxb_html_document_parse_cb_f,
}
pub type lxb_html_document_parse_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_head_element_t = lxb_html_head_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_title_element {
    pub element: lxb_html_element_t,
    pub strict_text: *mut lexbor_str_t,
}
pub type lxb_html_title_element_t = lxb_html_title_element;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_dom_document_create_struct(
    mut document: *mut lxb_dom_document_t,
    mut struct_size: size_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc((*document).mraw, struct_size);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_destroy_struct(
    mut document: *mut lxb_dom_document_t,
    mut structure: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_free((*document).mraw, structure);
}
#[inline]
unsafe extern "C" fn lxb_html_document_original_ref(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_document_t {
    if (*(document as *mut lxb_dom_node_t)).owner_document
        != &raw mut (*document).dom_document
    {
        return (*(document as *mut lxb_dom_node_t)).owner_document;
    }
    return document as *mut lxb_dom_document_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_title_element_interface_create(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_title_element_t {
    let mut element: *mut lxb_html_title_element_t = ::core::ptr::null_mut::<
        lxb_html_title_element_t,
    >();
    element = lexbor_mraw_calloc(
        (*document).dom_document.mraw,
        ::core::mem::size_of::<lxb_html_title_element_t>() as size_t,
    ) as *mut lxb_html_title_element_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_title_element_t>();
    }
    let mut node: *mut lxb_dom_node_t = element as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_html_document_original_ref(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_ELEMENT;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_title_element_interface_destroy(
    mut title: *mut lxb_html_title_element_t,
) -> *mut lxb_html_title_element_t {
    let mut text: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut doc: *mut lxb_dom_document_t = (*(title as *mut lxb_dom_node_t))
        .owner_document;
    text = (*title).strict_text;
    lxb_dom_node_interface_destroy(title as *mut lxb_dom_node_t);
    if php_zend_type_core::ptr_is_present(text.is_null()) {
        lexbor_str_destroy(text, (*doc).text, false_0 != 0);
        lxb_dom_document_destroy_struct(doc, text as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<lxb_html_title_element_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_title_element_text(
    mut title: *mut lxb_html_title_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut text: *mut lxb_dom_text_t = ::core::ptr::null_mut::<lxb_dom_text_t>();
    if !(*(title as *mut lxb_dom_node_t)).first_child.is_null() {
        if !((*(*(title as *mut lxb_dom_node_t)).first_child).type_0
            as ::core::ffi::c_uint
            != LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            text = ::core::ptr::null_mut::<lxb_dom_text_t>();
            text = (*(title as *mut lxb_dom_node_t)).first_child as *mut lxb_dom_text_t;
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (*text).char_data.data.length;
            }
            return (*text).char_data.data.data;
        }
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = 0 as size_t;
    }
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_title_element_strict_text(
    mut title: *mut lxb_html_title_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut text: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut text_len: size_t = 0;
    let mut doc: *mut lxb_dom_document_t = (*(title as *mut lxb_dom_node_t))
        .owner_document;
    text = lxb_html_title_element_text(title, &raw mut text_len);
    if php_zend_type_core::ptr_is_present(text.is_null()) {
        if php_zend_type_core::ptr_is_present((*title).strict_text.is_null()) {
            if (*(*title).strict_text).length < text_len {
                let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
                data = lexbor_str_realloc(
                    (*title).strict_text,
                    (*doc).text,
                    text_len.wrapping_add(1 as size_t),
                );
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    current_block = 13458715246837169823;
                } else {
                    current_block = 10599921512955367680;
                }
            } else {
                current_block = 10599921512955367680;
            }
        } else {
            (*title).strict_text = lxb_dom_document_create_struct(
                doc,
                ::core::mem::size_of::<lexbor_str_t>() as size_t,
            ) as *mut lexbor_str_t;
            if php_zend_type_core::ptr_is_absent((*title).strict_text.is_null()) {
                current_block = 13458715246837169823;
            } else {
                lexbor_str_init((*title).strict_text, (*doc).text, text_len);
                if (*(*title).strict_text).data.is_null() {
                    (*title).strict_text = lxb_dom_document_destroy_struct(
                        doc,
                        (*title).strict_text as *mut ::core::ffi::c_void,
                    ) as *mut lexbor_str_t;
                    current_block = 13458715246837169823;
                } else {
                    current_block = 10599921512955367680;
                }
            }
        }
        match current_block {
            13458715246837169823 => {}
            _ => {
                memcpy(
                    (*(*title).strict_text).data as *mut ::core::ffi::c_void,
                    text as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_char_t>() as size_t)
                        .wrapping_mul(text_len),
                );
                *(*(*title).strict_text).data.offset(text_len as isize) = 0
                    as lxb_char_t;
                (*(*title).strict_text).length = text_len;
                lexbor_str_strip_collapse_whitespace((*title).strict_text);
                if php_zend_type_core::ptr_is_present(len.is_null()) {
                    *len = (*(*title).strict_text).length;
                }
                return (*(*title).strict_text).data;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = 0 as size_t;
    }
    return ::core::ptr::null::<lxb_char_t>();
}
