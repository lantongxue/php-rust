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
#[repr(C)]
pub struct lxb_dom_comment {
    pub _unused: [u8; 0],
}
extern "C" {
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_pop(array: *mut lexbor_array_t) -> *mut ::core::ffi::c_void;
    fn lxb_dom_node_insert_child_wo_events(
        to: *mut lxb_dom_node_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_dom_node_insert_before_wo_events(
        to: *mut lxb_dom_node_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_token_data_split_ws_begin(
        token: *mut lxb_html_token_t,
        ws_token: *mut lxb_html_token_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lxb_html_tree_process_abort(tree: *mut lxb_html_tree_t) -> bool;
    fn lxb_html_tree_parse_error(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        id: lxb_html_tree_error_id_t,
    );
    fn lxb_html_tree_appropriate_place_inserting_node(
        tree: *mut lxb_html_tree_t,
        override_target: *mut lxb_dom_node_t,
        ipos: *mut lxb_html_tree_insertion_position_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_insert_foreign_element(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        ns: lxb_ns_id_t,
        only_add_stack: bool,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_create_element_for_token(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        ns: lxb_ns_id_t,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_insert_character(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        ret_node: *mut *mut lxb_dom_node_t,
    ) -> lxb_status_t;
    fn lxb_html_tree_insert_comment(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        pos: *mut lxb_dom_node_t,
    ) -> *mut lxb_dom_comment_t;
    fn lxb_html_tree_generic_rawtext_parsing(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_generic_rcdata_parsing(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_generate_all_implied_end_tags_thoroughly(
        tree: *mut lxb_html_tree_t,
        ex_tag: lxb_tag_id_t,
        ex_ns: lxb_ns_id_t,
    );
    fn lxb_html_tree_reset_insertion_mode_appropriately(tree: *mut lxb_html_tree_t);
    fn lxb_html_tree_insertion_mode_in_head_noscript(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_after_head(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_body(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_text(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_template(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_pop_until_tag_id(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        exclude: bool,
    );
    fn lxb_html_tree_open_elements_find_reverse(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        return_index: *mut size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_active_formatting_marker() -> *mut lxb_html_element_t;
    fn lxb_html_tree_active_formatting_up_to_last_marker(tree: *mut lxb_html_tree_t);
    fn lxb_html_script_element_interface_destroy(
        script_element: *mut lxb_html_script_element_t,
    ) -> *mut lxb_html_script_element_t;
    fn lxb_html_template_element_interface_destroy(
        template_element: *mut lxb_html_template_element_t,
    ) -> *mut lxb_html_template_element_t;
    fn lxb_html_tokenizer_state_script_data_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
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
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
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
pub type lxb_tag_id_t = uintptr_t;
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
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_node_t = lxb_dom_node;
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
    pub u: C2RustUnnamed_0,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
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
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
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
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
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
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_HTML_STATUS_OK: C2RustUnnamed_1 = 0;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_2 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_2 = 7;
pub const LXB_NS_XML: C2RustUnnamed_2 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_2 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_2 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_2 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_2 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_2 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_2 = 0;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_3 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_3 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_3 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_3 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_3 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_3 = 193;
pub const LXB_TAG_U: C2RustUnnamed_3 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_3 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_3 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_3 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_3 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_3 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_3 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_3 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_3 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_3 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_3 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_3 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_3 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_3 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_3 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_3 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_3 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_3 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_3 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_3 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_3 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_3 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_3 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_3 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_3 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_3 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_3 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_3 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_3 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_3 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_3 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_3 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_3 = 160;
pub const LXB_TAG_S: C2RustUnnamed_3 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_3 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_3 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_3 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_3 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_3 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_3 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_3 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_3 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_3 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_3 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_3 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_3 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_3 = 146;
pub const LXB_TAG_P: C2RustUnnamed_3 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_3 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_3 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_3 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_3 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_3 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_3 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_3 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_3 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_3 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_3 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_3 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_3 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_3 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_3 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_3 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_3 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_3 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_3 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_3 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_3 = 125;
pub const LXB_TAG_META: C2RustUnnamed_3 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_3 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_3 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_3 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_3 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_3 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_3 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_3 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_3 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_3 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_3 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_3 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_3 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_3 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_3 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_3 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_3 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_3 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_3 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_3 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_3 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_3 = 103;
pub const LXB_TAG_I: C2RustUnnamed_3 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_3 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_3 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_3 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_3 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_3 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_3 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_3 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_3 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_3 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_3 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_3 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_3 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_3 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_3 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_3 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_3 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_3 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_3 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_3 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_3 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_3 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_3 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_3 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_3 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_3 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_3 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_3 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_3 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_3 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_3 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_3 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_3 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_3 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_3 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_3 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_3 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_3 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_3 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_3 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_3 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_3 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_3 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_3 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_3 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_3 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_3 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_3 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_3 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_3 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_3 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_3 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_3 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_3 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_3 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_3 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_3 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_3 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_3 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_3 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_3 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_3 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_3 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_3 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_3 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_3 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_3 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_3 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_3 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_3 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_3 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_3 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_3 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_3 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_3 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_3 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_3 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_3 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_3 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_3 = 23;
pub const LXB_TAG_B: C2RustUnnamed_3 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_3 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_3 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_3 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_3 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_3 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_3 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_3 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_3 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_3 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_3 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_3 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_3 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_3 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_3 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_3 = 7;
pub const LXB_TAG_A: C2RustUnnamed_3 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_3 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_3 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_3 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_3 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_3 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_3 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_fragment {
    pub node: lxb_dom_node_t,
    pub host: *mut lxb_dom_element_t,
}
pub type lxb_dom_document_fragment_t = lxb_dom_document_fragment;
pub type lxb_dom_comment_t = lxb_dom_comment;
pub type lxb_html_token_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_TYPE_DONE: lxb_html_token_type = 8;
pub const LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS: lxb_html_token_type = 4;
pub const LXB_HTML_TOKEN_TYPE_CLOSE_SELF: lxb_html_token_type = 2;
pub const LXB_HTML_TOKEN_TYPE_CLOSE: lxb_html_token_type = 1;
pub const LXB_HTML_TOKEN_TYPE_OPEN: lxb_html_token_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_script_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_script_element_t = lxb_html_script_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_template_element {
    pub element: lxb_html_element_t,
    pub content: *mut lxb_dom_document_fragment_t,
}
pub type lxb_html_template_element_t = lxb_html_template_element;
pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_RULES_ERROR_LAST_ENTRY: lxb_html_tree_error_id_t = 42;
pub const LXB_HTML_RULES_ERROR_OPPAOPOPINSC: lxb_html_tree_error_id_t = 41;
pub const LXB_HTML_RULES_ERROR_OPPAOPINSC: lxb_html_tree_error_id_t = 40;
pub const LXB_HTML_RULES_ERROR_HRPASEOPOPINSC: lxb_html_tree_error_id_t = 39;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPASE: lxb_html_tree_error_id_t = 38;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPAIN: lxb_html_tree_error_id_t = 37;
pub const LXB_HTML_RULES_ERROR_SEINSC: lxb_html_tree_error_id_t = 36;
pub const LXB_HTML_RULES_ERROR_DOTOFOCOMO: lxb_html_tree_error_id_t = 35;
pub const LXB_HTML_RULES_ERROR_DOTOAFFRMO: lxb_html_tree_error_id_t = 34;
pub const LXB_HTML_RULES_ERROR_DOTOINFRMO: lxb_html_tree_error_id_t = 33;
pub const LXB_HTML_RULES_ERROR_DOTOAFBOMO: lxb_html_tree_error_id_t = 32;
pub const LXB_HTML_RULES_ERROR_DOTOINSEMO: lxb_html_tree_error_id_t = 31;
pub const LXB_HTML_RULES_ERROR_DOTOINTAMO: lxb_html_tree_error_id_t = 30;
pub const LXB_HTML_RULES_ERROR_CHINTATE: lxb_html_tree_error_id_t = 29;
pub const LXB_HTML_RULES_ERROR_UNENOFFI: lxb_html_tree_error_id_t = 28;
pub const LXB_HTML_RULES_ERROR_UNELINACFOST: lxb_html_tree_error_id_t = 27;
pub const LXB_HTML_RULES_ERROR_UNELINSC: lxb_html_tree_error_id_t = 26;
pub const LXB_HTML_RULES_ERROR_MIELINSC: lxb_html_tree_error_id_t = 25;
pub const LXB_HTML_RULES_ERROR_NOBOELINSC: lxb_html_tree_error_id_t = 24;
pub const LXB_HTML_RULES_ERROR_MIELINOPELST: lxb_html_tree_error_id_t = 23;
pub const LXB_HTML_RULES_ERROR_UNELINOPELST: lxb_html_tree_error_id_t = 22;
pub const LXB_HTML_RULES_ERROR_OPELISWR: lxb_html_tree_error_id_t = 21;
pub const LXB_HTML_RULES_ERROR_BAENOPELISWR: lxb_html_tree_error_id_t = 20;
pub const LXB_HTML_RULES_ERROR_DOTOINBOMO: lxb_html_tree_error_id_t = 19;
pub const LXB_HTML_RULES_ERROR_HETOAFHEMO: lxb_html_tree_error_id_t = 18;
pub const LXB_HTML_RULES_ERROR_DOTOAFHEMO: lxb_html_tree_error_id_t = 17;
pub const LXB_HTML_RULES_ERROR_DOTOINHENOMO: lxb_html_tree_error_id_t = 16;
pub const LXB_HTML_RULES_ERROR_TEELISNOCUINHEMO: lxb_html_tree_error_id_t = 15;
pub const LXB_HTML_RULES_ERROR_TECLTOWIOPINHEMO: lxb_html_tree_error_id_t = 14;
pub const LXB_HTML_RULES_ERROR_UNCLTOINHEMO: lxb_html_tree_error_id_t = 13;
pub const LXB_HTML_RULES_ERROR_HETOINHEMO: lxb_html_tree_error_id_t = 12;
pub const LXB_HTML_RULES_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tree_error_id_t = 11;
pub const LXB_HTML_RULES_ERROR_DOTOINHEMO: lxb_html_tree_error_id_t = 10;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHEMO: lxb_html_tree_error_id_t = 9;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHEMO: lxb_html_tree_error_id_t = 8;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHTMO: lxb_html_tree_error_id_t = 7;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHTMO: lxb_html_tree_error_id_t = 6;
pub const LXB_HTML_RULES_ERROR_BADOTOININMO: lxb_html_tree_error_id_t = 5;
pub const LXB_HTML_RULES_ERROR_UNTOININMO: lxb_html_tree_error_id_t = 4;
pub const LXB_HTML_RULES_ERROR_UNCHTO: lxb_html_tree_error_id_t = 3;
pub const LXB_HTML_RULES_ERROR_NUCH: lxb_html_tree_error_id_t = 2;
pub const LXB_HTML_RULES_ERROR_UNCLTO: lxb_html_tree_error_id_t = 1;
pub const LXB_HTML_RULES_ERROR_UNTO: lxb_html_tree_error_id_t = 0;
pub type lxb_html_tree_insertion_position_t = ::core::ffi::c_uint;
pub const LXB_HTML_TREE_INSERTION_POSITION_BEFORE: lxb_html_tree_insertion_position_t = 1;
pub const LXB_HTML_TREE_INSERTION_POSITION_CHILD: lxb_html_tree_insertion_position_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_template_insertion_t {
    pub mode: lxb_html_tree_insertion_mode_f,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_state_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut state: lxb_html_tokenizer_state_f,
) {
    (*tkz).state = state;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_tmp_tag_id_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut tag_id: lxb_tag_id_t,
) {
    (*tkz).tmp_tag_id = tag_id;
}
#[inline]
unsafe extern "C" fn lxb_html_tag_is_void(mut tag_id: lxb_tag_id_t) -> bool {
    match tag_id {
        18 | 23 | 32 | 40 | 55 | 100 | 105 | 106 | 115 | 124 | 168 | 190 | 196 => {
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
#[inline]
unsafe extern "C" fn lxb_html_tree_node_is(
    mut node: *const lxb_dom_node_t,
    mut tag_id: lxb_tag_id_t,
) -> bool {
    return (*node).local_name == tag_id
        && (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_current_node(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    if (*(*tree).open_elements).length == 0 as size_t {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    return *(*(*tree).open_elements)
        .list
        .offset((*(*tree).open_elements).length.wrapping_sub(1 as size_t) as isize)
        as *mut lxb_dom_node_t;
}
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
unsafe extern "C" fn lxb_html_tree_insert_node(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut ipos: lxb_html_tree_insertion_position_t,
) {
    if ipos as ::core::ffi::c_uint
        == LXB_HTML_TREE_INSERTION_POSITION_BEFORE as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_dom_node_insert_before_wo_events(to, node);
        return;
    }
    lxb_dom_node_insert_child_wo_events(to, node);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_acknowledge_token_self_closing(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) {
    if php_zend_type_core::flags_are_clear((*token).type_0 as ::core::ffi::c_int, LXB_HTML_TOKEN_TYPE_CLOSE_SELF as ::core::ffi::c_int)
    {
        return;
    }
    let mut is_void: bool = lxb_html_tag_is_void((*token).tag_id);
    if !is_void {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_NOVOHTELSTTAWITRSO);
    }
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_push(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_status_t {
    return lexbor_array_push((*tree).open_elements, node as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_pop(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_pop((*tree).open_elements) as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_active_formatting_push_marker(
    mut tree: *mut lxb_html_tree_t,
) -> lxb_status_t {
    return lexbor_array_push(
        (*tree).active_formatting,
        lxb_html_tree_active_formatting_marker() as *mut ::core::ffi::c_void,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_template_insertion_push(
    mut tree: *mut lxb_html_tree_t,
    mut mode: lxb_html_tree_insertion_mode_f,
) -> lxb_status_t {
    let mut tmp_ins: *mut lxb_html_tree_template_insertion_t = ::core::ptr::null_mut::<
        lxb_html_tree_template_insertion_t,
    >();
    tmp_ins = lexbor_array_obj_push((*tree).template_insertion_modes)
        as *mut lxb_html_tree_template_insertion_t;
    if php_zend_type_core::ptr_is_absent(tmp_ins.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*tmp_ins).mode = mode;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_template_insertion_pop(
    mut tree: *mut lxb_html_tree_t,
) -> lxb_html_tree_insertion_mode_f {
    let mut tmp_ins: *mut lxb_html_tree_template_insertion_t = ::core::ptr::null_mut::<
        lxb_html_tree_template_insertion_t,
    >();
    tmp_ins = lexbor_array_obj_pop((*tree).template_insertion_modes)
        as *mut lxb_html_tree_template_insertion_t;
    if php_zend_type_core::ptr_is_absent(tmp_ins.is_null()) {
        return None;
    }
    return (*tmp_ins).mode;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    if php_zend_type_core::flags_any_set((*token).type_0 as ::core::ffi::c_int, LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int)
    {
        return lxb_html_tree_insertion_mode_in_head_closed(tree, token);
    }
    return lxb_html_tree_insertion_mode_in_head_open(tree, token);
}
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_open(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut current_block_58: u64;
    match (*token).tag_id {
        4 => {
            let mut comment: *mut lxb_dom_comment_t = ::core::ptr::null_mut::<
                lxb_dom_comment_t,
            >();
            comment = lxb_html_tree_insert_comment(
                tree,
                token,
                ::core::ptr::null_mut::<lxb_dom_node_t>(),
            );
            if php_zend_type_core::ptr_is_absent(comment.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            current_block_58 = 12556861819962772176;
        }
        5 => {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_DOTOINHEMO);
            current_block_58 = 12556861819962772176;
        }
        101 => return lxb_html_tree_insertion_mode_in_body(tree, token),
        23 | 24 | 27 | 115 => {
            let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
                lxb_html_element_t,
            >();
            element = lxb_html_tree_insert_html_element(tree, token);
            if php_zend_type_core::ptr_is_absent(element.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            lxb_html_tree_open_elements_pop(tree);
            lxb_html_tree_acknowledge_token_self_closing(tree, token);
            current_block_58 = 12556861819962772176;
        }
        124 => {
            let mut element_0: *mut lxb_html_element_t = ::core::ptr::null_mut::<
                lxb_html_element_t,
            >();
            element_0 = lxb_html_tree_insert_html_element(tree, token);
            if php_zend_type_core::ptr_is_absent(element_0.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            lxb_html_tree_open_elements_pop(tree);
            lxb_html_tree_acknowledge_token_self_closing(tree, token);
            current_block_58 = 12556861819962772176;
        }
        188 => {
            let mut element_1: *mut lxb_html_element_t = ::core::ptr::null_mut::<
                lxb_html_element_t,
            >();
            element_1 = lxb_html_tree_generic_rcdata_parsing(tree, token);
            if php_zend_type_core::ptr_is_absent(element_1.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            current_block_58 = 12556861819962772176;
        }
        139 => {
            let mut element_2: *mut lxb_html_element_t = ::core::ptr::null_mut::<
                lxb_html_element_t,
            >();
            if (*(*tree).document).dom_document.scripting {
                element_2 = lxb_html_tree_generic_rawtext_parsing(tree, token);
            } else {
                element_2 = lxb_html_tree_insert_html_element(tree, token);
                (*tree).mode = Some(
                    lxb_html_tree_insertion_mode_in_head_noscript
                        as unsafe extern "C" fn(
                            *mut lxb_html_tree_t,
                            *mut lxb_html_token_t,
                        ) -> bool,
                ) as lxb_html_tree_insertion_mode_f;
            }
            if php_zend_type_core::ptr_is_absent(element_2.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            current_block_58 = 12556861819962772176;
        }
        138 | 173 => {
            let mut element_3: *mut lxb_html_element_t = ::core::ptr::null_mut::<
                lxb_html_element_t,
            >();
            element_3 = lxb_html_tree_generic_rawtext_parsing(tree, token);
            if php_zend_type_core::ptr_is_absent(element_3.is_null()) {
                (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
            current_block_58 = 12556861819962772176;
        }
        161 => return lxb_html_tree_insertion_mode_in_head_script(tree, token),
        181 => return lxb_html_tree_insertion_mode_in_head_template(tree, token),
        97 => {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_HETOINHEMO);
            current_block_58 = 12556861819962772176;
        }
        2 => {
            let mut ws_token: lxb_html_token_t = lxb_html_token_t {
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
            (*tree).status = lxb_html_token_data_split_ws_begin(
                token,
                &raw mut ws_token,
            );
            if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return lxb_html_tree_process_abort(tree);
            }
            if ws_token.text_start != ws_token.text_end {
                (*tree).status = lxb_html_tree_insert_character(
                    tree,
                    &raw mut ws_token,
                    ::core::ptr::null_mut::<*mut lxb_dom_node_t>(),
                );
                if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                {
                    return lxb_html_tree_process_abort(tree);
                }
            }
            if (*token).text_start == (*token).text_end {
                return true_0 != 0;
            }
            current_block_58 = 4730799778037340031;
        }
        _ => {
            current_block_58 = 4730799778037340031;
        }
    }
    match current_block_58 {
        12556861819962772176 => {}
        _ => return lxb_html_tree_insertion_mode_in_head_anything_else(tree),
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    match (*token).tag_id {
        97 => {
            lxb_html_tree_open_elements_pop(tree);
            (*tree).mode = Some(
                lxb_html_tree_insertion_mode_after_head
                    as unsafe extern "C" fn(
                        *mut lxb_html_tree_t,
                        *mut lxb_html_token_t,
                    ) -> bool,
            ) as lxb_html_tree_insertion_mode_f;
        }
        31 | 101 | 32 => return lxb_html_tree_insertion_mode_in_head_anything_else(tree),
        181 => return lxb_html_tree_insertion_mode_in_head_template_closed(tree, token),
        _ => {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTOINHEMO);
        }
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_script(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut ap_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut ipos: lxb_html_tree_insertion_position_t = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    ap_node = lxb_html_tree_appropriate_place_inserting_node(
        tree,
        ::core::ptr::null_mut::<lxb_dom_node_t>(),
        &raw mut ipos,
    );
    if php_zend_type_core::ptr_is_absent(ap_node.is_null()) {
        (*tree).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_create_element_for_token(
        tree,
        token,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).status = lxb_html_tree_open_elements_push(
        tree,
        element as *mut lxb_dom_node_t,
    );
    if (*tree).status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_html_script_element_interface_destroy(
            element as *mut lxb_html_script_element_t,
        );
        return lxb_html_tree_process_abort(tree);
    }
    lxb_html_tree_insert_node(ap_node, element as *mut lxb_dom_node_t, ipos);
    lxb_html_tokenizer_tmp_tag_id_set((*tree).tkz_ref, (*token).tag_id);
    lxb_html_tokenizer_state_set(
        (*tree).tkz_ref,
        Some(
            lxb_html_tokenizer_state_script_data_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    );
    (*tree).original_mode = (*tree).mode;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_text
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_template(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).status = lxb_html_tree_active_formatting_push_marker(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_html_template_element_interface_destroy(
            element as *mut lxb_html_template_element_t,
        );
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_in_template
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    (*tree).status = lxb_html_tree_template_insertion_push(
        tree,
        Some(
            lxb_html_tree_insertion_mode_in_template
                as unsafe extern "C" fn(
                    *mut lxb_html_tree_t,
                    *mut lxb_html_token_t,
                ) -> bool,
        ),
    );
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_html_template_element_interface_destroy(
            element as *mut lxb_html_template_element_t,
        );
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_template_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut temp_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    temp_node = lxb_html_tree_open_elements_find_reverse(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_absent(temp_node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_TECLTOWIOPINHEMO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_all_implied_end_tags_thoroughly(
        tree,
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
    );
    temp_node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(
        temp_node,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
    ) as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_TEELISNOCUINHEMO);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    lxb_html_tree_active_formatting_up_to_last_marker(tree);
    lxb_html_tree_template_insertion_pop(tree);
    lxb_html_tree_reset_insertion_mode_appropriately(tree);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_head_anything_else(
    mut tree: *mut lxb_html_tree_t,
) -> bool {
    lxb_html_tree_open_elements_pop(tree);
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_after_head
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return false_0 != 0;
}
