#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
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
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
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
pub type lxb_dom_attr_id_t = uintptr_t;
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
pub type lxb_html_token_attr_t = lxb_html_token_attr;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_create(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_attr_t {
    return lexbor_dobject_calloc(dobj) as *mut lxb_html_token_attr_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_clean(
    mut attr: *mut lxb_html_token_attr_t,
) {
    memset(
        attr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_attr_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_destroy(
    mut attr: *mut lxb_html_token_attr_t,
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_html_token_attr_t {
    return lexbor_dobject_free(dobj, attr as *mut ::core::ffi::c_void)
        as *mut lxb_html_token_attr_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_token_attr_name(
    mut attr: *mut lxb_html_token_attr_t,
    mut length: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*attr).name.is_null()) {
        if php_zend_type_core::ptr_is_present(length.is_null()) {
            *length = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(length.is_null()) {
        *length = (*(*attr).name).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*(*attr).name).entry);
}
