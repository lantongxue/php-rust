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
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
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
    fn lexbor_str_copy(
        dest: *mut lexbor_str_t,
        target: *const lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> *mut lxb_char_t;
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
    fn lxb_dom_node_interface_copy(
        dst: *mut lxb_dom_node_t,
        src: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> lxb_status_t;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: ::core::ffi::c_ulong = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as ::core::ffi::c_ulong;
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
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_character_data_interface_create(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_character_data_t {
    let mut element: *mut lxb_dom_character_data_t = ::core::ptr::null_mut::<
        lxb_dom_character_data_t,
    >();
    element = lexbor_mraw_calloc(
        (*document).mraw,
        ::core::mem::size_of::<lxb_dom_character_data_t>() as size_t,
    ) as *mut lxb_dom_character_data_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_character_data_t>();
    }
    let mut node: *mut lxb_dom_node_t = element as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_dom_document_owner(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_CHARACTER_DATA;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_character_data_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut ch_data: *const lxb_dom_character_data_t,
) -> *mut lxb_dom_character_data_t {
    let mut new: *mut lxb_dom_character_data_t = ::core::ptr::null_mut::<
        lxb_dom_character_data_t,
    >();
    new = lxb_dom_character_data_interface_create(document);
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_character_data_t>();
    }
    if lxb_dom_character_data_interface_copy(new, ch_data)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_dom_character_data_interface_destroy(new);
    }
    return new;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_character_data_interface_destroy(
    mut character_data: *mut lxb_dom_character_data_t,
) -> *mut lxb_dom_character_data_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut doc: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    let mut data: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    data = (*character_data).data;
    node = character_data as *mut lxb_dom_node_t;
    doc = (*node).owner_document;
    lxb_dom_node_interface_destroy(node);
    lexbor_str_destroy(&raw mut data, (*doc).text, false_0 != 0);
    return ::core::ptr::null_mut::<lxb_dom_character_data_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_character_data_interface_copy(
    mut dst: *mut lxb_dom_character_data_t,
    mut src: *const lxb_dom_character_data_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = lxb_dom_node_interface_copy(
        &raw mut (*dst).node,
        &raw const (*src).node,
        false_0 != 0,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*dst).data.length = 0 as size_t;
    if lexbor_str_copy(
            &raw mut (*dst).data,
            &raw const (*src).data,
            (*(*(dst as *mut lxb_dom_node_t)).owner_document).text,
        )
        .is_null()
    {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_character_data_replace(
    mut ch_data: *mut lxb_dom_character_data_t,
    mut data: *const lxb_char_t,
    mut len: size_t,
    mut offset: size_t,
    mut count: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*ch_data).data.data.is_null()) {
        lexbor_str_init(
            &raw mut (*ch_data).data,
            (*(*ch_data).node.owner_document).text,
            len,
        );
        if php_zend_type_core::ptr_is_absent((*ch_data).data.data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    } else if lexbor_str_size(&raw mut (*ch_data).data) < len {
        let mut data_0: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
        data_0 = lexbor_str_realloc(
            &raw mut (*ch_data).data,
            (*(*ch_data).node.owner_document).text,
            len.wrapping_add(1 as size_t),
        );
        if php_zend_type_core::ptr_is_absent(data_0.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    memcpy(
        (*ch_data).data.data as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(len),
    );
    *(*ch_data).data.data.offset(len as isize) = 0 as lxb_char_t;
    (*ch_data).data.length = len;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
