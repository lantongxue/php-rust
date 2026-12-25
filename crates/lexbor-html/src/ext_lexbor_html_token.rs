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
pub struct lxb_dom_element {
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
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_free(
        dobject: *mut lexbor_dobject_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_dom_attr_data_by_local_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_html_token_attr_create(
        dobj: *mut lexbor_dobject_t,
    ) -> *mut lxb_html_token_attr_t;
    fn lxb_html_token_attr_destroy(
        attr: *mut lxb_html_token_attr_t,
        dobj: *mut lexbor_dobject_t,
    ) -> *mut lxb_html_token_attr_t;
    static lexbor_str_res_ansi_replacement_character: [lxb_char_t; 4];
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
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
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
pub type lxb_dom_attr_id_t = uintptr_t;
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
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_2 = 37;
pub const LXB_DOM_ATTR_WIDTH: C2RustUnnamed_2 = 36;
pub const LXB_DOM_ATTR_TYPE: C2RustUnnamed_2 = 35;
pub const LXB_DOM_ATTR_TITLE: C2RustUnnamed_2 = 34;
pub const LXB_DOM_ATTR_SYSTEM: C2RustUnnamed_2 = 33;
pub const LXB_DOM_ATTR_STYLE: C2RustUnnamed_2 = 32;
pub const LXB_DOM_ATTR_SRC: C2RustUnnamed_2 = 31;
pub const LXB_DOM_ATTR_SLOT: C2RustUnnamed_2 = 30;
pub const LXB_DOM_ATTR_SIZE: C2RustUnnamed_2 = 29;
pub const LXB_DOM_ATTR_SELECTED: C2RustUnnamed_2 = 28;
pub const LXB_DOM_ATTR_SCHEME: C2RustUnnamed_2 = 27;
pub const LXB_DOM_ATTR_REQUIRED: C2RustUnnamed_2 = 26;
pub const LXB_DOM_ATTR_READONLY: C2RustUnnamed_2 = 25;
pub const LXB_DOM_ATTR_PUBLIC: C2RustUnnamed_2 = 24;
pub const LXB_DOM_ATTR_POOL: C2RustUnnamed_2 = 23;
pub const LXB_DOM_ATTR_PLACEHOLDER: C2RustUnnamed_2 = 22;
pub const LXB_DOM_ATTR_MULTIPLE: C2RustUnnamed_2 = 21;
pub const LXB_DOM_ATTR_MAXLENGTH: C2RustUnnamed_2 = 20;
pub const LXB_DOM_ATTR_IS: C2RustUnnamed_2 = 19;
pub const LXB_DOM_ATTR_ID: C2RustUnnamed_2 = 18;
pub const LXB_DOM_ATTR_HTTP_EQUIV: C2RustUnnamed_2 = 17;
pub const LXB_DOM_ATTR_HTML: C2RustUnnamed_2 = 16;
pub const LXB_DOM_ATTR_HREF: C2RustUnnamed_2 = 15;
pub const LXB_DOM_ATTR_HOVER: C2RustUnnamed_2 = 14;
pub const LXB_DOM_ATTR_HEIGHT: C2RustUnnamed_2 = 13;
pub const LXB_DOM_ATTR_FOR: C2RustUnnamed_2 = 12;
pub const LXB_DOM_ATTR_FOCUS: C2RustUnnamed_2 = 11;
pub const LXB_DOM_ATTR_FACE: C2RustUnnamed_2 = 10;
pub const LXB_DOM_ATTR_DISABLED: C2RustUnnamed_2 = 9;
pub const LXB_DOM_ATTR_DIR: C2RustUnnamed_2 = 8;
pub const LXB_DOM_ATTR_CONTENT: C2RustUnnamed_2 = 7;
pub const LXB_DOM_ATTR_COLOR: C2RustUnnamed_2 = 6;
pub const LXB_DOM_ATTR_CLASS: C2RustUnnamed_2 = 5;
pub const LXB_DOM_ATTR_CHECKED: C2RustUnnamed_2 = 4;
pub const LXB_DOM_ATTR_CHARSET: C2RustUnnamed_2 = 3;
pub const LXB_DOM_ATTR_ALT: C2RustUnnamed_2 = 2;
pub const LXB_DOM_ATTR_ACTIVE: C2RustUnnamed_2 = 1;
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_2 = 0;
static mut rep_len: ::core::ffi::c_uint = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[inline]
unsafe extern "C" fn lxb_html_token_clean(mut token: *mut lxb_html_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_token_create_eof(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_t {
    return lexbor_dobject_calloc(dobj) as *mut lxb_html_token_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_create(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_t {
    return lexbor_dobject_calloc(dobj) as *mut lxb_html_token_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_destroy(
    mut token: *mut lxb_html_token_t,
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_t {
    return lexbor_dobject_free(dobj, token as *mut ::core::ffi::c_void)
        as *mut lxb_html_token_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_append(
    mut token: *mut lxb_html_token_t,
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_attr_t {
    let mut attr: *mut lxb_html_token_attr_t = lxb_html_token_attr_create(dobj);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_token_attr_t>();
    }
    if php_zend_type_core::ptr_is_absent((*token).attr_last.is_null()) {
        (*token).attr_first = attr;
        (*token).attr_last = attr;
        return attr;
    }
    (*(*token).attr_last).next = attr;
    (*attr).prev = (*token).attr_last;
    (*token).attr_last = attr;
    return attr;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_remove(
    mut token: *mut lxb_html_token_t,
    mut attr: *mut lxb_html_token_attr_t,
) {
    if (*token).attr_first == attr {
        (*token).attr_first = (*attr).next;
    }
    if (*token).attr_last == attr {
        (*token).attr_last = (*attr).prev;
    }
    if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
        (*(*attr).next).prev = (*attr).prev;
    }
    if php_zend_type_core::ptr_is_present((*attr).prev.is_null()) {
        (*(*attr).prev).next = (*attr).next;
    }
    (*attr).next = ::core::ptr::null_mut::<lxb_html_token_attr_t>();
    (*attr).prev = ::core::ptr::null_mut::<lxb_html_token_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_delete(
    mut token: *mut lxb_html_token_t,
    mut attr: *mut lxb_html_token_attr_t,
    mut dobj: *mut lexbor_dobject_t,
) {
    lxb_html_token_attr_remove(token, attr);
    lxb_html_token_attr_destroy(attr, dobj);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_make_text(
    mut token: *mut lxb_html_token_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut len: size_t = (*token).text_end.offset_from((*token).text_start)
        as ::core::ffi::c_long as size_t;
    lexbor_str_init(str, mraw, len);
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        (*str).data as *mut ::core::ffi::c_void,
        (*token).text_start as *const ::core::ffi::c_void,
        len,
    );
    *(*str).data.offset(len as isize) = 0 as lxb_char_t;
    (*str).length = len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_make_text_drop_null(
    mut token: *mut lxb_html_token_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut c: lxb_char_t = 0;
    let mut data: *const lxb_char_t = (*token).text_start;
    let mut end: *const lxb_char_t = (*token).text_end;
    let mut len: size_t = (end.offset_from(data) as ::core::ffi::c_long as size_t)
        .wrapping_sub((*token).null_count);
    lexbor_str_init(str, mraw, len);
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    p = (*str).data;
    while data < end {
        let fresh0 = data;
        data = data.offset(1);
        c = *fresh0;
        if c as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            let fresh1 = p;
            p = p.offset(1);
            *fresh1 = c;
        }
    }
    *(*str).data.offset(len as isize) = 0 as lxb_char_t;
    (*str).length = len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_make_text_replace_null(
    mut token: *mut lxb_html_token_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut c: lxb_char_t = 0;
    let mut data: *const lxb_char_t = (*token).text_start;
    let mut end: *const lxb_char_t = (*token).text_end;
    let mut len: size_t = (end.offset_from(data) as ::core::ffi::c_long as size_t)
        .wrapping_add((*token).null_count.wrapping_mul(rep_len as size_t))
        .wrapping_sub((*token).null_count);
    lexbor_str_init(str, mraw, len);
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    p = (*str).data;
    while data < end {
        let fresh2 = data;
        data = data.offset(1);
        c = *fresh2;
        if c as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            memcpy(
                p as *mut ::core::ffi::c_void,
                &raw const lexbor_str_res_ansi_replacement_character as *const lxb_char_t
                    as *const ::core::ffi::c_void,
                rep_len as size_t,
            );
            p = p.offset(rep_len as isize);
        } else {
            let fresh3 = p;
            p = p.offset(1);
            *fresh3 = c;
        }
    }
    *(*str).data.offset(len as isize) = 0 as lxb_char_t;
    (*str).length = len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_data_skip_ws_begin(
    mut token: *mut lxb_html_token_t,
) -> lxb_status_t {
    let mut data: *const lxb_char_t = (*token).text_start;
    let mut end: *const lxb_char_t = (*token).text_end;
    while data < end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 13 | 32 => {}
            _ => {
                (*token).begin = (*token)
                    .begin
                    .offset(
                        data.offset_from((*token).text_start) as ::core::ffi::c_long
                            as isize,
                    );
                (*token).text_start = data;
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        }
        data = data.offset(1);
    }
    (*token).begin = (*token)
        .begin
        .offset(data.offset_from((*token).text_start) as ::core::ffi::c_long as isize);
    (*token).text_start = data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_data_skip_one_newline_begin(
    mut token: *mut lxb_html_token_t,
) -> lxb_status_t {
    let mut data: *const lxb_char_t = (*token).text_start;
    let mut end: *const lxb_char_t = (*token).text_end;
    if data < end {
        if *data as ::core::ffi::c_int == 0xa as ::core::ffi::c_int {
            (*token).begin = (*token).begin.offset(1);
            (*token).text_start = (*token).text_start.offset(1);
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_data_split_ws_begin(
    mut token: *mut lxb_html_token_t,
    mut ws_token: *mut lxb_html_token_t,
) -> lxb_status_t {
    *ws_token = *token;
    let mut status: lxb_status_t = lxb_html_token_data_skip_ws_begin(token);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*token).text_start == (*token).text_end {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if (*token).text_start == (*ws_token).text_start {
        memset(
            ws_token as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<lxb_html_token_t>() as size_t,
        );
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    (*ws_token).end = (*token).begin;
    (*ws_token).text_end = (*token).text_start;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_doctype_parse(
    mut token: *mut lxb_html_token_t,
    mut doc_type: *mut lxb_dom_document_type_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    let mut mraw: *mut lexbor_mraw_t = (*(*doc_type).node.owner_document).mraw;
    if php_zend_type_core::ptr_is_absent((*token).attr_first.is_null()) {
        (*doc_type).name = LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int
            as lxb_dom_attr_id_t;
        current_block = 931531097124690833;
    } else {
        attr = (*token).attr_first;
        (*doc_type).name = (*(*attr).name).attr_id;
        attr = (*attr).next;
        if php_zend_type_core::ptr_is_absent(attr.is_null()) {
            current_block = 931531097124690833;
        } else if (*(*attr).name).attr_id
            == LXB_DOM_ATTR_PUBLIC as ::core::ffi::c_int as lxb_dom_attr_id_t
        {
            lexbor_str_init(&raw mut (*doc_type).public_id, mraw, (*attr).value_size);
            if php_zend_type_core::ptr_is_absent((*doc_type).public_id.data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            if php_zend_type_core::ptr_is_absent((*attr).value_begin.is_null()) {
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            lexbor_str_append(
                &raw mut (*doc_type).public_id,
                mraw,
                (*attr).value,
                (*attr).value_size,
            );
            attr = (*attr).next;
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                current_block = 7978771328585070751;
            } else {
                lexbor_str_init(
                    &raw mut (*doc_type).system_id,
                    mraw,
                    (*attr).value_size,
                );
                if php_zend_type_core::ptr_is_absent((*doc_type).system_id.data.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                lexbor_str_append(
                    &raw mut (*doc_type).system_id,
                    mraw,
                    (*attr).value,
                    (*attr).value_size,
                );
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        } else if (*(*attr).name).attr_id
            == LXB_DOM_ATTR_SYSTEM as ::core::ffi::c_int as lxb_dom_attr_id_t
        {
            lexbor_str_init(&raw mut (*doc_type).system_id, mraw, (*attr).value_size);
            if php_zend_type_core::ptr_is_absent((*doc_type).system_id.data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            if php_zend_type_core::ptr_is_absent((*attr).value_begin.is_null()) {
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            lexbor_str_append(
                &raw mut (*doc_type).system_id,
                mraw,
                (*attr).value,
                (*attr).value_size,
            );
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        } else {
            current_block = 931531097124690833;
        }
    }
    match current_block {
        931531097124690833 => {
            lexbor_str_init(&raw mut (*doc_type).public_id, mraw, 0 as size_t);
            if php_zend_type_core::ptr_is_absent((*doc_type).public_id.data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
        _ => {}
    }
    lexbor_str_init(&raw mut (*doc_type).system_id, mraw, 0 as size_t);
    if php_zend_type_core::ptr_is_absent((*doc_type).system_id.data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_find_attr(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut token: *mut lxb_html_token_t,
    mut name: *const lxb_char_t,
    mut name_len: size_t,
) -> *mut lxb_html_token_attr_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut attr: *mut lxb_html_token_attr_t = (*token).attr_first;
    data = lxb_dom_attr_data_by_local_name((*tkz).attrs, name, name_len);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_token_attr_t>();
    }
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*(*attr).name).attr_id == (*data).attr_id {
            return attr;
        }
        attr = (*attr).next;
    }
    return ::core::ptr::null_mut::<lxb_html_token_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_clean_noi(mut token: *mut lxb_html_token_t) {
    lxb_html_token_clean(token);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_create_eof_noi(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_t {
    return lxb_html_token_create_eof(dobj);
}
unsafe extern "C" fn run_static_initializers() {
    rep_len = (::core::mem::size_of::<[lxb_char_t; 4]>() as usize)
        .wrapping_sub(1 as usize) as ::core::ffi::c_uint;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
