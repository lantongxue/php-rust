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
pub struct lxb_dom_element {
    pub _unused: [u8; 0],
}
extern "C" {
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
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_copy(
        dest: *mut lexbor_str_t,
        target: *const lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_copy_to_with_null(
        str: *mut lexbor_str_t,
        buff: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
    fn lxb_dom_node_interface_copy(
        dst: *mut lxb_dom_node_t,
        src: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> lxb_status_t;
    fn lxb_dom_attr_data_by_id(
        hash: *mut lexbor_hash_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_attr_qualified_name_append(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_data_t;
    fn lxb_dom_attr_local_name_append(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_data_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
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
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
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
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_1 = 37;
pub const LXB_DOM_ATTR_WIDTH: C2RustUnnamed_1 = 36;
pub const LXB_DOM_ATTR_TYPE: C2RustUnnamed_1 = 35;
pub const LXB_DOM_ATTR_TITLE: C2RustUnnamed_1 = 34;
pub const LXB_DOM_ATTR_SYSTEM: C2RustUnnamed_1 = 33;
pub const LXB_DOM_ATTR_STYLE: C2RustUnnamed_1 = 32;
pub const LXB_DOM_ATTR_SRC: C2RustUnnamed_1 = 31;
pub const LXB_DOM_ATTR_SLOT: C2RustUnnamed_1 = 30;
pub const LXB_DOM_ATTR_SIZE: C2RustUnnamed_1 = 29;
pub const LXB_DOM_ATTR_SELECTED: C2RustUnnamed_1 = 28;
pub const LXB_DOM_ATTR_SCHEME: C2RustUnnamed_1 = 27;
pub const LXB_DOM_ATTR_REQUIRED: C2RustUnnamed_1 = 26;
pub const LXB_DOM_ATTR_READONLY: C2RustUnnamed_1 = 25;
pub const LXB_DOM_ATTR_PUBLIC: C2RustUnnamed_1 = 24;
pub const LXB_DOM_ATTR_POOL: C2RustUnnamed_1 = 23;
pub const LXB_DOM_ATTR_PLACEHOLDER: C2RustUnnamed_1 = 22;
pub const LXB_DOM_ATTR_MULTIPLE: C2RustUnnamed_1 = 21;
pub const LXB_DOM_ATTR_MAXLENGTH: C2RustUnnamed_1 = 20;
pub const LXB_DOM_ATTR_IS: C2RustUnnamed_1 = 19;
pub const LXB_DOM_ATTR_ID: C2RustUnnamed_1 = 18;
pub const LXB_DOM_ATTR_HTTP_EQUIV: C2RustUnnamed_1 = 17;
pub const LXB_DOM_ATTR_HTML: C2RustUnnamed_1 = 16;
pub const LXB_DOM_ATTR_HREF: C2RustUnnamed_1 = 15;
pub const LXB_DOM_ATTR_HOVER: C2RustUnnamed_1 = 14;
pub const LXB_DOM_ATTR_HEIGHT: C2RustUnnamed_1 = 13;
pub const LXB_DOM_ATTR_FOR: C2RustUnnamed_1 = 12;
pub const LXB_DOM_ATTR_FOCUS: C2RustUnnamed_1 = 11;
pub const LXB_DOM_ATTR_FACE: C2RustUnnamed_1 = 10;
pub const LXB_DOM_ATTR_DISABLED: C2RustUnnamed_1 = 9;
pub const LXB_DOM_ATTR_DIR: C2RustUnnamed_1 = 8;
pub const LXB_DOM_ATTR_CONTENT: C2RustUnnamed_1 = 7;
pub const LXB_DOM_ATTR_COLOR: C2RustUnnamed_1 = 6;
pub const LXB_DOM_ATTR_CLASS: C2RustUnnamed_1 = 5;
pub const LXB_DOM_ATTR_CHECKED: C2RustUnnamed_1 = 4;
pub const LXB_DOM_ATTR_CHARSET: C2RustUnnamed_1 = 3;
pub const LXB_DOM_ATTR_ALT: C2RustUnnamed_1 = 2;
pub const LXB_DOM_ATTR_ACTIVE: C2RustUnnamed_1 = 1;
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_1 = 0;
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn lxb_dom_document_create_text(
    mut document: *mut lxb_dom_document_t,
    mut len: size_t,
) -> *mut lxb_char_t {
    return lexbor_mraw_alloc(
        (*document).text,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(len),
    ) as *mut lxb_char_t;
}
#[inline]
unsafe extern "C" fn lxb_dom_document_destroy_text(
    mut document: *mut lxb_dom_document_t,
    mut text: *mut lxb_char_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_free((*document).text, text as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_owner(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_t {
    return (*(document as *mut lxb_dom_node_t)).owner_document;
}
#[inline]
unsafe extern "C" fn lxb_dom_document_type_name(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    static mut lxb_empty: [lxb_char_t; 1] = unsafe {
        ::core::mem::transmute::<[u8; 1], [lxb_char_t; 1]>(*b"\0")
    };
    data = lxb_dom_attr_data_by_id(
        (*(*doc_type).node.owner_document).attrs,
        (*doc_type).name,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null())
        || (*doc_type).name
            == LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t
    {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return &raw const lxb_empty as *const lxb_char_t;
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_type_public_id(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*doc_type).public_id.length;
    }
    return (*doc_type).public_id.data;
}
#[inline]
unsafe extern "C" fn lxb_dom_document_type_system_id(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*doc_type).system_id.length;
    }
    return (*doc_type).system_id.data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_interface_create(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_type_t {
    let mut element: *mut lxb_dom_document_type_t = ::core::ptr::null_mut::<
        lxb_dom_document_type_t,
    >();
    element = lexbor_mraw_calloc(
        (*document).mraw,
        ::core::mem::size_of::<lxb_dom_document_type_t>() as size_t,
    ) as *mut lxb_dom_document_type_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
    }
    let mut node: *mut lxb_dom_node_t = element as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_dom_document_owner(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_DOCUMENT_TYPE;
    (*element).name = LXB_DOM_ATTR_HTML as ::core::ffi::c_int as lxb_dom_attr_id_t;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut dtype: *const lxb_dom_document_type_t,
) -> *mut lxb_dom_document_type_t {
    let mut status: lxb_status_t = 0;
    let mut new: *mut lxb_dom_document_type_t = ::core::ptr::null_mut::<
        lxb_dom_document_type_t,
    >();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    new = lxb_dom_document_type_interface_create(document);
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
    }
    status = lxb_dom_node_interface_copy(
        &raw mut (*new).node,
        &raw const (*dtype).node,
        false_0 != 0,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_dom_document_type_interface_destroy(new);
    }
    if document == (*dtype).node.owner_document {
        (*new).name = (*dtype).name;
    } else {
        data = lxb_dom_attr_data_by_id(
            (*(*dtype).node.owner_document).attrs,
            (*dtype).name,
        );
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return lxb_dom_document_type_interface_destroy(new);
        }
        data = lxb_dom_attr_qualified_name_append(
            (*document).attrs,
            lexbor_hash_entry_str(&raw const (*data).entry),
            (*data).entry.length,
        );
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return lxb_dom_document_type_interface_destroy(new);
        }
        (*new).name = data as lxb_dom_attr_id_t;
    }
    if lexbor_str_copy(
            &raw mut (*new).public_id,
            &raw const (*dtype).public_id,
            (*document).text,
        )
        .is_null()
    {
        return lxb_dom_document_type_interface_destroy(new);
    }
    if lexbor_str_copy(
            &raw mut (*new).system_id,
            &raw const (*dtype).system_id,
            (*document).text,
        )
        .is_null()
    {
        return lxb_dom_document_type_interface_destroy(new);
    }
    return new;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_interface_destroy(
    mut document_type: *mut lxb_dom_document_type_t,
) -> *mut lxb_dom_document_type_t {
    let mut text: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    let mut public_id: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    let mut system_id: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    text = (*(*(document_type as *mut lxb_dom_node_t)).owner_document).text;
    public_id = (*document_type).public_id;
    system_id = (*document_type).system_id;
    lxb_dom_node_interface_destroy(document_type as *mut lxb_dom_node_t);
    lexbor_str_destroy(&raw mut public_id, text, false_0 != 0);
    lexbor_str_destroy(&raw mut system_id, text, false_0 != 0);
    return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_create(
    mut document: *mut lxb_dom_document_t,
    mut name: *const lxb_char_t,
    mut name_len: size_t,
    mut pub_0: *const lxb_char_t,
    mut pub_len: size_t,
    mut sys: *const lxb_char_t,
    mut sys_len: size_t,
    mut code: *mut lxb_dom_exception_code_t,
) -> *mut lxb_dom_document_type_t {
    let mut current_block: u64;
    let mut data: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
        lxb_dom_attr_data_t,
    >();
    let mut doctype: *mut lxb_dom_document_type_t = ::core::ptr::null_mut::<
        lxb_dom_document_type_t,
    >();
    if !lxb_dom_document_type_valid_name(name, name_len) {
        if php_zend_type_core::ptr_is_present(code.is_null()) {
            *code = LXB_DOM_EXCEPTION_INVALID_CHARACTER_ERR;
        }
        return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
    }
    doctype = lxb_dom_document_type_interface_create(document);
    if php_zend_type_core::ptr_is_present(doctype.is_null()) {
        data = lxb_dom_attr_local_name_append((*document).attrs, name, name_len);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            (*doctype).name = (*data).attr_id;
            if php_zend_type_core::ptr_is_present(pub_0.is_null()) && php_zend_type_core::value_is_nonzero(pub_len) {
                (*doctype).public_id.data = lxb_dom_document_create_text(
                    document,
                    pub_len.wrapping_add(1 as size_t),
                );
                if php_zend_type_core::ptr_is_absent((*doctype).public_id.data.is_null()) {
                    current_block = 174286710765549029;
                } else {
                    lexbor_str_copy_to_with_null(
                        &raw mut (*doctype).public_id,
                        pub_0,
                        pub_len,
                    );
                    current_block = 10599921512955367680;
                }
            } else {
                current_block = 10599921512955367680;
            }
            match current_block {
                174286710765549029 => {}
                _ => {
                    if php_zend_type_core::ptr_is_present(sys.is_null()) && php_zend_type_core::value_is_nonzero(sys_len) {
                        (*doctype).system_id.data = lxb_dom_document_create_text(
                            document,
                            sys_len.wrapping_add(1 as size_t),
                        );
                        if php_zend_type_core::ptr_is_absent((*doctype).system_id.data.is_null()) {
                            current_block = 174286710765549029;
                        } else {
                            lexbor_str_copy_to_with_null(
                                &raw mut (*doctype).system_id,
                                sys,
                                sys_len,
                            );
                            current_block = 17833034027772472439;
                        }
                    } else {
                        current_block = 17833034027772472439;
                    }
                    match current_block {
                        174286710765549029 => {}
                        _ => {
                            if php_zend_type_core::ptr_is_present(code.is_null()) {
                                *code = LXB_DOM_EXCEPTION_OK;
                            }
                            return doctype;
                        }
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(doctype.is_null()) && php_zend_type_core::ptr_is_present((*doctype).public_id.data.is_null()) {
        lxb_dom_document_destroy_text(document, (*doctype).public_id.data);
    }
    if php_zend_type_core::ptr_is_present(code.is_null()) {
        *code = LXB_DOM_EXCEPTION_ERR;
    }
    return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_valid_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> bool {
    let mut c: lxb_char_t = 0;
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(length) {
        return false_0 != 0;
    }
    end = name.offset(length as isize);
    while name < end {
        let fresh0 = name;
        name = name.offset(1);
        c = *fresh0;
        if c as ::core::ffi::c_int == 0x9 as ::core::ffi::c_int
            || c as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
            || c as ::core::ffi::c_int == 0xc as ::core::ffi::c_int
            || c as ::core::ffi::c_int == 0xd as ::core::ffi::c_int
            || c as ::core::ffi::c_int == 0x20 as ::core::ffi::c_int
            || php_zend_type_core::value_is_zero(c as ::core::ffi::c_int)
            || c as ::core::ffi::c_int == 0x3e as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_name_noi(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_document_type_name(doc_type, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_public_id_noi(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_document_type_public_id(doc_type, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_document_type_system_id_noi(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_document_type_system_id(doc_type, len);
}
