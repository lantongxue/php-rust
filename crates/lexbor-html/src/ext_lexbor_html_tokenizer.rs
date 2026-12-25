#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct lxb_dom_element {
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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_create() -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lexbor_dobject_create() -> *mut lexbor_dobject_t;
    fn lexbor_dobject_init(
        dobject: *mut lexbor_dobject_t,
        chunk_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_dobject_clean(dobject: *mut lexbor_dobject_t);
    fn lexbor_dobject_destroy(
        dobject: *mut lexbor_dobject_t,
        destroy_self: bool,
    ) -> *mut lexbor_dobject_t;
    fn lexbor_mraw_create() -> *mut lexbor_mraw_t;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_clean(mraw: *mut lexbor_mraw_t);
    fn lexbor_mraw_destroy(
        mraw: *mut lexbor_mraw_t,
        destroy_self: bool,
    ) -> *mut lexbor_mraw_t;
    fn lexbor_hash_create() -> *mut lexbor_hash_t;
    fn lexbor_hash_init(
        hash: *mut lexbor_hash_t,
        table_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_hash_destroy(
        hash: *mut lexbor_hash_t,
        destroy_obj: bool,
    ) -> *mut lexbor_hash_t;
    fn lxb_html_token_attr_destroy(
        attr: *mut lxb_html_token_attr_t,
        dobj: *mut lexbor_dobject_t,
    ) -> *mut lxb_html_token_attr_t;
    fn lxb_html_token_create(dobj: *mut lexbor_dobject_t) -> *mut lxb_html_token_t;
    fn lxb_html_token_attr_remove(
        token: *mut lxb_html_token_t,
        attr: *mut lxb_html_token_attr_t,
    );
    fn lxb_html_tokenizer_error_add(
        parse_errors: *mut lexbor_array_obj_t,
        pos: *const lxb_char_t,
        id: lxb_html_tokenizer_error_id_t,
    ) -> *mut lxb_html_tokenizer_error_t;
    fn lxb_html_tokenizer_state_data_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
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
    fn lxb_html_tokenizer_state_rawtext_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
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
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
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
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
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
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_1 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_1 = 7;
pub const LXB_NS_XML: C2RustUnnamed_1 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_1 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_1 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_1 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_1 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_1 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_1 = 0;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_2 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_2 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_2 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_2 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_2 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_2 = 193;
pub const LXB_TAG_U: C2RustUnnamed_2 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_2 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_2 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_2 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_2 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_2 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_2 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_2 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_2 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_2 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_2 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_2 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_2 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_2 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_2 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_2 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_2 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_2 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_2 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_2 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_2 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_2 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_2 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_2 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_2 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_2 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_2 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_2 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_2 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_2 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_2 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_2 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_2 = 160;
pub const LXB_TAG_S: C2RustUnnamed_2 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_2 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_2 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_2 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_2 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_2 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_2 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_2 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_2 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_2 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_2 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_2 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_2 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_2 = 146;
pub const LXB_TAG_P: C2RustUnnamed_2 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_2 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_2 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_2 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_2 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_2 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_2 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_2 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_2 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_2 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_2 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_2 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_2 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_2 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_2 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_2 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_2 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_2 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_2 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_2 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_2 = 125;
pub const LXB_TAG_META: C2RustUnnamed_2 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_2 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_2 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_2 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_2 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_2 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_2 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_2 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_2 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_2 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_2 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_2 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_2 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_2 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_2 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_2 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_2 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_2 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_2 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_2 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_2 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_2 = 103;
pub const LXB_TAG_I: C2RustUnnamed_2 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_2 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_2 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_2 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_2 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_2 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_2 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_2 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_2 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_2 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_2 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_2 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_2 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_2 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_2 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_2 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_2 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_2 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_2 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_2 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_2 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_2 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_2 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_2 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_2 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_2 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_2 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_2 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_2 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_2 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_2 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_2 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_2 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_2 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_2 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_2 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_2 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_2 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_2 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_2 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_2 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_2 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_2 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_2 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_2 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_2 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_2 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_2 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_2 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_2 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_2 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_2 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_2 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_2 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_2 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_2 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_2 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_2 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_2 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_2 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_2 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_2 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_2 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_2 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_2 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_2 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_2 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_2 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_2 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_2 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_2 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_2 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_2 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_2 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_2 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_2 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_2 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_2 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_2 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_2 = 23;
pub const LXB_TAG_B: C2RustUnnamed_2 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_2 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_2 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_2 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_2 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_2 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_2 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_2 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_2 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_2 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_2 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_2 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_2 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_2 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_2 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_2 = 7;
pub const LXB_TAG_A: C2RustUnnamed_2 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_2 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_2 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_2 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_2 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_2 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_2 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_tag_data_t {
    pub entry: lexbor_hash_entry_t,
    pub tag_id: lxb_tag_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub type lxb_html_token_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_TYPE_DONE: lxb_html_token_type = 8;
pub const LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS: lxb_html_token_type = 4;
pub const LXB_HTML_TOKEN_TYPE_CLOSE_SELF: lxb_html_token_type = 2;
pub const LXB_HTML_TOKEN_TYPE_CLOSE: lxb_html_token_type = 1;
pub const LXB_HTML_TOKEN_TYPE_OPEN: lxb_html_token_type = 0;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE: C2RustUnnamed_3 = 16;
pub const LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT: C2RustUnnamed_3 = 8;
pub const LXB_HTML_TOKENIZER_OPT_UNDEF: C2RustUnnamed_3 = 0;
pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_ERROR_LAST_ENTRY: lxb_html_tokenizer_error_id_t = 49;
pub const LXB_HTML_TOKENIZER_ERROR_UNNACHRE: lxb_html_tokenizer_error_id_t = 48;
pub const LXB_HTML_TOKENIZER_ERROR_UNSOINTA: lxb_html_tokenizer_error_id_t = 47;
pub const LXB_HTML_TOKENIZER_ERROR_UNQUMAINOFTANA: lxb_html_tokenizer_error_id_t = 46;
pub const LXB_HTML_TOKENIZER_ERROR_UNNUCH: lxb_html_tokenizer_error_id_t = 45;
pub const LXB_HTML_TOKENIZER_ERROR_UNEQSIBEATNA: lxb_html_tokenizer_error_id_t = 44;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINUNATVA: lxb_html_tokenizer_error_id_t = 43;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINATNA: lxb_html_tokenizer_error_id_t = 42;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHAFDOSYID: lxb_html_tokenizer_error_id_t = 41;
pub const LXB_HTML_TOKENIZER_ERROR_SUININST: lxb_html_tokenizer_error_id_t = 40;
pub const LXB_HTML_TOKENIZER_ERROR_SUCHRE: lxb_html_tokenizer_error_id_t = 39;
pub const LXB_HTML_TOKENIZER_ERROR_NUCHRE: lxb_html_tokenizer_error_id_t = 38;
pub const LXB_HTML_TOKENIZER_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tokenizer_error_id_t = 37;
pub const LXB_HTML_TOKENIZER_ERROR_NOININST: lxb_html_tokenizer_error_id_t = 36;
pub const LXB_HTML_TOKENIZER_ERROR_NOCHRE: lxb_html_tokenizer_error_id_t = 35;
pub const LXB_HTML_TOKENIZER_ERROR_NECO: lxb_html_tokenizer_error_id_t = 34;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID: lxb_html_tokenizer_error_id_t = 33;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEAT: lxb_html_tokenizer_error_id_t = 32;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDONA: lxb_html_tokenizer_error_id_t = 31;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE: lxb_html_tokenizer_error_id_t = 30;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE: lxb_html_tokenizer_error_id_t = 29;
pub const LXB_HTML_TOKENIZER_ERROR_MISEAFCHRE: lxb_html_tokenizer_error_id_t = 28;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID: lxb_html_tokenizer_error_id_t = 27;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID: lxb_html_tokenizer_error_id_t = 26;
pub const LXB_HTML_TOKENIZER_ERROR_MIENTANA: lxb_html_tokenizer_error_id_t = 25;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOSYID: lxb_html_tokenizer_error_id_t = 24;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOPUID: lxb_html_tokenizer_error_id_t = 23;
pub const LXB_HTML_TOKENIZER_ERROR_MIDONA: lxb_html_tokenizer_error_id_t = 22;
pub const LXB_HTML_TOKENIZER_ERROR_MIATVA: lxb_html_tokenizer_error_id_t = 21;
pub const LXB_HTML_TOKENIZER_ERROR_INFICHOFTANA: lxb_html_tokenizer_error_id_t = 20;
pub const LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA: lxb_html_tokenizer_error_id_t = 19;
pub const LXB_HTML_TOKENIZER_ERROR_INOPCO: lxb_html_tokenizer_error_id_t = 18;
pub const LXB_HTML_TOKENIZER_ERROR_INCLCO: lxb_html_tokenizer_error_id_t = 17;
pub const LXB_HTML_TOKENIZER_ERROR_EOINTA: lxb_html_tokenizer_error_id_t = 16;
pub const LXB_HTML_TOKENIZER_ERROR_EOINSCHTCOLITE: lxb_html_tokenizer_error_id_t = 15;
pub const LXB_HTML_TOKENIZER_ERROR_EOINDO: lxb_html_tokenizer_error_id_t = 14;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCO: lxb_html_tokenizer_error_id_t = 13;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCD: lxb_html_tokenizer_error_id_t = 12;
pub const LXB_HTML_TOKENIZER_ERROR_EOBETANA: lxb_html_tokenizer_error_id_t = 11;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWITRSO: lxb_html_tokenizer_error_id_t = 10;
pub const LXB_HTML_TOKENIZER_ERROR_DUAT: lxb_html_tokenizer_error_id_t = 9;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWIAT: lxb_html_tokenizer_error_id_t = 8;
pub const LXB_HTML_TOKENIZER_ERROR_COCHRE: lxb_html_tokenizer_error_id_t = 7;
pub const LXB_HTML_TOKENIZER_ERROR_COCHININST: lxb_html_tokenizer_error_id_t = 6;
pub const LXB_HTML_TOKENIZER_ERROR_CHREOUUNRA: lxb_html_tokenizer_error_id_t = 5;
pub const LXB_HTML_TOKENIZER_ERROR_CDINHTCO: lxb_html_tokenizer_error_id_t = 4;
pub const LXB_HTML_TOKENIZER_ERROR_ABOFDIINNUCHRE: lxb_html_tokenizer_error_id_t = 3;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOSYID: lxb_html_tokenizer_error_id_t = 2;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOPUID: lxb_html_tokenizer_error_id_t = 1;
pub const LXB_HTML_TOKENIZER_ERROR_ABCLOFEMCO: lxb_html_tokenizer_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_html_tokenizer_error_id_t,
}
pub const LXB_HTML_TOKENIZER_OPT_ATTRS_SELF: C2RustUnnamed_4 = 2;
pub const LXB_HTML_TOKENIZER_OPT_TAGS_SELF: C2RustUnnamed_4 = 1;
pub const LXB_HTML_TOKENIZER_OPT_ATTRS_MRAW_SELF: C2RustUnnamed_4 = 4;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_html_token_clean(mut token: *mut lxb_html_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_status_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut status: lxb_status_t,
) {
    (*tkz).status = status;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_tags(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lexbor_hash_t {
    return (*tkz).tags;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_callback_token_done_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut call_func: lxb_html_tokenizer_token_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    (*tkz).callback_token_done = call_func;
    (*tkz).callback_token_ctx = ctx;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_callback_token_done_ctx(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut ::core::ffi::c_void {
    return (*tkz).callback_token_ctx;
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
unsafe extern "C" fn lxb_html_tokenizer_tree(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lxb_html_tree_t {
    return (*tkz).tree;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_tree_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut tree: *mut lxb_html_tree_t,
) {
    (*tkz).tree = tree;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_mraw(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lexbor_mraw_t {
    return (*tkz).mraw;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_input_validation_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut enabled: bool,
) {
    if enabled {
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    } else {
        (*tkz).opt
            &= !(LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT as ::core::ffi::c_int)
                as lxb_html_tokenizer_opt_t;
    };
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_keep_duplicate_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut keep: bool,
) {
    if keep {
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    } else {
        (*tkz).opt
            &= !(LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int)
                as lxb_html_tokenizer_opt_t;
    };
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
unsafe extern "C" fn lxb_html_tree_adjusted_current_node(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    if php_zend_type_core::ptr_is_present((*tree).fragment.is_null()) && (*(*tree).open_elements).length == 1 as size_t {
        return (*tree).fragment;
    }
    return lxb_html_tree_current_node(tree);
}
pub const LXB_HTML_TKZ_TEMP_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int
    * 4 as ::core::ffi::c_int;
#[no_mangle]
pub static mut lxb_html_tokenizer_eof: *const lxb_char_t = b"\0\0" as *const u8
    as *const ::core::ffi::c_char as *const lxb_char_t;
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_create() -> *mut lxb_html_tokenizer_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_html_tokenizer_t>() as size_t,
    ) as *mut lxb_html_tokenizer_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_init(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    (*tkz).mraw = lexbor_mraw_create();
    status = lexbor_mraw_init((*tkz).mraw, 1024 as size_t);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).token = ::core::ptr::null_mut::<lxb_html_token_t>();
    (*tkz).dobj_token = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*tkz).dobj_token,
        4096 as size_t,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).dobj_token_attr = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*tkz).dobj_token_attr,
        4096 as size_t,
        ::core::mem::size_of::<lxb_html_token_attr_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).parse_errors = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tkz).parse_errors,
        16 as size_t,
        ::core::mem::size_of::<lxb_html_tokenizer_error_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).start = lexbor_malloc(
        (LXB_HTML_TKZ_TEMP_SIZE as size_t)
            .wrapping_mul(::core::mem::size_of::<lxb_char_t>() as size_t),
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*tkz).start.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*tkz).pos = (*tkz).start;
    (*tkz).end = (*tkz).start.offset(LXB_HTML_TKZ_TEMP_SIZE as isize);
    (*tkz).tree = ::core::ptr::null_mut::<lxb_html_tree_t>();
    (*tkz).tags = ::core::ptr::null_mut::<lexbor_hash_t>();
    (*tkz).attrs = ::core::ptr::null_mut::<lexbor_hash_t>();
    (*tkz).attrs_mraw = ::core::ptr::null_mut::<lexbor_mraw_t>();
    (*tkz).state = Some(
        lxb_html_tokenizer_state_data_before
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    (*tkz).state_return = None;
    (*tkz).callback_token_done = Some(
        lxb_html_tokenizer_token_done
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *mut lxb_html_token_t,
                *mut ::core::ffi::c_void,
            ) -> *mut lxb_html_token_t,
    ) as lxb_html_tokenizer_token_f;
    (*tkz).callback_token_ctx = NULL;
    (*tkz).is_eof = false_0 != 0;
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tkz).base = ::core::ptr::null_mut::<lxb_html_tokenizer_t>();
    (*tkz).ref_count = 1 as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_inherit(
    mut tkz_to: *mut lxb_html_tokenizer_t,
    mut tkz_from: *mut lxb_html_tokenizer_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    (*tkz_to).tags = (*tkz_from).tags;
    (*tkz_to).attrs = (*tkz_from).attrs;
    (*tkz_to).attrs_mraw = (*tkz_from).attrs_mraw;
    (*tkz_to).mraw = (*tkz_from).mraw;
    (*tkz_to).token = ::core::ptr::null_mut::<lxb_html_token_t>();
    (*tkz_to).dobj_token = (*tkz_from).dobj_token;
    (*tkz_to).dobj_token_attr = (*tkz_from).dobj_token_attr;
    (*tkz_to).parse_errors = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tkz_to).parse_errors,
        16 as size_t,
        ::core::mem::size_of::<lxb_html_tokenizer_error_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz_to).state = Some(
        lxb_html_tokenizer_state_data_before
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    (*tkz_to).state_return = None;
    (*tkz_to).callback_token_done = Some(
        lxb_html_tokenizer_token_done
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *mut lxb_html_token_t,
                *mut ::core::ffi::c_void,
            ) -> *mut lxb_html_token_t,
    ) as lxb_html_tokenizer_token_f;
    (*tkz_to).callback_token_ctx = NULL;
    (*tkz_to).is_eof = false_0 != 0;
    (*tkz_to).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tkz_to).base = tkz_from;
    (*tkz_to).ref_count = 1 as size_t;
    (*tkz_to).start = (*tkz_from).start;
    (*tkz_to).end = (*tkz_from).end;
    (*tkz_to).pos = (*tkz_to).start;
    (*tkz_to).current_line = (*tkz_from).current_line;
    (*tkz_to).current_column = (*tkz_from).current_column;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_ref(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lxb_html_tokenizer_t {
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tokenizer_t>();
    }
    if php_zend_type_core::ptr_is_present((*tkz).base.is_null()) {
        return lxb_html_tokenizer_ref((*tkz).base);
    }
    (*tkz).ref_count = (*tkz).ref_count.wrapping_add(1);
    return tkz;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_unref(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lxb_html_tokenizer_t {
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) || php_zend_type_core::value_is_zero((*tkz).ref_count) {
        return ::core::ptr::null_mut::<lxb_html_tokenizer_t>();
    }
    if php_zend_type_core::ptr_is_present((*tkz).base.is_null()) {
        (*tkz).base = lxb_html_tokenizer_unref((*tkz).base);
    }
    (*tkz).ref_count = (*tkz).ref_count.wrapping_sub(1);
    if php_zend_type_core::value_is_zero((*tkz).ref_count) {
        lxb_html_tokenizer_destroy(tkz);
    }
    return ::core::ptr::null_mut::<lxb_html_tokenizer_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_clean(mut tkz: *mut lxb_html_tokenizer_t) {
    (*tkz).tree = ::core::ptr::null_mut::<lxb_html_tree_t>();
    (*tkz).state = Some(
        lxb_html_tokenizer_state_data_before
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    (*tkz).state_return = None;
    (*tkz).is_eof = false_0 != 0;
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tkz).utf8_buf_len = 0 as ::core::ffi::c_uint;
    (*tkz).pos = (*tkz).start;
    lexbor_mraw_clean((*tkz).mraw);
    lexbor_dobject_clean((*tkz).dobj_token);
    lexbor_dobject_clean((*tkz).dobj_token_attr);
    lexbor_array_obj_clean((*tkz).parse_errors);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_destroy(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lxb_html_tokenizer_t {
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tokenizer_t>();
    }
    if php_zend_type_core::ptr_is_absent((*tkz).base.is_null()) {
        if (*tkz).opt
            & LXB_HTML_TOKENIZER_OPT_TAGS_SELF as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t != 0
        {
            lxb_html_tokenizer_tags_destroy(tkz);
        }
        if (*tkz).opt
            & LXB_HTML_TOKENIZER_OPT_ATTRS_SELF as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t != 0
        {
            lxb_html_tokenizer_attrs_destroy(tkz);
        }
        lexbor_mraw_destroy((*tkz).mraw, true_0 != 0);
        lexbor_dobject_destroy((*tkz).dobj_token, true_0 != 0);
        lexbor_dobject_destroy((*tkz).dobj_token_attr, true_0 != 0);
        lexbor_free((*tkz).start as *mut ::core::ffi::c_void);
    }
    (*tkz).parse_errors = lexbor_array_obj_destroy((*tkz).parse_errors, true_0 != 0);
    return lexbor_free(tkz as *mut ::core::ffi::c_void) as *mut lxb_html_tokenizer_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tags_make(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut table_size: size_t,
) -> lxb_status_t {
    (*tkz).tags = lexbor_hash_create();
    return lexbor_hash_init(
        (*tkz).tags,
        table_size,
        ::core::mem::size_of::<lxb_tag_data_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tags_destroy(
    mut tkz: *mut lxb_html_tokenizer_t,
) {
    (*tkz).tags = lexbor_hash_destroy((*tkz).tags, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_attrs_make(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut table_size: size_t,
) -> lxb_status_t {
    (*tkz).attrs = lexbor_hash_create();
    return lexbor_hash_init(
        (*tkz).attrs,
        table_size,
        ::core::mem::size_of::<lxb_dom_attr_data_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_attrs_destroy(
    mut tkz: *mut lxb_html_tokenizer_t,
) {
    (*tkz).attrs = lexbor_hash_destroy((*tkz).attrs, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_begin(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*tkz).tags.is_null()) {
        (*tkz).status = lxb_html_tokenizer_tags_make(tkz, 256 as size_t);
        if (*tkz).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return (*tkz).status;
        }
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_TAGS_SELF as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    }
    if php_zend_type_core::ptr_is_absent((*tkz).attrs.is_null()) {
        (*tkz).status = lxb_html_tokenizer_attrs_make(tkz, 256 as size_t);
        if (*tkz).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return (*tkz).status;
        }
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_ATTRS_SELF as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    }
    if php_zend_type_core::ptr_is_absent((*tkz).attrs_mraw.is_null()) {
        (*tkz).attrs_mraw = (*tkz).mraw;
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_ATTRS_MRAW_SELF as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    }
    (*tkz).token = lxb_html_token_create((*tkz).dobj_token);
    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
static mut lxb_html_tkz_validate_ctl: [lxb_char_t; 256] = [
    0 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
];
unsafe extern "C" fn lxb_html_tokenizer_validate_codepoint(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut cp: uint32_t,
    mut pos: *const lxb_char_t,
) {
    if cp >= 0x80 as uint32_t && cp <= 0x9f as uint32_t {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            pos,
            LXB_HTML_TOKENIZER_ERROR_COCHININST,
        );
        return;
    }
    if cp >= 0xd800 as uint32_t && cp <= 0xdfff as uint32_t {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            pos,
            LXB_HTML_TOKENIZER_ERROR_SUININST,
        );
        return;
    }
    if cp >= 0xfdd0 as uint32_t && cp <= 0xfdef as uint32_t {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            pos,
            LXB_HTML_TOKENIZER_ERROR_NOININST,
        );
        return;
    }
    if cp & 0xfffe as uint32_t == 0xfffe as uint32_t && cp <= 0x10ffff as uint32_t {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            pos,
            LXB_HTML_TOKENIZER_ERROR_NOININST,
        );
    }
}
unsafe extern "C" fn lxb_html_tokenizer_validate_flush_utf8(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut pos: *const lxb_char_t,
) {
    let mut cp: uint32_t = 0;
    let mut len: ::core::ffi::c_uint = (*tkz).utf8_buf_len;
    let mut b: *const lxb_char_t = &raw mut (*tkz).utf8_buf as *mut lxb_char_t;
    if !(len < 2 as ::core::ffi::c_uint) {
        if *b.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xe0 as ::core::ffi::c_int == 0xc0 as ::core::ffi::c_int
        {
            cp = ((*b.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0x1f as ::core::ffi::c_int) as uint32_t) << 6 as ::core::ffi::c_int
                | (*b.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0x3f as ::core::ffi::c_int) as uint32_t;
            lxb_html_tokenizer_validate_codepoint(tkz, cp, pos);
        } else if !(len < 3 as ::core::ffi::c_uint) {
            if *b.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xf0 as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int
            {
                cp = ((*b.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0xf as ::core::ffi::c_int) as uint32_t) << 12 as ::core::ffi::c_int
                    | ((*b.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        & 0x3f as ::core::ffi::c_int) as uint32_t)
                        << 6 as ::core::ffi::c_int
                    | (*b.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        & 0x3f as ::core::ffi::c_int) as uint32_t;
                lxb_html_tokenizer_validate_codepoint(tkz, cp, pos);
            } else if !(len < 4 as ::core::ffi::c_uint) {
                if *b.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0xf8 as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int
                {
                    cp = ((*b.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) as uint32_t)
                        << 18 as ::core::ffi::c_int
                        | ((*b.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t) << 12 as ::core::ffi::c_int
                        | ((*b.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t) << 6 as ::core::ffi::c_int
                        | (*b.offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t;
                    lxb_html_tokenizer_validate_codepoint(tkz, cp, pos);
                }
            }
        }
    }
    (*tkz).utf8_buf_len = 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn lxb_html_tokenizer_validate_input(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut size: size_t,
) {
    let mut cp: uint32_t = 0;
    let mut need: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = data;
    end = data.offset(size as isize);
    if (*tkz).utf8_buf_len > 0 as ::core::ffi::c_uint {
        let mut lead: lxb_char_t = (*tkz).utf8_buf[0 as ::core::ffi::c_int as usize];
        if lead as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
            == 0xc0 as ::core::ffi::c_int
        {
            need = 2 as ::core::ffi::c_uint;
        } else if lead as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
            == 0xe0 as ::core::ffi::c_int
        {
            need = 3 as ::core::ffi::c_uint;
        } else {
            need = 4 as ::core::ffi::c_uint;
        }
        while (*tkz).utf8_buf_len < need && p < end {
            if *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                != 0x80 as ::core::ffi::c_int
            {
                (*tkz).utf8_buf_len = 0 as ::core::ffi::c_uint;
                break;
            } else {
                let fresh0 = p;
                p = p.offset(1);
                let fresh1 = (*tkz).utf8_buf_len;
                (*tkz).utf8_buf_len = (*tkz).utf8_buf_len.wrapping_add(1);
                (*tkz).utf8_buf[fresh1 as usize] = *fresh0;
            }
        }
        if (*tkz).utf8_buf_len == need {
            lxb_html_tokenizer_validate_flush_utf8(tkz, data);
        } else if p >= end {
            return
        }
    }
    while p < end {
        let mut b: lxb_char_t = *p;
        if (b as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if lxb_html_tkz_validate_ctl[b as usize] != 0 {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    p,
                    LXB_HTML_TOKENIZER_ERROR_COCHININST,
                );
            }
            p = p.offset(1);
        } else {
            if b as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
                == 0xc0 as ::core::ffi::c_int
            {
                need = 2 as ::core::ffi::c_uint;
            } else if b as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
                == 0xe0 as ::core::ffi::c_int
            {
                need = 3 as ::core::ffi::c_uint;
            } else if b as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int
                == 0xf0 as ::core::ffi::c_int
            {
                need = 4 as ::core::ffi::c_uint;
            } else {
                p = p.offset(1);
                continue;
            }
            if (end.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_uint) < need
            {
                len = end.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_uint;
                memcpy(
                    &raw mut (*tkz).utf8_buf as *mut lxb_char_t
                        as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    len as size_t,
                );
                (*tkz).utf8_buf_len = len;
                return;
            }
            if b as ::core::ffi::c_int == 0xc2 as ::core::ffi::c_int {
                if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    <= 0x9f as ::core::ffi::c_int
                {
                    cp = ((b as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
                        as uint32_t) << 6 as ::core::ffi::c_int
                        | (*p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t;
                    lxb_html_tokenizer_validate_codepoint(tkz, cp, p);
                }
            } else if b as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
                if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    >= 0xa0 as ::core::ffi::c_int
                {
                    cp = ((b as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                        as uint32_t) << 12 as ::core::ffi::c_int
                        | ((*p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t) << 6 as ::core::ffi::c_int
                        | (*p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t;
                    lxb_html_tokenizer_validate_codepoint(tkz, cp, p);
                }
            } else if b as ::core::ffi::c_int == 0xef as ::core::ffi::c_int {
                if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0xb7 as ::core::ffi::c_int
                    && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        >= 0x90 as ::core::ffi::c_int
                    && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        <= 0xaf as ::core::ffi::c_int
                {
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        p,
                        LXB_HTML_TOKENIZER_ERROR_NOININST,
                    );
                } else if *p.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == 0xbf as ::core::ffi::c_int
                    && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 0xbe as ::core::ffi::c_int
                        || *p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == 0xbf as ::core::ffi::c_int)
                {
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        p,
                        LXB_HTML_TOKENIZER_ERROR_NOININST,
                    );
                }
            } else if b as ::core::ffi::c_int >= 0xf0 as ::core::ffi::c_int
                && b as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int
            {
                if *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0xbf as ::core::ffi::c_int
                    && (*p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 0xbe as ::core::ffi::c_int
                        || *p.offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == 0xbf as ::core::ffi::c_int)
                {
                    cp = ((b as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int)
                        as uint32_t) << 18 as ::core::ffi::c_int
                        | ((*p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t) << 12 as ::core::ffi::c_int
                        | ((*p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t) << 6 as ::core::ffi::c_int
                        | (*p.offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as uint32_t;
                    lxb_html_tokenizer_validate_codepoint(tkz, cp, p);
                }
            }
            p = p.offset(need as isize);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_chunk(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut size: size_t,
) -> lxb_status_t {
    let mut end: *const lxb_char_t = data.offset(size as isize);
    if (*tkz).opt
        & LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT as ::core::ffi::c_int
            as lxb_html_tokenizer_opt_t != 0
    {
        lxb_html_tokenizer_validate_input(tkz, data, size);
    }
    (*tkz).is_eof = false_0 != 0;
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tkz).last = end;
    while data < end {
        let mut current_column: size_t = (*tkz).current_column;
        let mut new_data: *const lxb_char_t = (*tkz)
            .state
            .expect("non-null function pointer")(tkz, data, end);
        while data < new_data {
            if *data as ::core::ffi::c_int == '\n' as i32 {
                (*tkz).current_line = (*tkz).current_line.wrapping_add(1);
                current_column = 0 as size_t;
            } else if !(*data as ::core::ffi::c_int & 0o300 as ::core::ffi::c_int
                == 0o200 as ::core::ffi::c_int)
            {
                current_column = current_column.wrapping_add(1);
            }
            data = data.offset(1);
        }
        (*tkz).current_column = current_column;
    }
    return (*tkz).status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_end(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> lxb_status_t {
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    data = lxb_html_tokenizer_eof;
    end = lxb_html_tokenizer_eof.offset(1 as ::core::ffi::c_ulong as isize);
    (*tkz).is_eof = true_0 != 0;
    while (*tkz).state.expect("non-null function pointer")(tkz, data, end) < end {}
    (*tkz).is_eof = false_0 != 0;
    if (*tkz).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return (*tkz).status;
    }
    lxb_html_token_clean((*tkz).token);
    (*(*tkz).token).tag_id = LXB_TAG__END_OF_FILE as ::core::ffi::c_int as lxb_tag_id_t;
    (*tkz).token = (*tkz)
        .callback_token_done
        .expect(
            "non-null function pointer",
        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null())
        && (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    return (*tkz).status;
}
unsafe extern "C" fn lxb_html_tokenizer_token_done(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut token: *mut lxb_html_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_html_token_t {
    return token;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_current_namespace(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> lxb_ns_id_t {
    if php_zend_type_core::ptr_is_absent((*tkz).tree.is_null()) {
        return LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t;
    }
    let mut node: *mut lxb_dom_node_t = lxb_html_tree_adjusted_current_node((*tkz).tree);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t;
    }
    return (*node).ns as lxb_ns_id_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_set_state_by_tag(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut scripting: bool,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) {
    if ns != LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t {
        (*tkz).state = Some(
            lxb_html_tokenizer_state_data_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ) as lxb_html_tokenizer_state_f;
        return;
    }
    match tag_id {
        188 | 182 => {
            (*tkz).tmp_tag_id = tag_id;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_rcdata_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
        }
        173 | 197 | 103 | 137 | 138 => {
            (*tkz).tmp_tag_id = tag_id;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_rawtext_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
        }
        161 => {
            (*tkz).tmp_tag_id = tag_id;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_script_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
        }
        139 => {
            if scripting {
                (*tkz).tmp_tag_id = tag_id;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_rawtext_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return;
            }
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
        }
        149 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_plaintext_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_attr_last_duplicate(
    mut tkz: *mut lxb_html_tokenizer_t,
) {
    let mut token: *mut lxb_html_token_t = ::core::ptr::null_mut::<lxb_html_token_t>();
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    let mut last: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    token = (*tkz).token;
    attr = (*token).attr_first;
    last = (*token).attr_last;
    while attr != last {
        if (*attr).name == (*last).name {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                (*last).name_begin,
                LXB_HTML_TOKENIZER_ERROR_DUAT,
            );
            lxb_html_token_attr_remove(token, last);
            lxb_html_token_attr_destroy(last, (*tkz).dobj_token_attr);
            return;
        }
        attr = (*attr).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_validate_close_tag(
    mut tkz: *mut lxb_html_tokenizer_t,
) {
    if !(*(*tkz).token).attr_last.is_null() {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            (*(*(*tkz).token).attr_last).name_begin,
            LXB_HTML_TOKENIZER_ERROR_ENTAWIAT,
        );
    }
    if (*(*tkz).token).type_0 as ::core::ffi::c_int
        & LXB_HTML_TOKEN_TYPE_CLOSE_SELF as ::core::ffi::c_int != 0
    {
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            (*(*tkz).token).end,
            LXB_HTML_TOKENIZER_ERROR_ENTAWITRSO,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_status_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut status: lxb_status_t,
) {
    lxb_html_tokenizer_status_set(tkz, status);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_callback_token_done_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut call_func: lxb_html_tokenizer_token_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    lxb_html_tokenizer_callback_token_done_set(tkz, call_func, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_callback_token_done_ctx_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut ::core::ffi::c_void {
    return lxb_html_tokenizer_callback_token_done_ctx(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_state_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut state: lxb_html_tokenizer_state_f,
) {
    lxb_html_tokenizer_state_set(tkz, state);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tmp_tag_id_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut tag_id: lxb_tag_id_t,
) {
    lxb_html_tokenizer_tmp_tag_id_set(tkz, tag_id);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tree_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lxb_html_tree_t {
    return lxb_html_tokenizer_tree(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tree_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut tree: *mut lxb_html_tree_t,
) {
    lxb_html_tokenizer_tree_set(tkz, tree);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_input_validation_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut enabled: bool,
) {
    lxb_html_tokenizer_input_validation_set(tkz, enabled);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_mraw_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lexbor_mraw_t {
    return lxb_html_tokenizer_mraw(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_tags_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
) -> *mut lexbor_hash_t {
    return lxb_html_tokenizer_tags(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_keep_duplicate_set_noi(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut keep: bool,
) {
    lxb_html_tokenizer_keep_duplicate_set(tkz, keep);
}
