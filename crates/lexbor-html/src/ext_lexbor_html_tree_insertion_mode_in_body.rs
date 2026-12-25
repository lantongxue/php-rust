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
pub struct lxb_dom_comment {
    pub _unused: [u8; 0],
}
extern "C" {
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_pop(array: *mut lexbor_array_t) -> *mut ::core::ffi::c_void;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_data_cmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
    fn lxb_html_token_make_text(
        token: *mut lxb_html_token_t,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_html_token_make_text_drop_null(
        token: *mut lxb_html_token_t,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_html_token_data_skip_one_newline_begin(
        token: *mut lxb_html_token_t,
    ) -> lxb_status_t;
    fn lxb_html_tag_is_category(
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        cat: lxb_html_tag_category_t,
    ) -> bool;
    fn lxb_html_tree_stop_parsing(tree: *mut lxb_html_tree_t) -> lxb_status_t;
    fn lxb_html_tree_process_abort(tree: *mut lxb_html_tree_t) -> bool;
    fn lxb_html_tree_parse_error(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        id: lxb_html_tree_error_id_t,
    );
    fn lxb_html_tree_insert_foreign_element(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        ns: lxb_ns_id_t,
        only_add_stack: bool,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_append_attributes(
        tree: *mut lxb_html_tree_t,
        element: *mut lxb_dom_element_t,
        token: *mut lxb_html_token_t,
        ns: lxb_ns_id_t,
    ) -> lxb_status_t;
    fn lxb_html_tree_insert_character_for_data(
        tree: *mut lxb_html_tree_t,
        str: *mut lexbor_str_t,
        ret_node: *mut *mut lxb_dom_node_t,
    ) -> lxb_status_t;
    fn lxb_html_tree_insert_comment(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        pos: *mut lxb_dom_node_t,
    ) -> *mut lxb_dom_comment_t;
    fn lxb_html_tree_node_delete_deep(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_tree_generic_rawtext_parsing(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_tree_generate_implied_end_tags(
        tree: *mut lxb_html_tree_t,
        ex_tag: lxb_tag_id_t,
        ex_ns: lxb_ns_id_t,
    );
    fn lxb_html_tree_element_in_scope(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        ct: lxb_html_tag_category_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_element_in_scope_by_node(
        tree: *mut lxb_html_tree_t,
        by_node: *mut lxb_dom_node_t,
        ct: lxb_html_tag_category_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_element_in_scope_h123456(
        tree: *mut lxb_html_tree_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_element_in_scope_option_optgroup(
        tree: *mut lxb_html_tree_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_check_scope_element(tree: *mut lxb_html_tree_t) -> bool;
    fn lxb_html_tree_close_p_element(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    );
    fn lxb_html_tree_adoption_agency_algorithm(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
        status: *mut lxb_status_t,
    ) -> bool;
    fn lxb_html_tree_adjust_attributes_mathml(
        tree: *mut lxb_html_tree_t,
        attr: *mut lxb_dom_attr_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_html_tree_adjust_attributes_svg(
        tree: *mut lxb_html_tree_t,
        attr: *mut lxb_dom_attr_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_html_tree_insertion_mode_in_head(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_table(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_template(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_after_body(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_frameset(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_remove_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_tree_open_elements_pop_until_tag_id(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        exclude: bool,
    );
    fn lxb_html_tree_open_elements_pop_until_h123456(tree: *mut lxb_html_tree_t);
    fn lxb_html_tree_open_elements_pop_until_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        exclude: bool,
    );
    fn lxb_html_tree_open_elements_find_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        return_pos: *mut size_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_find(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        return_index: *mut size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_open_elements_find_reverse(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        return_index: *mut size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_active_formatting_marker() -> *mut lxb_html_element_t;
    fn lxb_html_tree_active_formatting_up_to_last_marker(tree: *mut lxb_html_tree_t);
    fn lxb_html_tree_active_formatting_remove_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_tree_active_formatting_reconstruct_elements(
        tree: *mut lxb_html_tree_t,
    ) -> lxb_status_t;
    fn lxb_html_tree_active_formatting_between_last_marker(
        tree: *mut lxb_html_tree_t,
        tag_idx: lxb_tag_id_t,
        return_idx: *mut size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_active_formatting_push_with_check_dupl(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_dom_element_attr_is_exist(
        element: *mut lxb_dom_element_t,
        qualified_name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_html_option_maybe_clone_to_selectedcontent(
        option: *mut lxb_html_option_element_t,
    ) -> lxb_dom_exception_code_t;
    fn lxb_html_tokenizer_state_plaintext_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_html_tokenizer_state_rcdata_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    static lexbor_tokenizer_chars_map: [::core::ffi::c_uchar; 256];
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_head_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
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
pub type lxb_dom_comment_t = lxb_dom_comment;
pub type lxb_dom_exception_code_t = ::core::ffi::c_int;
pub const LXB_DOM_EXCEPTION__LAST_ENTRY: lxb_dom_exception_code_t = 37;
pub const LXB_DOM_EXCEPTION_OPT_OUT_ERR: lxb_dom_exception_code_t = 36;
pub const LXB_DOM_EXCEPTION_NOT_ALLOWED_ERR: lxb_dom_exception_code_t = 35;
pub const LXB_DOM_EXCEPTION_OPERATION_ERR: lxb_dom_exception_code_t = 34;
pub const LXB_DOM_EXCEPTION_VERSION_ERR: lxb_dom_exception_code_t = 33;
pub const LXB_DOM_EXCEPTION_READ_ONLY_ERR: lxb_dom_exception_code_t = 32;
pub const LXB_DOM_EXCEPTION_TRANSACTION_INACTIVE_ERR: lxb_dom_exception_code_t = 31;
pub const LXB_DOM_EXCEPTION_DATA_ERR: lxb_dom_exception_code_t = 30;
pub const LXB_DOM_EXCEPTION_CONSTRAINT_ERR: lxb_dom_exception_code_t = 29;
pub const LXB_DOM_EXCEPTION_UNKNOWN_ERR: lxb_dom_exception_code_t = 28;
pub const LXB_DOM_EXCEPTION_NOT_READABLE_ERR: lxb_dom_exception_code_t = 27;
pub const LXB_DOM_EXCEPTION_ENCODING_ERR: lxb_dom_exception_code_t = 26;
pub const LXB_DOM_EXCEPTION_DATA_CLONE_ERR: lxb_dom_exception_code_t = 25;
pub const LXB_DOM_EXCEPTION_INVALID_NODE_TYPE_ERR: lxb_dom_exception_code_t = 24;
pub const LXB_DOM_EXCEPTION_TIMEOUT_ERR: lxb_dom_exception_code_t = 23;
pub const LXB_DOM_EXCEPTION_QUOTA_EXCEEDED_ERR: lxb_dom_exception_code_t = 22;
pub const LXB_DOM_EXCEPTION_URL_MISMATCH_ERR: lxb_dom_exception_code_t = 21;
pub const LXB_DOM_EXCEPTION_ABORT_ERR: lxb_dom_exception_code_t = 20;
pub const LXB_DOM_EXCEPTION_NETWORK_ERR: lxb_dom_exception_code_t = 19;
pub const LXB_DOM_EXCEPTION_SECURITY_ERR: lxb_dom_exception_code_t = 18;
pub const LXB_DOM_EXCEPTION_TYPE_MISMATCH_ERR: lxb_dom_exception_code_t = 17;
pub const LXB_DOM_EXCEPTION_VALIDATION_ERR: lxb_dom_exception_code_t = 16;
pub const LXB_DOM_EXCEPTION_INVALID_ACCESS_ERR: lxb_dom_exception_code_t = 15;
pub const LXB_DOM_EXCEPTION_NAMESPACE_ERR: lxb_dom_exception_code_t = 14;
pub const LXB_DOM_EXCEPTION_INVALID_MODIFICATION_ERR: lxb_dom_exception_code_t = 13;
pub const LXB_DOM_EXCEPTION_SYNTAX_ERR: lxb_dom_exception_code_t = 12;
pub const LXB_DOM_EXCEPTION_INVALID_STATE_ERR: lxb_dom_exception_code_t = 11;
pub const LXB_DOM_EXCEPTION_INUSE_ATTRIBUTE_ERR: lxb_dom_exception_code_t = 10;
pub const LXB_DOM_EXCEPTION_NOT_SUPPORTED_ERR: lxb_dom_exception_code_t = 9;
pub const LXB_DOM_EXCEPTION_NOT_FOUND_ERR: lxb_dom_exception_code_t = 8;
pub const LXB_DOM_EXCEPTION_NO_MODIFICATION_ALLOWED_ERR: lxb_dom_exception_code_t = 7;
pub const LXB_DOM_EXCEPTION_NO_DATA_ALLOWED_ERR: lxb_dom_exception_code_t = 6;
pub const LXB_DOM_EXCEPTION_INVALID_CHARACTER_ERR: lxb_dom_exception_code_t = 5;
pub const LXB_DOM_EXCEPTION_WRONG_DOCUMENT_ERR: lxb_dom_exception_code_t = 4;
pub const LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR: lxb_dom_exception_code_t = 3;
pub const LXB_DOM_EXCEPTION_DOMSTRING_SIZE_ERR: lxb_dom_exception_code_t = 2;
pub const LXB_DOM_EXCEPTION_INDEX_SIZE_ERR: lxb_dom_exception_code_t = 1;
pub const LXB_DOM_EXCEPTION_ERR: lxb_dom_exception_code_t = 0;
pub const LXB_DOM_EXCEPTION_OK: lxb_dom_exception_code_t = -1;
pub type lxb_html_token_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_TYPE_DONE: lxb_html_token_type = 8;
pub const LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS: lxb_html_token_type = 4;
pub const LXB_HTML_TOKEN_TYPE_CLOSE_SELF: lxb_html_token_type = 2;
pub const LXB_HTML_TOKEN_TYPE_CLOSE: lxb_html_token_type = 1;
pub const LXB_HTML_TOKEN_TYPE_OPEN: lxb_html_token_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_option_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_option_element_t = lxb_html_option_element;
pub type lxb_html_tag_category_t = ::core::ffi::c_int;
pub type lxb_html_tag_category = ::core::ffi::c_uint;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_TABLE: lxb_html_tag_category = 64;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON: lxb_html_tag_category = 32;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM: lxb_html_tag_category = 16;
pub const LXB_HTML_TAG_CATEGORY_SCOPE: lxb_html_tag_category = 8;
pub const LXB_HTML_TAG_CATEGORY_FORMATTING: lxb_html_tag_category = 4;
pub const LXB_HTML_TAG_CATEGORY_SPECIAL: lxb_html_tag_category = 2;
pub const LXB_HTML_TAG_CATEGORY_ORDINARY: lxb_html_tag_category = 1;
pub const LXB_HTML_TAG_CATEGORY__UNDEF: lxb_html_tag_category = 0;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LEXBOR_STR_RES_MAP_CHAR_WHITESPACE: ::core::ffi::c_int = 0x2
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_array_get(
    mut array: *mut lexbor_array_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return *(*array).list.offset(idx as isize);
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}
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
unsafe extern "C" fn lxb_html_tree_is_fragment(mut tree: *mut lxb_html_tree_t) -> bool {
    return php_zend_type_core::ptr_is_present((*tree).fragment.is_null());
}
#[inline]
unsafe extern "C" fn lxb_html_tree_is_fragment_element(
    mut tree: *mut lxb_html_tree_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> bool {
    let mut fragment: *mut lxb_dom_node_t = (*tree).fragment;
    return lxb_html_tree_is_fragment(tree) as ::core::ffi::c_int != 0
        && (*fragment).local_name == tag_id && (*fragment).ns == ns;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_first(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_get((*tree).open_elements, 0 as size_t) as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_get(
    mut tree: *mut lxb_html_tree_t,
    mut idx: size_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_get((*tree).open_elements, idx) as *mut lxb_dom_node_t;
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
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_skip_new_line(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    (*tree).mode = (*tree).original_mode;
    if (*token).tag_id != LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t {
        return false_0 != 0;
    }
    (*tree).status = lxb_html_token_data_skip_one_newline_begin(token);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    if (*token).text_start == (*token).text_end {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_skip_new_line_textarea(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    (*tree).mode = (*tree).original_mode;
    if (*token).tag_id != LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t {
        return false_0 != 0;
    }
    (*tree).status = lxb_html_token_data_skip_one_newline_begin(token);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    if (*token).text_start == (*token).text_end {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_text(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    if php_zend_type_core::value_is_nonzero((*token).null_count) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_NUCH);
        (*tree).status = lxb_html_token_make_text_drop_null(
            token,
            &raw mut str,
            (*(*tree).document).dom_document.text,
        );
    } else {
        (*tree).status = lxb_html_token_make_text(
            token,
            &raw mut str,
            (*(*tree).document).dom_document.text,
        );
    }
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    if php_zend_type_core::value_is_zero(str.length) {
        lexbor_str_destroy(
            &raw mut str,
            (*(*tree).document).dom_document.text,
            false_0 != 0,
        );
        return true_0 != 0;
    }
    lxb_html_tree_insertion_mode_in_body_text_append(tree, &raw mut str);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_text_append(
    mut tree: *mut lxb_html_tree_t,
    mut str: *mut lexbor_str_t,
) -> lxb_status_t {
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return (*tree).status;
    }
    if (*tree).frameset_ok {
        let mut pos: *const lxb_char_t = (*str).data;
        let mut end: *const lxb_char_t = (*str).data.offset((*str).length as isize);
        while pos != end {
            if lexbor_tokenizer_chars_map[*pos as usize] as ::core::ffi::c_int
                != LEXBOR_STR_RES_MAP_CHAR_WHITESPACE
            {
                (*tree).frameset_ok = false_0 != 0;
                break;
            } else {
                pos = pos.offset(1);
            }
        }
    }
    (*tree).status = lxb_html_tree_insert_character_for_data(
        tree,
        str,
        ::core::ptr::null_mut::<*mut lxb_dom_node_t>(),
    );
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return (*tree).status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_comment(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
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
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_doctype(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_DOTOINBOMO);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_html(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut temp_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut html: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
    temp_node = lxb_html_tree_open_elements_find(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_present(temp_node.is_null()) {
        return true_0 != 0;
    }
    html = lxb_html_tree_open_elements_first(tree) as *mut lxb_dom_element_t;
    (*tree).status = lxb_html_tree_append_attributes(
        tree,
        html,
        token,
        (*html).node.ns as lxb_ns_id_t,
    );
    if (*tree).status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_blmnst(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    return lxb_html_tree_insertion_mode_in_head(tree, token);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_body(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut temp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut body: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
    node = lxb_html_tree_open_elements_get(tree, 1 as size_t);
    if php_zend_type_core::ptr_is_absent(node.is_null())
        || (*node).local_name != LXB_TAG_BODY as ::core::ffi::c_int as uintptr_t
    {
        return true_0 != 0;
    }
    temp = lxb_html_tree_open_elements_find_reverse(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_present(temp.is_null()) {
        return true_0 != 0;
    }
    (*tree).frameset_ok = false_0 != 0;
    body = node as *mut lxb_dom_element_t;
    (*tree).status = lxb_html_tree_append_attributes(
        tree,
        body,
        token,
        (*node).ns as lxb_ns_id_t,
    );
    if (*tree).status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_frameset(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
    node = lxb_html_tree_open_elements_get(tree, 1 as size_t);
    if php_zend_type_core::ptr_is_absent(node.is_null())
        || (*node).local_name != LXB_TAG_BODY as ::core::ffi::c_int as uintptr_t
    {
        return true_0 != 0;
    }
    if (*tree).frameset_ok as ::core::ffi::c_int == false_0 {
        return true_0 != 0;
    }
    lxb_html_tree_node_delete_deep(tree, node);
    node = lxb_html_tree_open_elements_get(tree, 0 as size_t);
    lxb_html_tree_open_elements_pop_until_node(tree, node, false_0 != 0);
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_in_frameset
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_eof(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    if lexbor_array_obj_length((*tree).template_insertion_modes) != 0 as size_t {
        return lxb_html_tree_insertion_mode_in_template(tree, token);
    }
    let mut it_is: bool = lxb_html_tree_check_scope_element(tree);
    if it_is as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_BAENOPELISWR);
    }
    (*tree).status = lxb_html_tree_stop_parsing(tree);
    if (*tree).status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_body_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut body_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    body_node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_BODY as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(body_node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_NOBOELINSC);
        return true_0 != 0;
    }
    let mut it_is: bool = lxb_html_tree_check_scope_element(tree);
    if it_is as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_OPELISWR);
    }
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_after_body
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_html_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut body_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    body_node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_BODY as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(body_node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_NOBOELINSC);
        return true_0 != 0;
    }
    let mut it_is: bool = lxb_html_tree_check_scope_element(tree);
    if it_is as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_OPELISWR);
    }
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_after_body
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_abcdfhmnopsu(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut body_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    body_node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(body_node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_h123456(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    node = lxb_html_tree_current_node(tree);
    match (*node).local_name {
        91 | 92 | 93 | 94 | 95 | 96 => {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
            lxb_html_tree_open_elements_pop(tree);
        }
        _ => {}
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_pre_listing(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).original_mode = (*tree).mode;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_in_body_skip_new_line
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_form(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut temp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    temp = lxb_html_tree_open_elements_find_reverse(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_present((*tree).form.is_null()) && php_zend_type_core::ptr_is_absent(temp.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
        return true_0 != 0;
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    if php_zend_type_core::ptr_is_absent(temp.is_null()) {
        (*tree).form = element as *mut lxb_html_form_element_t;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_li(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is_special: bool = false;
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    let mut idx: size_t = (*(*tree).open_elements).length;
    (*tree).frameset_ok = false_0 != 0;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        if lxb_html_tree_node_is(
            node,
            LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
        ) {
            lxb_html_tree_generate_implied_end_tags(
                tree,
                LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            );
            node = lxb_html_tree_current_node(tree);
            if lxb_html_tree_node_is(
                node,
                LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
            ) as ::core::ffi::c_int == false_0
            {
                lxb_html_tree_parse_error(
                    tree,
                    token,
                    LXB_HTML_RULES_ERROR_UNELINOPELST,
                );
            }
            lxb_html_tree_open_elements_pop_until_tag_id(
                tree,
                LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
                true_0 != 0,
            );
            break;
        } else {
            is_special = lxb_html_tag_is_category(
                (*node).local_name as lxb_tag_id_t,
                (*node).ns as lxb_ns_id_t,
                LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int
                    as lxb_html_tag_category_t,
            );
            if is_special as ::core::ffi::c_int != 0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_ADDRESS as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_DIV as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
            {
                break;
            }
        }
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_dd_dt(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is_special: bool = false;
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    let mut idx: size_t = (*(*tree).open_elements).length;
    (*tree).frameset_ok = false_0 != 0;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        if lxb_html_tree_node_is(
            node,
            LXB_TAG_DD as ::core::ffi::c_int as lxb_tag_id_t,
        ) {
            lxb_html_tree_generate_implied_end_tags(
                tree,
                LXB_TAG_DD as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            );
            node = lxb_html_tree_current_node(tree);
            if lxb_html_tree_node_is(
                node,
                LXB_TAG_DD as ::core::ffi::c_int as lxb_tag_id_t,
            ) as ::core::ffi::c_int == false_0
            {
                lxb_html_tree_parse_error(
                    tree,
                    token,
                    LXB_HTML_RULES_ERROR_UNELINOPELST,
                );
            }
            lxb_html_tree_open_elements_pop_until_tag_id(
                tree,
                LXB_TAG_DD as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
                true_0 != 0,
            );
            break;
        } else if lxb_html_tree_node_is(
            node,
            LXB_TAG_DT as ::core::ffi::c_int as lxb_tag_id_t,
        ) {
            lxb_html_tree_generate_implied_end_tags(
                tree,
                LXB_TAG_DT as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            );
            node = lxb_html_tree_current_node(tree);
            if lxb_html_tree_node_is(
                node,
                LXB_TAG_DT as ::core::ffi::c_int as lxb_tag_id_t,
            ) as ::core::ffi::c_int == false_0
            {
                lxb_html_tree_parse_error(
                    tree,
                    token,
                    LXB_HTML_RULES_ERROR_UNELINOPELST,
                );
            }
            lxb_html_tree_open_elements_pop_until_tag_id(
                tree,
                LXB_TAG_DT as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
                true_0 != 0,
            );
            break;
        } else {
            is_special = lxb_html_tag_is_category(
                (*node).local_name as lxb_tag_id_t,
                (*node).ns as lxb_ns_id_t,
                LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int
                    as lxb_html_tag_category_t,
            );
            if is_special as ::core::ffi::c_int != 0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_ADDRESS as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_DIV as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
                && lxb_html_tree_node_is(
                    node,
                    LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
                ) as ::core::ffi::c_int == false_0
            {
                break;
            }
        }
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_plaintext(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    lxb_html_tokenizer_state_set(
        (*tree).tkz_ref,
        Some(
            lxb_html_tokenizer_state_plaintext_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    );
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_button(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_BUTTON as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
        lxb_html_tree_open_elements_pop_until_tag_id(
            tree,
            LXB_TAG_BUTTON as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            true_0 != 0,
        );
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_abcdfhlmnopsu_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, (*token).tag_id) as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_form_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut current: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_open_elements_find_reverse(
        tree,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        node = (*tree).form as *mut lxb_dom_node_t;
        (*tree).form = ::core::ptr::null_mut::<lxb_html_form_element_t>();
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
            return true_0 != 0;
        }
        node = lxb_html_tree_element_in_scope_by_node(
            tree,
            node,
            LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
        );
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
            return true_0 != 0;
        }
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
        current = lxb_html_tree_current_node(tree);
        if current != node {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
        }
        lxb_html_tree_open_elements_remove_by_node(tree, node);
        return true_0 != 0;
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_FORM as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, LXB_TAG_FORM as ::core::ffi::c_int as lxb_tag_id_t)
        as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        LXB_TAG_FORM as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_p_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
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
        let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
            lxb_html_element_t,
        >();
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        fake_token.tag_id = LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t;
        element = lxb_html_tree_insert_html_element(tree, &raw mut fake_token);
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
            return lxb_html_tree_process_abort(tree);
        }
    }
    lxb_html_tree_close_p_element(tree, token);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_li_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t)
        as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_dd_dt_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, (*token).tag_id) as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_h123456_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope_h123456(tree);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, (*token).tag_id) as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_h123456(tree);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_a(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_active_formatting_between_last_marker(
        tree,
        (*token).tag_id,
        ::core::ptr::null_mut::<size_t>(),
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINACFOST);
        lxb_html_tree_adoption_agency_algorithm(tree, token, &raw mut (*tree).status);
        if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_html_tree_process_abort(tree);
        }
        lxb_html_tree_active_formatting_remove_by_node(tree, node);
        lxb_html_tree_open_elements_remove_by_node(tree, node);
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    node = element as *mut lxb_dom_node_t;
    lxb_html_tree_active_formatting_push_with_check_dupl(tree, node);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_bcefistu(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    node = element as *mut lxb_dom_node_t;
    lxb_html_tree_active_formatting_push_with_check_dupl(tree, node);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_nobr(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_NOBR as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINSC);
        lxb_html_tree_adoption_agency_algorithm(tree, token, &raw mut (*tree).status);
        if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_html_tree_process_abort(tree);
        }
        (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
        if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_html_tree_process_abort(tree);
        }
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    node = element as *mut lxb_dom_node_t;
    lxb_html_tree_active_formatting_push_with_check_dupl(tree, node);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_abcefinstu_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    lxb_html_tree_adoption_agency_algorithm(tree, token, &raw mut (*tree).status);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_amo(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).status = lxb_html_tree_active_formatting_push_marker(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_amo_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_html_tree_element_in_scope(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
        return true_0 != 0;
    }
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
    );
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, (*token).tag_id) as ::core::ffi::c_int == false_0 {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
    lxb_html_tree_active_formatting_up_to_last_marker(tree);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_table(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    if (*((*tree).document as *mut lxb_dom_document_t)).compat_mode
        as ::core::ffi::c_uint
        != LXB_DOM_DOCUMENT_CMODE_QUIRKS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = lxb_html_tree_element_in_scope(
            tree,
            LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
                as lxb_html_tag_category_t,
        );
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            lxb_html_tree_close_p_element(tree, token);
        }
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_in_table
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_abeikw(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    lxb_html_tree_open_elements_pop(tree);
    lxb_html_tree_acknowledge_token_self_closing(tree, token);
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_br_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    (*token).type_0
        ^= (*token).type_0 as ::core::ffi::c_int
            & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int;
    (*token).attr_first = ::core::ptr::null_mut::<lxb_html_token_attr_t>();
    (*token).attr_last = ::core::ptr::null_mut::<lxb_html_token_attr_t>();
    return lxb_html_tree_insertion_mode_in_body_abeikw(tree, token);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_option_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is: bool = false;
    let mut index: size_t = 0;
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut option: *mut lxb_html_option_element_t = ::core::ptr::null_mut::<
        lxb_html_option_element_t,
    >();
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    node = lxb_html_tree_open_elements_find_reverse(
        tree,
        LXB_TAG_OPTION as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        &raw mut index,
    );
    lxb_html_tree_insertion_mode_in_body_anything_else_closed(tree, token);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        is = lxb_html_tree_open_elements_find_by_node(tree, node, &raw mut index);
        if !is {
            option = node as *mut lxb_html_option_element_t;
            code = lxb_html_option_maybe_clone_to_selectedcontent(option);
            if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
                (*tree).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                return lxb_html_tree_process_abort(tree);
            }
        }
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_input(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is: bool = false;
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    is = lxb_html_tree_is_fragment_element(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    if is {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_FRPASEINCOPAIN);
        return true_0 != 0;
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_SEINSC);
        lxb_html_tree_open_elements_pop_until_node(tree, node, true_0 != 0);
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    lxb_html_tree_open_elements_pop(tree);
    lxb_html_tree_acknowledge_token_self_closing(tree, token);
    attr = lxb_dom_element_attr_is_exist(
        element as *mut lxb_dom_element_t,
        b"type\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        4 as size_t,
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) || (*(*attr).value).length != 6 as size_t
            || lexbor_str_data_cmp(
                (*(*attr).value).data,
                b"hidden\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            ) as ::core::ffi::c_int == false_0
        {
            (*tree).frameset_ok = false_0 != 0;
        }
    } else {
        (*tree).frameset_ok = false_0 != 0;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_pst(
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
    lxb_html_tree_open_elements_pop(tree);
    lxb_html_tree_acknowledge_token_self_closing(tree, token);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_hr(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
        node = lxb_html_tree_element_in_scope_option_optgroup(tree);
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_HRPASEOPOPINSC);
        }
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    lxb_html_tree_open_elements_pop(tree);
    lxb_html_tree_acknowledge_token_self_closing(tree, token);
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_image(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
    (*token).tag_id = LXB_TAG_IMG as ::core::ffi::c_int as lxb_tag_id_t;
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_textarea(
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
    lxb_html_tokenizer_tmp_tag_id_set(
        (*tree).tkz_ref,
        LXB_TAG_TEXTAREA as ::core::ffi::c_int as lxb_tag_id_t,
    );
    lxb_html_tokenizer_state_set(
        (*tree).tkz_ref,
        Some(
            lxb_html_tokenizer_state_rcdata_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    );
    (*tree).frameset_ok = false_0 != 0;
    (*tree).original_mode = (*tree).mode;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_in_body_skip_new_line_textarea
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_xmp(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_close_p_element(tree, token);
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    element = lxb_html_tree_generic_rawtext_parsing(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_iframe(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).frameset_ok = false_0 != 0;
    element = lxb_html_tree_generic_rawtext_parsing(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_noembed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    element = lxb_html_tree_generic_rawtext_parsing(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_select(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is: bool = false;
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    is = lxb_html_tree_is_fragment_element(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    if is {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_FRPASEINCOPASE);
        return true_0 != 0;
    }
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_SEINSC);
        lxb_html_tree_open_elements_pop_until_node(tree, node, true_0 != 0);
        return true_0 != 0;
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).frameset_ok = false_0 != 0;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_option(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG_OPTGROUP as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        );
        node = lxb_html_tree_element_in_scope(
            tree,
            LXB_TAG_OPTION as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
        );
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_OPPAOPINSC);
        }
    } else {
        node = lxb_html_tree_current_node(tree);
        if lxb_html_tree_node_is(
            node,
            LXB_TAG_OPTION as ::core::ffi::c_int as lxb_tag_id_t,
        ) {
            lxb_html_tree_open_elements_pop(tree);
        }
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_optgroup(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
        node = lxb_html_tree_element_in_scope_option_optgroup(tree);
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_OPPAOPOPINSC);
        }
    } else {
        node = lxb_html_tree_current_node(tree);
        if lxb_html_tree_node_is(
            node,
            LXB_TAG_OPTION as ::core::ffi::c_int as lxb_tag_id_t,
        ) {
            lxb_html_tree_open_elements_pop(tree);
        }
    }
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_rbrtc(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_RUBY as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
    }
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, LXB_TAG_RUBY as ::core::ffi::c_int as lxb_tag_id_t)
        as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_MIELINOPELST);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_rprt(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    node = lxb_html_tree_element_in_scope(
        tree,
        LXB_TAG_RUBY as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
    );
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        lxb_html_tree_generate_implied_end_tags(
            tree,
            LXB_TAG_RTC as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        );
    }
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, LXB_TAG_RTC as ::core::ffi::c_int as lxb_tag_id_t)
        as ::core::ffi::c_int == false_0
        || lxb_html_tree_node_is(
            node,
            LXB_TAG_RUBY as ::core::ffi::c_int as lxb_tag_id_t,
        ) as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_MIELINOPELST);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_math(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).before_append_attr = Some(
        lxb_html_tree_adjust_attributes_mathml
            as unsafe extern "C" fn(
                *mut lxb_html_tree_t,
                *mut lxb_dom_attr_t,
                *mut ::core::ffi::c_void,
            ) -> lxb_status_t,
    ) as lxb_html_tree_append_attr_f;
    element = lxb_html_tree_insert_foreign_element(
        tree,
        token,
        LXB_NS_MATH as ::core::ffi::c_int as lxb_ns_id_t,
        false_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).before_append_attr = None;
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).before_append_attr = None;
    if php_zend_type_core::flags_any_set((*token).type_0 as ::core::ffi::c_int, LXB_HTML_TOKEN_TYPE_CLOSE_SELF as ::core::ffi::c_int)
    {
        lxb_html_tree_open_elements_pop(tree);
        lxb_html_tree_acknowledge_token_self_closing(tree, token);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_svg(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).before_append_attr = Some(
        lxb_html_tree_adjust_attributes_svg
            as unsafe extern "C" fn(
                *mut lxb_html_tree_t,
                *mut lxb_dom_attr_t,
                *mut ::core::ffi::c_void,
            ) -> lxb_status_t,
    ) as lxb_html_tree_append_attr_f;
    element = lxb_html_tree_insert_foreign_element(
        tree,
        token,
        LXB_NS_SVG as ::core::ffi::c_int as lxb_ns_id_t,
        false_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).before_append_attr = None;
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    (*tree).before_append_attr = None;
    if php_zend_type_core::flags_any_set((*token).type_0 as ::core::ffi::c_int, LXB_HTML_TOKEN_TYPE_CLOSE_SELF as ::core::ffi::c_int)
    {
        lxb_html_tree_open_elements_pop(tree);
        lxb_html_tree_acknowledge_token_self_closing(tree, token);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_cfht(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNTO);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_anything_else(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    (*tree).status = lxb_html_tree_active_formatting_reconstruct_elements(tree);
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_tree_process_abort(tree);
    }
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_noscript(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    if (*(*tree).document).dom_document.scripting as ::core::ffi::c_int == false_0 {
        return lxb_html_tree_insertion_mode_in_body_anything_else(tree, token);
    }
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    element = lxb_html_tree_generic_rawtext_parsing(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*tree).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return lxb_html_tree_process_abort(tree);
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body_anything_else_closed(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut is: bool = false;
    let mut list: *mut *mut lxb_dom_node_t = (*(*tree).open_elements).list
        as *mut *mut lxb_dom_node_t;
    let mut len: size_t = (*(*tree).open_elements).length;
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        if lxb_html_tree_node_is(*list.offset(len as isize), (*token).tag_id) {
            lxb_html_tree_generate_implied_end_tags(
                tree,
                (*token).tag_id,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            );
            if *list.offset(len as isize) != lxb_html_tree_current_node(tree) {
                lxb_html_tree_parse_error(
                    tree,
                    token,
                    LXB_HTML_RULES_ERROR_UNELINOPELST,
                );
            }
            lxb_html_tree_open_elements_pop_until_node(
                tree,
                *list.offset(len as isize),
                true_0 != 0,
            );
            return true_0 != 0;
        }
        is = lxb_html_tag_is_category(
            (**list.offset(len as isize)).local_name as lxb_tag_id_t,
            (**list.offset(len as isize)).ns as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int
                as lxb_html_tag_category_t,
        );
        if is {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNCLTO);
            return true_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insertion_mode_in_body(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    if php_zend_type_core::flags_any_set((*token).type_0 as ::core::ffi::c_int, LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int)
    {
        match (*token).tag_id {
            181 => return lxb_html_tree_insertion_mode_in_body_blmnst(tree, token),
            31 => return lxb_html_tree_insertion_mode_in_body_body_closed(tree, token),
            101 => return lxb_html_tree_insertion_mode_in_body_html_closed(tree, token),
            9 | 19 | 20 | 30 | 33 | 36 | 47 | 49 | 50 | 51 | 52 | 81 | 82 | 83 | 85 | 98
            | 99 | 116 | 117 | 123 | 134 | 141 | 150 | 162 | 163 | 164 | 175 | 193 => {
                return lxb_html_tree_insertion_mode_in_body_abcdfhlmnopsu_closed(
                    tree,
                    token,
                );
            }
            87 => return lxb_html_tree_insertion_mode_in_body_form_closed(tree, token),
            145 => return lxb_html_tree_insertion_mode_in_body_p_closed(tree, token),
            113 => return lxb_html_tree_insertion_mode_in_body_li_closed(tree, token),
            44 | 53 => {
                return lxb_html_tree_insertion_mode_in_body_dd_dt_closed(tree, token);
            }
            91 | 92 | 93 | 94 | 95 | 96 => {
                return lxb_html_tree_insertion_mode_in_body_h123456_closed(tree, token);
            }
            6 | 22 | 28 | 39 | 54 | 84 | 102 | 136 | 159 | 167 | 171 | 172 | 191
            | 192 => {
                return lxb_html_tree_insertion_mode_in_body_abcefinstu_closed(
                    tree,
                    token,
                );
            }
            17 | 121 | 140 => {
                return lxb_html_tree_insertion_mode_in_body_amo_closed(tree, token);
            }
            32 => return lxb_html_tree_insertion_mode_in_body_br_closed(tree, token),
            143 => return lxb_html_tree_insertion_mode_in_body_option_closed(tree, token),
            _ => {
                return lxb_html_tree_insertion_mode_in_body_anything_else_closed(
                    tree,
                    token,
                );
            }
        }
    }
    match (*token).tag_id {
        2 => return lxb_html_tree_insertion_mode_in_body_text(tree, token),
        4 => return lxb_html_tree_insertion_mode_in_body_comment(tree, token),
        5 => return lxb_html_tree_insertion_mode_in_body_doctype(tree, token),
        101 => return lxb_html_tree_insertion_mode_in_body_html(tree, token),
        23 | 24 | 27 | 115 | 124 | 138 | 161 | 173 | 181 | 188 => {
            return lxb_html_tree_insertion_mode_in_body_blmnst(tree, token);
        }
        31 => return lxb_html_tree_insertion_mode_in_body_body(tree, token),
        89 => return lxb_html_tree_insertion_mode_in_body_frameset(tree, token),
        1 => return lxb_html_tree_insertion_mode_in_body_eof(tree, token),
        9 | 19 | 20 | 30 | 36 | 47 | 49 | 50 | 51 | 52 | 81 | 82 | 83 | 85 | 98 | 99
        | 117 | 123 | 134 | 141 | 145 | 162 | 163 | 175 | 193 => {
            return lxb_html_tree_insertion_mode_in_body_abcdfhmnopsu(tree, token);
        }
        91 | 92 | 93 | 94 | 95 | 96 => {
            return lxb_html_tree_insertion_mode_in_body_h123456(tree, token);
        }
        150 | 116 => return lxb_html_tree_insertion_mode_in_body_pre_listing(tree, token),
        87 => return lxb_html_tree_insertion_mode_in_body_form(tree, token),
        113 => return lxb_html_tree_insertion_mode_in_body_li(tree, token),
        44 | 53 => return lxb_html_tree_insertion_mode_in_body_dd_dt(tree, token),
        149 => return lxb_html_tree_insertion_mode_in_body_plaintext(tree, token),
        33 => return lxb_html_tree_insertion_mode_in_body_button(tree, token),
        6 => return lxb_html_tree_insertion_mode_in_body_a(tree, token),
        22 | 28 | 39 | 54 | 84 | 102 | 159 | 167 | 171 | 172 | 191 | 192 => {
            return lxb_html_tree_insertion_mode_in_body_bcefistu(tree, token);
        }
        136 => return lxb_html_tree_insertion_mode_in_body_nobr(tree, token),
        17 | 121 | 140 => return lxb_html_tree_insertion_mode_in_body_amo(tree, token),
        178 => return lxb_html_tree_insertion_mode_in_body_table(tree, token),
        18 | 32 | 55 | 105 | 110 | 196 => {
            return lxb_html_tree_insertion_mode_in_body_abeikw(tree, token);
        }
        106 => return lxb_html_tree_insertion_mode_in_body_input(tree, token),
        146 | 168 | 190 => return lxb_html_tree_insertion_mode_in_body_pst(tree, token),
        100 => return lxb_html_tree_insertion_mode_in_body_hr(tree, token),
        104 => return lxb_html_tree_insertion_mode_in_body_image(tree, token),
        182 => return lxb_html_tree_insertion_mode_in_body_textarea(tree, token),
        197 => return lxb_html_tree_insertion_mode_in_body_xmp(tree, token),
        103 => return lxb_html_tree_insertion_mode_in_body_iframe(tree, token),
        137 => return lxb_html_tree_insertion_mode_in_body_noembed(tree, token),
        139 => return lxb_html_tree_insertion_mode_in_body_noscript(tree, token),
        164 => return lxb_html_tree_insertion_mode_in_body_select(tree, token),
        143 => return lxb_html_tree_insertion_mode_in_body_option(tree, token),
        142 => return lxb_html_tree_insertion_mode_in_body_optgroup(tree, token),
        154 | 157 => return lxb_html_tree_insertion_mode_in_body_rbrtc(tree, token),
        155 | 156 => return lxb_html_tree_insertion_mode_in_body_rprt(tree, token),
        122 => return lxb_html_tree_insertion_mode_in_body_math(tree, token),
        177 => return lxb_html_tree_insertion_mode_in_body_svg(tree, token),
        35 | 40 | 41 | 88 | 97 | 179 | 180 | 184 | 185 | 186 | 189 => {
            return lxb_html_tree_insertion_mode_in_body_cfht(tree, token);
        }
        _ => return lxb_html_tree_insertion_mode_in_body_anything_else(tree, token),
    };
}
