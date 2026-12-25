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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut lexbor_hash_insert_raw: *const lexbor_hash_insert_t;
    static mut lexbor_hash_insert_lower: *const lexbor_hash_insert_t;
    static mut lexbor_hash_search_raw: *const lexbor_hash_search_t;
    static mut lexbor_hash_search_lower: *const lexbor_hash_search_t;
    fn lexbor_hash_insert(
        hash: *mut lexbor_hash_t,
        insert: *const lexbor_hash_insert_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_hash_search(
        hash: *mut lexbor_hash_t,
        search: *const lexbor_hash_search_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_realloc(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        new_size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_copy(
        dest: *mut lexbor_str_t,
        target: *const lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_data_ncmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_shs_entry_get_static(
        tree: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        size: size_t,
    ) -> *const lexbor_shs_entry_t;
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
    fn lxb_ns_prefix_append(
        hash: *mut lexbor_hash_t,
        prefix: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_prefix_data_t;
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
    fn lxb_dom_node_interface_copy(
        dst: *mut lxb_dom_node_t,
        src: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> lxb_status_t;
    fn lxb_ns_append(
        hash: *mut lexbor_hash_t,
        link: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_data_t;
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
pub struct lexbor_hash_search {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
}
pub type lexbor_hash_cmp_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, *const lxb_char_t, size_t) -> bool,
>;
pub type lexbor_hash_id_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
>;
pub type lexbor_hash_search_t = lexbor_hash_search;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_insert {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
    pub copy: lexbor_hash_copy_f,
}
pub type lexbor_hash_copy_f = Option<
    unsafe extern "C" fn(
        *mut lexbor_hash_t,
        *mut lexbor_hash_entry_t,
        *const lxb_char_t,
        size_t,
    ) -> lxb_status_t,
>;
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
pub type lexbor_hash_insert_t = lexbor_hash_insert;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_ns_prefix_id_t = uintptr_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_data_t {
    pub entry: lexbor_hash_entry_t,
    pub ns_id: lxb_ns_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_prefix_data_t {
    pub entry: lexbor_hash_entry_t,
    pub prefix_id: lxb_ns_prefix_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub type lxb_tag_id_t = uintptr_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: ::core::ffi::c_ulong = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_mraw_data_size(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return *((data as *mut uint8_t)
        .offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        (LEXBOR_MEM_ALIGN_STEP as usize)
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut size_t);
}
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}
#[inline]
unsafe extern "C" fn lexbor_str_size(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_mraw_data_size((*str).data as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_owner(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_t {
    return (*(document as *mut lxb_dom_node_t)).owner_document;
}
#[inline]
unsafe extern "C" fn lxb_dom_attr_local_name(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    data = lxb_dom_attr_data_by_id(
        (*(*attr).node.owner_document).attrs,
        (*attr).node.local_name as lxb_dom_attr_id_t,
    );
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[inline]
unsafe extern "C" fn lxb_dom_attr_value(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*(*attr).value).length;
    }
    return (*(*attr).value).data;
}
static mut lxb_dom_attr_res_data_default: [lxb_dom_attr_data_t; 37] = unsafe {
    [
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#undef\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"active\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_ACTIVE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"alt\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_ALT as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"charset\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_CHARSET as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"checked\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_CHECKED as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"class\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_CLASS as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"color\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_COLOR as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"content\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_CONTENT as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dir\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_DIR as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"disabled\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_DISABLED as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"face\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_FACE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"focus\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_FOCUS as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"for\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_FOR as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"height\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_HEIGHT as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"hover\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_HOVER as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"href\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_HREF as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"html\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_HTML as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"http-equiv\0\0\0\0\0\0\0"),
                },
                length: 10 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_HTTP_EQUIV as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"id\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_ID as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"is\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_IS as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"maxlength\0\0\0\0\0\0\0\0"),
                },
                length: 9 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_MAXLENGTH as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"multiple\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_MULTIPLE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"placeholder\0\0\0\0\0\0"),
                },
                length: 11 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_PLACEHOLDER as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"pool\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_POOL as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"public\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_PUBLIC as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"readonly\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_READONLY as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"required\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_REQUIRED as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"scheme\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SCHEME as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"selected\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SELECTED as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"size\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SIZE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"slot\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SLOT as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"src\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SRC as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"style\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_STYLE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"system\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_SYSTEM as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"title\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_TITLE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"type\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_TYPE as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_dom_attr_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed_0 {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"width\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            attr_id: LXB_DOM_ATTR_WIDTH as ::core::ffi::c_int as lxb_dom_attr_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
    ]
};
static mut lxb_dom_attr_res_shs_data: [lexbor_shs_entry_t; 40] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 40];
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_interface_create(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_attr_t {
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    attr = lexbor_mraw_calloc(
        (*document).mraw,
        ::core::mem::size_of::<lxb_dom_attr_t>() as size_t,
    ) as *mut lxb_dom_attr_t;
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    let mut node: *mut lxb_dom_node_t = attr as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_dom_document_owner(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_ATTRIBUTE;
    return attr;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut attr: *const lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    let mut current_block: u64;
    let mut new: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    new = lxb_dom_attr_interface_create(document);
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    (*new).node.ns = (*attr).node.ns;
    if document == (*attr).node.owner_document {
        (*new).qualified_name = (*attr).qualified_name;
        current_block = 12349973810996921269;
    } else {
        data = lxb_dom_attr_data_by_id(
            (*(*attr).node.owner_document).attrs,
            (*attr).qualified_name,
        );
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            current_block = 17908261745894842203;
        } else if (*data).attr_id
            < LXB_DOM_ATTR__LAST_ENTRY as ::core::ffi::c_int as lxb_dom_attr_id_t
        {
            (*new).qualified_name = (*attr).qualified_name;
            current_block = 12349973810996921269;
        } else {
            data = lxb_dom_attr_qualified_name_append(
                (*document).attrs,
                lexbor_hash_entry_str(&raw const (*data).entry),
                (*data).entry.length,
            );
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                current_block = 17908261745894842203;
            } else {
                (*new).qualified_name = data as lxb_dom_attr_id_t;
                current_block = 12349973810996921269;
            }
        }
    }
    match current_block {
        12349973810996921269 => {
            if !(lxb_dom_node_interface_copy(
                &raw mut (*new).node,
                &raw const (*attr).node,
                true_0 != 0,
            ) != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            {
                if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
                    return new;
                }
                (*new).value = lexbor_mraw_calloc(
                    (*document).mraw,
                    ::core::mem::size_of::<lexbor_str_t>() as size_t,
                ) as *mut lexbor_str_t;
                if php_zend_type_core::ptr_is_present((*new).value.is_null()) {
                    if !lexbor_str_copy((*new).value, (*attr).value, (*document).text)
                        .is_null()
                    {
                        return new;
                    }
                }
            }
        }
        _ => {}
    }
    return lxb_dom_attr_interface_destroy(new);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_interface_destroy(
    mut attr: *mut lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    let mut value: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
        .owner_document;
    value = (*attr).value;
    lxb_dom_node_interface_destroy(attr as *mut lxb_dom_node_t);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        if php_zend_type_core::ptr_is_present((*value).data.is_null()) {
            lexbor_mraw_free((*doc).text, (*value).data as *mut ::core::ffi::c_void);
        }
        lexbor_mraw_free((*doc).mraw, value as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<lxb_dom_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_set_name(
    mut attr: *mut lxb_dom_attr_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
    mut to_lowercase: bool,
) -> lxb_status_t {
    let mut data: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
        lxb_dom_attr_data_t,
    >();
    let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
        .owner_document;
    data = lxb_dom_attr_local_name_append((*doc).attrs, name, length);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*attr).node.local_name = (*data).attr_id as uintptr_t;
    if to_lowercase as ::core::ffi::c_int == false_0 {
        data = lxb_dom_attr_qualified_name_append((*doc).attrs, name, length);
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*attr).qualified_name = data as lxb_dom_attr_id_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_set_name_ns(
    mut attr: *mut lxb_dom_attr_t,
    mut link: *const lxb_char_t,
    mut link_length: size_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut to_lowercase: bool,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut ns_data: *const lxb_ns_data_t = ::core::ptr::null::<lxb_ns_data_t>();
    let mut data: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
        lxb_dom_attr_data_t,
    >();
    let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
        .owner_document;
    ns_data = lxb_ns_append((*doc).ns, link, link_length);
    if php_zend_type_core::ptr_is_absent(ns_data.is_null())
        || (*ns_data).ns_id == LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t
    {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    (*attr).node.ns = (*ns_data).ns_id as uintptr_t;
    p = memchr(name as *const ::core::ffi::c_void, ':' as i32, name_length)
        as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return lxb_dom_attr_set_name(attr, name, name_length, to_lowercase);
    }
    length = p.offset_from(name) as ::core::ffi::c_long as size_t;
    data = lxb_dom_attr_local_name_append(
        (*doc).attrs,
        name.offset(length.wrapping_add(1 as size_t) as isize) as *const lxb_char_t,
        name_length.wrapping_sub(length.wrapping_add(1 as size_t)),
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*attr).node.local_name = data as lxb_dom_attr_id_t as uintptr_t;
    data = lxb_dom_attr_qualified_name_append((*doc).attrs, name, name_length);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    (*attr).qualified_name = data as lxb_dom_attr_id_t;
    (*attr).node.prefix = lxb_ns_prefix_append((*doc).ns, name, length)
        as lxb_ns_prefix_id_t as uintptr_t;
    if php_zend_type_core::value_is_zero((*attr).node.prefix) {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_set_value(
    mut attr: *mut lxb_dom_attr_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
        .owner_document;
    if (*(*doc).node_cb).set_value.is_some() {
        status = (*(*doc).node_cb)
            .set_value
            .expect(
                "non-null function pointer",
            )(attr as *mut lxb_dom_node_t, value, value_len);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
        (*attr).value = lexbor_mraw_calloc(
            (*doc).mraw,
            ::core::mem::size_of::<lexbor_str_t>() as size_t,
        ) as *mut lexbor_str_t;
        if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    if (*(*attr).value).data.is_null() {
        lexbor_str_init((*attr).value, (*doc).text, value_len);
        if (*(*attr).value).data.is_null() {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    } else {
        (*(*attr).value).length = 0 as size_t;
        if lexbor_str_size((*attr).value) <= value_len {
            let mut tmp: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
            tmp = lexbor_str_realloc(
                (*attr).value,
                (*doc).text,
                value_len.wrapping_add(1 as size_t),
            );
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
    }
    memcpy(
        (*(*attr).value).data as *mut ::core::ffi::c_void,
        value as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(value_len),
    );
    *(*(*attr).value).data.offset(value_len as isize) = 0 as lxb_char_t;
    (*(*attr).value).length = value_len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_set_value_wo_copy(
    mut attr: *mut lxb_dom_attr_t,
    mut value: *mut lxb_char_t,
    mut value_len: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
        let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
            .owner_document;
        (*attr).value = lexbor_mraw_alloc(
            (*doc).mraw,
            ::core::mem::size_of::<lexbor_str_t>() as size_t,
        ) as *mut lexbor_str_t;
        if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    (*(*attr).value).data = value;
    (*(*attr).value).length = value_len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_set_existing_value(
    mut attr: *mut lxb_dom_attr_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
) -> lxb_status_t {
    return lxb_dom_attr_set_value(attr, value, value_len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_clone_name_value(
    mut attr_from: *mut lxb_dom_attr_t,
    mut attr_to: *mut lxb_dom_attr_t,
) -> lxb_status_t {
    let mut value: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    (*attr_to).node.local_name = (*attr_from).node.local_name;
    (*attr_to).qualified_name = (*attr_from).qualified_name;
    value = (*attr_from).value;
    if php_zend_type_core::ptr_is_present(value.is_null()) && php_zend_type_core::ptr_is_present((*value).data.is_null()) {
        return lxb_dom_attr_set_value(attr_to, (*value).data, (*value).length);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_compare(
    mut first: *mut lxb_dom_attr_t,
    mut second: *mut lxb_dom_attr_t,
) -> bool {
    if (*first).node.local_name == (*second).node.local_name
        && (*first).node.ns == (*second).node.ns
        && (*first).qualified_name == (*second).qualified_name
    {
        if php_zend_type_core::ptr_is_absent((*first).value.is_null()) {
            if php_zend_type_core::ptr_is_absent((*second).value.is_null()) {
                return true_0 != 0;
            }
            return false_0 != 0;
        }
        if php_zend_type_core::ptr_is_present((*second).value.is_null())
            && (*(*first).value).length == (*(*second).value).length
            && lexbor_str_data_ncmp(
                (*(*first).value).data,
                (*(*second).value).data,
                (*(*first).value).length,
            ) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_remove(mut attr: *mut lxb_dom_attr_t) {
    let mut element: *mut lxb_dom_element_t = (*attr).owner;
    let mut doc: *mut lxb_dom_document_t = (*(attr as *mut lxb_dom_node_t))
        .owner_document;
    if (*(*doc).node_cb).remove.is_some() {
        (*(*doc).node_cb)
            .remove
            .expect("non-null function pointer")(attr as *mut lxb_dom_node_t);
    }
    if (*element).attr_id == attr {
        (*element).attr_id = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    } else if (*element).attr_class == attr {
        (*element).attr_class = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    if php_zend_type_core::ptr_is_present((*attr).prev.is_null()) {
        (*(*attr).prev).next = (*attr).next;
    } else {
        (*element).first_attr = (*attr).next;
    }
    if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
        (*(*attr).next).prev = (*attr).prev;
    } else {
        (*element).last_attr = (*attr).prev;
    }
    (*attr).next = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    (*attr).prev = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    (*attr).owner = ::core::ptr::null_mut::<lxb_dom_element_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_local_name_append(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_dom_attr_data_t {
    let mut data: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
        lxb_dom_attr_data_t,
    >();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null_mut::<lxb_dom_attr_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_dom_attr_res_shs_data as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *mut lxb_dom_attr_data_t;
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_lower, name, length)
        as *mut lxb_dom_attr_data_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_data_t>();
    }
    (*data).attr_id = data as uintptr_t as lxb_dom_attr_id_t;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_qualified_name_append(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_dom_attr_data_t {
    let mut data: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
        lxb_dom_attr_data_t,
    >();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null_mut::<lxb_dom_attr_data_t>();
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_raw, name, length)
        as *mut lxb_dom_attr_data_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_data_t>();
    }
    (*data).attr_id = data as uintptr_t as lxb_dom_attr_id_t;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_data_undef() -> *const lxb_dom_attr_data_t {
    return (&raw const lxb_dom_attr_res_data_default as *const lxb_dom_attr_data_t)
        .offset(LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as isize)
        as *const lxb_dom_attr_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_data_by_id(
    mut hash: *mut lexbor_hash_t,
    mut attr_id: lxb_dom_attr_id_t,
) -> *const lxb_dom_attr_data_t {
    if attr_id >= LXB_DOM_ATTR__LAST_ENTRY as ::core::ffi::c_int as lxb_dom_attr_id_t {
        if attr_id == LXB_DOM_ATTR__LAST_ENTRY as ::core::ffi::c_int as lxb_dom_attr_id_t
        {
            return ::core::ptr::null::<lxb_dom_attr_data_t>();
        }
        return attr_id as *const lxb_dom_attr_data_t;
    }
    return (&raw const lxb_dom_attr_res_data_default as *const lxb_dom_attr_data_t)
        .offset(attr_id as isize) as *const lxb_dom_attr_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_data_by_local_name(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_dom_attr_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_dom_attr_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_dom_attr_res_shs_data as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_dom_attr_data_t;
    }
    return lexbor_hash_search(hash, lexbor_hash_search_lower, name, length)
        as *const lxb_dom_attr_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_data_by_qualified_name(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_dom_attr_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_dom_attr_data_t>();
    }
    entry = lexbor_shs_entry_get_static(
        &raw const lxb_dom_attr_res_shs_data as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_dom_attr_data_t;
    }
    return lexbor_hash_search(hash, lexbor_hash_search_raw, name, length)
        as *const lxb_dom_attr_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_qualified_name(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    if php_zend_type_core::value_is_nonzero((*attr).qualified_name) {
        data = lxb_dom_attr_data_by_id(
            (*(*attr).node.owner_document).attrs,
            (*attr).qualified_name,
        );
    } else {
        data = lxb_dom_attr_data_by_id(
            (*(*attr).node.owner_document).attrs,
            (*attr).node.local_name as lxb_dom_attr_id_t,
        );
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_local_name_noi(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_attr_local_name(attr, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_attr_value_noi(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_attr_value(attr, len);
}
unsafe extern "C" fn run_static_initializers() {
    lxb_dom_attr_res_shs_data = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 39 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"slot\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SLOT as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 2 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"active\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_ACTIVE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"html\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_HTML as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"href\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_HREF as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 4 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hover\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_HOVER as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 7 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"readonly\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_READONLY as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"disabled\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_DISABLED as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_COLOR as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"src\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SRC as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 8 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_REQUIRED as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"id\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_ID as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 11 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"system\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SYSTEM as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pool\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_POOL as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 13 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"placeholder\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_PLACEHOLDER as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"selected\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SELECTED as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"scheme\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SCHEME as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"http-equiv\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_HTTP_EQUIV as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"size\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_SIZE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 16 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_STYLE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"class\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_CLASS as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 17 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_WIDTH as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_HEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"focus\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_FOCUS as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 18 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"public\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_PUBLIC as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_CONTENT as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"is\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_IS as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_TYPE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"title\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_TITLE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"multiple\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_MULTIPLE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"for\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_FOR as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"face\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_FACE as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 22 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"alt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_ALT as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 23 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dir\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_DIR as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"charset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_CHARSET as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 26 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"maxlength\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_MAXLENGTH as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"checked\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_dom_attr_res_data_default
                as *const lxb_dom_attr_data_t)
                .offset(LXB_DOM_ATTR_CHECKED as ::core::ffi::c_int as isize)
                as *const lxb_dom_attr_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 30 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
