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
#[repr(C)]
pub struct lxb_dom_document_type {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_form_element {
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
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_delete(array: *mut lexbor_array_t, begin: size_t, length: size_t);
    fn lxb_html_tree_insert_foreign_element(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        ns: lxb_ns_id_t,
        only_add_stack: bool,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_open_elements_find_by_node_reverse(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        return_pos: *mut size_t,
    ) -> bool;
    fn lxb_dom_element_compare(
        first: *mut lxb_dom_element_t,
        second: *mut lxb_dom_element_t,
    ) -> bool;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lxb_tag_id_t = uintptr_t;
pub type lxb_ns_id_t = uintptr_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_0 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_0 = 7;
pub const LXB_NS_XML: C2RustUnnamed_0 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_0 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_0 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_0 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_0 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_0 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_0 = 0;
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
    pub u: C2RustUnnamed_1,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer {
    pub state: lxb_html_tokenizer_state_f,
    pub state_return: lxb_html_tokenizer_state_f,
    pub callback_token_done: lxb_html_tokenizer_token_f,
    pub callback_token_ctx: *mut ::core::ffi::c_void,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub attrs_mraw: *mut lexbor_mraw_t,
    pub mraw: *mut lexbor_mraw_t,
    pub token: *mut lxb_html_token_t,
    pub dobj_token: *mut lexbor_dobject_t,
    pub dobj_token_attr: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub tree: *mut lxb_html_tree_t,
    pub markup: *const lxb_char_t,
    pub temp: *const lxb_char_t,
    pub tmp_tag_id: lxb_tag_id_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub begin: *const lxb_char_t,
    pub last: *const lxb_char_t,
    pub current_line: size_t,
    pub current_column: size_t,
    pub entity: *const lexbor_sbst_entry_static_t,
    pub entity_match: *const lexbor_sbst_entry_static_t,
    pub entity_start: uintptr_t,
    pub entity_end: uintptr_t,
    pub entity_length: uint32_t,
    pub entity_number: uint32_t,
    pub is_attribute: bool,
    pub opt: lxb_html_tokenizer_opt_t,
    pub status: lxb_status_t,
    pub is_eof: bool,
    pub utf8_buf: [lxb_char_t; 4],
    pub utf8_buf_len: ::core::ffi::c_uint,
    pub base: *mut lxb_html_tokenizer_t,
    pub ref_count: size_t,
}
pub type lxb_html_tokenizer_t = lxb_html_tokenizer;
pub type lxb_html_tokenizer_opt_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
}
pub type lxb_html_tree_t = lxb_html_tree;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree {
    pub tkz_ref: *mut lxb_html_tokenizer_t,
    pub document: *mut lxb_html_document_t,
    pub fragment: *mut lxb_dom_node_t,
    pub form: *mut lxb_html_form_element_t,
    pub open_elements: *mut lexbor_array_t,
    pub active_formatting: *mut lexbor_array_t,
    pub template_insertion_modes: *mut lexbor_array_obj_t,
    pub pending_table: lxb_html_tree_pending_table_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: lxb_html_tree_insertion_mode_f,
    pub original_mode: lxb_html_tree_insertion_mode_f,
    pub before_append_attr: lxb_html_tree_append_attr_f,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lxb_html_tree_append_attr_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tree_t,
        *mut lxb_dom_attr_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_html_tree_insertion_mode_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_t {
    pub begin: *const lxb_char_t,
    pub end: *const lxb_char_t,
    pub line: size_t,
    pub column: size_t,
    pub text_start: *const lxb_char_t,
    pub text_end: *const lxb_char_t,
    pub attr_first: *mut lxb_html_token_attr_t,
    pub attr_last: *mut lxb_html_token_attr_t,
    pub base_element: *mut ::core::ffi::c_void,
    pub null_count: size_t,
    pub tag_id: lxb_tag_id_t,
    pub type_0: lxb_html_token_type_t,
}
pub type lxb_html_token_type_t = ::core::ffi::c_int;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_attr {
    pub name_begin: *const lxb_char_t,
    pub name_end: *const lxb_char_t,
    pub value_begin: *const lxb_char_t,
    pub value_end: *const lxb_char_t,
    pub name: *const lxb_dom_attr_data_t,
    pub value: *mut lxb_char_t,
    pub value_size: size_t,
    pub next: *mut lxb_html_token_attr_t,
    pub prev: *mut lxb_html_token_attr_t,
    pub type_0: lxb_html_token_attr_type_t,
}
pub type lxb_html_token_attr_type_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_pending_table_t {
    pub text_list: *mut lexbor_array_obj_t,
    pub have_non_ws: bool,
}
pub type lxb_html_form_element_t = lxb_html_form_element;
pub type lxb_html_document_t = lxb_html_document;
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
pub type lxb_html_tokenizer_token_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *mut lxb_html_token_t,
        *mut ::core::ffi::c_void,
    ) -> *mut lxb_html_token_t,
>;
pub type lxb_html_tokenizer_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *const lxb_char_t,
        *const lxb_char_t,
    ) -> *const lxb_char_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_html_tree_insert_html_element(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> *mut lxb_html_element_t {
    return lxb_html_tree_insert_foreign_element(
        tree,
        token,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        false_0 != 0,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_active_formatting_push(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_status_t {
    return lexbor_array_push(
        (*tree).active_formatting,
        node as *mut ::core::ffi::c_void,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_active_formatting_remove(
    mut tree: *mut lxb_html_tree_t,
    mut idx: size_t,
) {
    lexbor_array_delete((*tree).active_formatting, idx, 1 as size_t);
}
static mut lxb_html_tree_active_formatting_marker_static: lxb_html_element_t = lxb_html_element {
    element: lxb_dom_element {
        node: lxb_dom_node {
            event_target: lxb_dom_event_target {
                events: ::core::ptr::null::<::core::ffi::c_void>()
                    as *mut ::core::ffi::c_void,
            },
            local_name: 0,
            prefix: 0,
            ns: 0,
            owner_document: ::core::ptr::null::<lxb_dom_document_t>()
                as *mut lxb_dom_document_t,
            next: ::core::ptr::null::<lxb_dom_node_t>() as *mut lxb_dom_node_t,
            prev: ::core::ptr::null::<lxb_dom_node_t>() as *mut lxb_dom_node_t,
            parent: ::core::ptr::null::<lxb_dom_node_t>() as *mut lxb_dom_node_t,
            first_child: ::core::ptr::null::<lxb_dom_node_t>() as *mut lxb_dom_node_t,
            last_child: ::core::ptr::null::<lxb_dom_node_t>() as *mut lxb_dom_node_t,
            user: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            type_0: LXB_DOM_NODE_TYPE_UNDEF,
            line: 0,
        },
        upper_name: 0,
        qualified_name: 0,
        is_value: ::core::ptr::null::<lexbor_str_t>() as *mut lexbor_str_t,
        first_attr: ::core::ptr::null::<lxb_dom_attr_t>() as *mut lxb_dom_attr_t,
        last_attr: ::core::ptr::null::<lxb_dom_attr_t>() as *mut lxb_dom_attr_t,
        attr_id: ::core::ptr::null::<lxb_dom_attr_t>() as *mut lxb_dom_attr_t,
        attr_class: ::core::ptr::null::<lxb_dom_attr_t>() as *mut lxb_dom_attr_t,
        style: ::core::ptr::null::<lexbor_avl_node_t>() as *mut lexbor_avl_node_t,
        list: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        custom_state: LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED,
    },
};
static mut lxb_html_tree_active_formatting_marker_node_static: *mut lxb_dom_node_t = unsafe {
    &raw const lxb_html_tree_active_formatting_marker_static as *mut lxb_html_element_t
        as *mut lxb_dom_node_t
};
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_marker() -> *mut lxb_html_element_t {
    return &raw mut lxb_html_tree_active_formatting_marker_static;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_up_to_last_marker(
    mut tree: *mut lxb_html_tree_t,
) {
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).active_formatting).list;
    while (*(*tree).active_formatting).length != 0 as size_t {
        (*(*tree).active_formatting).length = (*(*tree).active_formatting)
            .length
            .wrapping_sub(1);
        if *list.offset((*(*tree).active_formatting).length as isize)
            == &raw mut lxb_html_tree_active_formatting_marker_static
                as *mut ::core::ffi::c_void
        {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_remove_by_node(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) {
    let mut delta: size_t = 0;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).active_formatting).list;
    let mut idx: size_t = (*(*tree).active_formatting).length;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        if !(*list.offset(idx as isize) == node as *mut ::core::ffi::c_void) {
            continue;
        }
        delta = (*(*tree).active_formatting)
            .length
            .wrapping_sub(idx)
            .wrapping_sub(1 as size_t);
        memmove(
            list.offset(idx as isize) as *mut ::core::ffi::c_void,
            list.offset(idx as isize).offset(1 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                .wrapping_mul(delta),
        );
        (*(*tree).active_formatting).length = (*(*tree).active_formatting)
            .length
            .wrapping_sub(1);
        break;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_find_by_node(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
    mut return_pos: *mut size_t,
) -> bool {
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).active_formatting).list;
    let mut i: size_t = 0 as size_t;
    while i < (*(*tree).active_formatting).length {
        if *list.offset(i as isize) == node as *mut ::core::ffi::c_void {
            if php_zend_type_core::ptr_is_present(return_pos.is_null()) {
                *return_pos = i;
            }
            return true_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(return_pos.is_null()) {
        *return_pos = 0 as size_t;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_find_by_node_reverse(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
    mut return_pos: *mut size_t,
) -> bool {
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).active_formatting).list;
    let mut len: size_t = (*(*tree).active_formatting).length;
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        if *list.offset(len as isize) == node as *mut ::core::ffi::c_void {
            if php_zend_type_core::ptr_is_present(return_pos.is_null()) {
                *return_pos = len;
            }
            return true_0 != 0;
        }
    }
    if php_zend_type_core::ptr_is_present(return_pos.is_null()) {
        *return_pos = 0 as size_t;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_reconstruct_elements(
    mut tree: *mut lxb_html_tree_t,
) -> lxb_status_t {
    if (*(*tree).active_formatting).length == 0 as size_t {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    let mut af: *mut lexbor_array_t = (*tree).active_formatting;
    let mut list: *mut *mut ::core::ffi::c_void = (*af).list;
    let mut af_idx: size_t = (*af).length.wrapping_sub(1 as size_t);
    if *list.offset(af_idx as isize)
        == &raw mut lxb_html_tree_active_formatting_marker_static
            as *mut ::core::ffi::c_void
        || lxb_html_tree_open_elements_find_by_node_reverse(
            tree,
            *list.offset(af_idx as isize) as *mut lxb_dom_node_t,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int != 0
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    while php_zend_type_core::value_is_nonzero(af_idx) {
        af_idx = af_idx.wrapping_sub(1);
        if !(*list.offset(af_idx as isize)
            == &raw mut lxb_html_tree_active_formatting_marker_static
                as *mut ::core::ffi::c_void
            || lxb_html_tree_open_elements_find_by_node_reverse(
                tree,
                *list.offset(af_idx as isize) as *mut lxb_dom_node_t,
                ::core::ptr::null_mut::<size_t>(),
            ) as ::core::ffi::c_int != 0)
        {
            continue;
        }
        af_idx = af_idx.wrapping_add(1);
        break;
    }
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut fake_token: lxb_html_token_t = lxb_html_token_t {
        begin: ::core::ptr::null::<lxb_char_t>(),
        end: ::core::ptr::null::<lxb_char_t>(),
        line: 0,
        column: 0,
        text_start: ::core::ptr::null::<lxb_char_t>(),
        text_end: ::core::ptr::null::<lxb_char_t>(),
        attr_first: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
        attr_last: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
        base_element: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        null_count: 0,
        tag_id: 0,
        type_0: 0,
    };
    while af_idx < (*af).length {
        node = *list.offset(af_idx as isize) as *mut lxb_dom_node_t;
        fake_token.tag_id = (*node).local_name as lxb_tag_id_t;
        fake_token.base_element = node as *mut ::core::ffi::c_void;
        element = lxb_html_tree_insert_html_element(tree, &raw mut fake_token);
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        let ref mut fresh0 = *list.offset(af_idx as isize);
        *fresh0 = element as *mut lxb_dom_node_t as *mut ::core::ffi::c_void;
        af_idx = af_idx.wrapping_add(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_between_last_marker(
    mut tree: *mut lxb_html_tree_t,
    mut tag_idx: lxb_tag_id_t,
    mut return_idx: *mut size_t,
) -> *mut lxb_dom_node_t {
    let mut list: *mut *mut lxb_dom_node_t = (*(*tree).active_formatting).list
        as *mut *mut lxb_dom_node_t;
    let mut idx: size_t = (*(*tree).active_formatting).length;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        if *list.offset(idx as isize)
            == lxb_html_tree_active_formatting_marker_node_static
        {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
        if (**list.offset(idx as isize)).local_name == tag_idx
            && (**list.offset(idx as isize)).ns
                == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
        {
            if php_zend_type_core::ptr_is_present(return_idx.is_null()) {
                *return_idx = idx;
            }
            return *list.offset(idx as isize);
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_active_formatting_push_with_check_dupl(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) {
    let mut list: *mut *mut lxb_dom_node_t = (*(*tree).active_formatting).list
        as *mut *mut lxb_dom_node_t;
    let mut idx: size_t = (*(*tree).active_formatting).length;
    let mut earliest_idx: size_t = if php_zend_type_core::value_is_nonzero(idx) {
        idx.wrapping_sub(1 as size_t)
    } else {
        0 as size_t
    };
    let mut count: size_t = 0 as size_t;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        if *list.offset(idx as isize)
            == lxb_html_tree_active_formatting_marker_node_static
        {
            break;
        }
        if (**list.offset(idx as isize)).local_name == (*node).local_name
            && (**list.offset(idx as isize)).ns == (*node).ns
            && lxb_dom_element_compare(
                *list.offset(idx as isize) as *mut lxb_dom_element_t,
                node as *mut lxb_dom_element_t,
            ) as ::core::ffi::c_int != 0
        {
            count = count.wrapping_add(1);
            earliest_idx = idx;
        }
    }
    if count >= 3 as size_t {
        lxb_html_tree_active_formatting_remove(tree, earliest_idx);
    }
    lxb_html_tree_active_formatting_push(tree, node);
}
