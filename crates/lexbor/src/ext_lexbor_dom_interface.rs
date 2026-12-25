#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct lxb_dom_document_css {
    pub _unused: [u8; 0],
}
extern "C" {
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_dom_node_interface_clone(
        document: *mut lxb_dom_document_t,
        node: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> *mut lxb_dom_node_t;
    fn lxb_dom_document_interface_clone(
        document: *mut lxb_dom_document_t,
        doc: *const lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    fn lxb_dom_document_interface_destroy(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    fn lxb_dom_text_interface_clone(
        document: *mut lxb_dom_document_t,
        text: *const lxb_dom_text_t,
    ) -> *mut lxb_dom_text_t;
    fn lxb_dom_text_interface_destroy(text: *mut lxb_dom_text_t) -> *mut lxb_dom_text_t;
    fn lxb_dom_cdata_section_interface_destroy(
        cdata_section: *mut lxb_dom_cdata_section_t,
    ) -> *mut lxb_dom_cdata_section_t;
    fn lxb_dom_comment_interface_clone(
        document: *mut lxb_dom_document_t,
        text: *const lxb_dom_comment_t,
    ) -> *mut lxb_dom_comment_t;
    fn lxb_dom_comment_interface_destroy(
        comment: *mut lxb_dom_comment_t,
    ) -> *mut lxb_dom_comment_t;
    fn lxb_dom_document_fragment_interface_destroy(
        document_fragment: *mut lxb_dom_document_fragment_t,
    ) -> *mut lxb_dom_document_fragment_t;
    fn lxb_dom_document_type_interface_clone(
        document: *mut lxb_dom_document_t,
        dtype: *const lxb_dom_document_type_t,
    ) -> *mut lxb_dom_document_type_t;
    fn lxb_dom_document_type_interface_destroy(
        document_type: *mut lxb_dom_document_type_t,
    ) -> *mut lxb_dom_document_type_t;
    fn lxb_dom_element_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_element_t;
    fn lxb_dom_element_interface_clone(
        document: *mut lxb_dom_document_t,
        element: *const lxb_dom_element_t,
    ) -> *mut lxb_dom_element_t;
    fn lxb_dom_element_interface_destroy(
        element: *mut lxb_dom_element_t,
    ) -> *mut lxb_dom_element_t;
    fn lxb_dom_processing_instruction_interface_clone(
        document: *mut lxb_dom_document_t,
        processing_instruction: *const lxb_dom_processing_instruction_t,
    ) -> *mut lxb_dom_processing_instruction_t;
    fn lxb_dom_processing_instruction_interface_destroy(
        processing_instruction: *mut lxb_dom_processing_instruction_t,
    ) -> *mut lxb_dom_processing_instruction_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_type {
    pub node: lxb_dom_node_t,
    pub name: lxb_dom_attr_id_t,
    pub public_id: lexbor_str_t,
    pub system_id: lexbor_str_t,
}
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
pub struct lxb_dom_document_fragment {
    pub node: lxb_dom_node_t,
    pub host: *mut lxb_dom_element_t,
}
pub type lxb_dom_document_fragment_t = lxb_dom_document_fragment;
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
pub struct lxb_dom_cdata_section {
    pub text: lxb_dom_text_t,
}
pub type lxb_dom_cdata_section_t = lxb_dom_cdata_section;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_processing_instruction {
    pub char_data: lxb_dom_character_data_t,
    pub target: lexbor_str_t,
}
pub type lxb_dom_processing_instruction_t = lxb_dom_processing_instruction;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_comment {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_comment_t = lxb_dom_comment;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_interface_create(
    mut document: *mut lxb_dom_document_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> *mut ::core::ffi::c_void {
    let mut domel: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    domel = lxb_dom_element_interface_create(document);
    if php_zend_type_core::ptr_is_absent(domel.is_null()) {
        return NULL as *mut ::core::ffi::c_void;
    }
    (*domel).node.local_name = tag_id as uintptr_t;
    (*domel).node.ns = ns as uintptr_t;
    return domel as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut intrfc: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut node: *const lxb_dom_node_t = intrfc as *const lxb_dom_node_t;
    if php_zend_type_core::ptr_is_absent(document.is_null()) {
        document = (*node).owner_document;
    }
    match (*node).type_0 as ::core::ffi::c_uint {
        1 => {
            return lxb_dom_element_interface_clone(
                document,
                intrfc as *const lxb_dom_element_t,
            ) as *mut ::core::ffi::c_void;
        }
        3 => {
            return lxb_dom_text_interface_clone(
                document,
                intrfc as *const lxb_dom_text_t,
            ) as *mut ::core::ffi::c_void;
        }
        7 => {
            return lxb_dom_processing_instruction_interface_clone(
                document,
                intrfc as *const lxb_dom_processing_instruction_t,
            ) as *mut ::core::ffi::c_void;
        }
        8 => {
            return lxb_dom_comment_interface_clone(
                document,
                intrfc as *const lxb_dom_comment_t,
            ) as *mut ::core::ffi::c_void;
        }
        9 => {
            return lxb_dom_document_interface_clone(
                document,
                intrfc as *const lxb_dom_document_t,
            ) as *mut ::core::ffi::c_void;
        }
        10 => {
            return lxb_dom_document_type_interface_clone(
                document,
                intrfc as *const lxb_dom_document_type_t,
            ) as *mut ::core::ffi::c_void;
        }
        _ => {
            return lxb_dom_node_interface_clone(document, node, false_0 != 0)
                as *mut ::core::ffi::c_void;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_interface_destroy(
    mut intrfc: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(intrfc.is_null()) {
        return NULL as *mut ::core::ffi::c_void;
    }
    let mut node: *mut lxb_dom_node_t = intrfc as *mut lxb_dom_node_t;
    match (*node).type_0 as ::core::ffi::c_uint {
        1 => {
            return lxb_dom_element_interface_destroy(intrfc as *mut lxb_dom_element_t)
                as *mut ::core::ffi::c_void;
        }
        3 => {
            return lxb_dom_text_interface_destroy(intrfc as *mut lxb_dom_text_t)
                as *mut ::core::ffi::c_void;
        }
        4 => {
            return lxb_dom_cdata_section_interface_destroy(
                intrfc as *mut lxb_dom_cdata_section_t,
            ) as *mut ::core::ffi::c_void;
        }
        7 => {
            return lxb_dom_processing_instruction_interface_destroy(
                intrfc as *mut lxb_dom_processing_instruction_t,
            ) as *mut ::core::ffi::c_void;
        }
        8 => {
            return lxb_dom_comment_interface_destroy(intrfc as *mut lxb_dom_comment_t)
                as *mut ::core::ffi::c_void;
        }
        9 => {
            return lxb_dom_document_interface_destroy(intrfc as *mut lxb_dom_document_t)
                as *mut ::core::ffi::c_void;
        }
        10 => {
            return lxb_dom_document_type_interface_destroy(
                intrfc as *mut lxb_dom_document_type_t,
            ) as *mut ::core::ffi::c_void;
        }
        11 => {
            return lxb_dom_document_fragment_interface_destroy(
                intrfc as *mut lxb_dom_document_fragment_t,
            ) as *mut ::core::ffi::c_void;
        }
        _ => {
            return lexbor_mraw_free(
                (*(*node).owner_document).mraw,
                intrfc as *mut ::core::ffi::c_void,
            ) as *mut ::core::ffi::c_void;
        }
    };
}
