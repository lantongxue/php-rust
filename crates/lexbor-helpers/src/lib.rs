//! Canonical lexbor inline helpers, defined once.
//!
//! Every translated TU used to carry its own private copy of
//! these `static inline` helpers from lexbor html/dom headers.
//! TUs now `use` the single definition here instead. Only
//! helpers whose signature types are layout-identical across
//! TUs live here; tree/css/tokenizer helpers anchored on
//! per-TU struct definitions stay local and registered.
//!
//! This is an FFI quarantine crate, not a forbid(unsafe_code)
//! core: the bodies dereference raw pointers exactly like the
//! TU copies did. Layout types come from php-lexbor-layout.
//! Semantics are the majority TU body verbatim.

#![allow(non_camel_case_types, dead_code, non_snake_case)]

pub unsafe extern "C" fn lxb_html_document_original_ref(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_document_t {
    if (*(document as *mut lxb_dom_node_t)).owner_document
        != &raw mut (*document).dom_document
    {
        return (*(document as *mut lxb_dom_node_t)).owner_document;
    }
    return document as *mut lxb_dom_document_t;
}

pub unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}

pub unsafe extern "C" fn lxb_dom_document_owner(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_t {
    return (*(document as *mut lxb_dom_node_t)).owner_document;
}

pub unsafe extern "C" fn lxb_html_tag_is_void(mut tag_id: lxb_tag_id_t) -> bool {
    match tag_id {
        18 | 23 | 32 | 40 | 55 | 100 | 105 | 106 | 115 | 124 | 168 | 190 | 196 => {
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}

pub unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}

pub unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}

pub unsafe extern "C" fn lexbor_array_get(
    mut array: *mut lexbor_array_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return *(*array).list.offset(idx as isize);
}

pub unsafe extern "C" fn lexbor_array_length(mut array: *mut lexbor_array_t) -> size_t {
    return (*array).length;
}

pub unsafe extern "C" fn lexbor_mraw_data_size(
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

pub unsafe extern "C" fn lexbor_str_size(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_mraw_data_size((*str).data as *mut ::core::ffi::c_void);
}

pub unsafe extern "C" fn lexbor_mem_align(mut size: size_t) -> size_t {
    return if size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as size_t {
        size.wrapping_add(
            LEXBOR_MEM_ALIGN_STEP.wrapping_sub(size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP)),
        )
    } else {
        size
    };
}

pub unsafe extern "C" fn lxb_dom_attr_value(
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

pub unsafe extern "C" fn lxb_dom_document_create_text(
    mut document: *mut lxb_dom_document_t,
    mut len: size_t,
) -> *mut lxb_char_t {
    return lexbor_mraw_alloc(
        (*document).text,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(len),
    ) as *mut lxb_char_t;
}

pub unsafe extern "C" fn lxb_dom_document_destroy_interface(
    mut intrfc: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return (*(*(intrfc as *mut lxb_dom_node_t)).owner_document)
        .destroy_interface
        .expect("non-null function pointer")(intrfc);
}

pub unsafe extern "C" fn lxb_html_token_clean(mut token: *mut lxb_html_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
}

// support decls copied from TU definitions (round 114)
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LEXBOR_MEM_ALIGN_STEP: usize = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as usize;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub type lexbor_array_obj_t = php_lexbor_layout::LexborArrayObj;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_hash_entry_t = lexbor_hash_entry;
extern "C" {
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type lexbor_str_t = php_lexbor_layout::LexborStr;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_dom_attr_t = lxb_dom_attr;
pub type lxb_dom_document_t = lxb_dom_document;
pub type lxb_dom_node_t = lxb_dom_node;
pub type lxb_html_document_t = lxb_html_document;
pub type lxb_html_token_t = php_lexbor_layout::LxbHtmlToken<lxb_html_token_attr_t>;
pub type lxb_tag_id_t = uintptr_t;
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub type uint8_t = __uint8_t;
pub type lexbor_hash_entry = php_lexbor_layout::LexborHashEntry;
pub type lxb_dom_attr = php_lexbor_layout::LxbDomAttr<lxb_dom_document_t, php_lexbor_layout::LexborStr, lxb_dom_element_t>;
pub type lxb_dom_document = php_lexbor_layout::LxbDomDocument<lxb_dom_document_type_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode, lexbor_mraw_t, lexbor_hash_t, lxb_dom_document_css_t>;
pub type lxb_dom_node = php_lexbor_layout::LxbDomNode<lxb_dom_document_t>;
pub type lxb_html_document = php_lexbor_layout::LxbHtmlDocument<lxb_dom_document_t, lxb_html_head_element_t, lxb_html_body_element_t, lxb_html_document_parse_cb_t>;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
pub type uintptr_t = usize;
pub type __uint8_t = u8;
pub type lxb_dom_element_t = lxb_dom_element;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lexbor_mraw_t = php_lexbor_layout::LexborMraw;
pub type lexbor_hash_t = lexbor_hash;
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_document_parse_cb_t = php_lexbor_layout::LxbHtmlDocumentParseCb<lxb_html_tree_t, lxb_dom_node_t>;
pub type lxb_html_token_attr = php_lexbor_layout::LxbHtmlTokenAttr<lxb_dom_attr_data_t>;
pub type lxb_dom_element = php_lexbor_layout::LxbDomElement<lxb_dom_document_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode>;
pub type lxb_dom_document_type = php_lexbor_layout::LxbDomDocumentTypeOpaque;
pub type lexbor_hash = php_lexbor_layout::LexborHash;
pub type lxb_dom_document_css = php_lexbor_layout::LxbDomDocumentCssOpaque;
pub type lxb_html_head_element = php_lexbor_layout::LxbHtmlHeadElementOpaque;
pub type lxb_html_body_element = php_lexbor_layout::LxbHtmlBodyElementOpaque;
pub type lxb_html_tree_t = lxb_html_tree;
pub type lxb_dom_attr_data_t = php_lexbor_layout::LxbDomAttrData<lexbor_hash_entry_t>;
pub type lxb_html_tree = php_lexbor_layout::LxbHtmlTreeOpaque;
