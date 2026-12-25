#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
pub type lxb_css_syntax_tokenizer_error_id_t = ::core::ffi::c_uint;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_BACOPO: lxb_css_syntax_tokenizer_error_id_t = 9;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_BACH: lxb_css_syntax_tokenizer_error_id_t = 8;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_NEINST: lxb_css_syntax_tokenizer_error_id_t = 7;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_WRESINUR: lxb_css_syntax_tokenizer_error_id_t = 6;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_QOINUR: lxb_css_syntax_tokenizer_error_id_t = 5;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINES: lxb_css_syntax_tokenizer_error_id_t = 4;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINUR: lxb_css_syntax_tokenizer_error_id_t = 3;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINST: lxb_css_syntax_tokenizer_error_id_t = 2;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINCO: lxb_css_syntax_tokenizer_error_id_t = 1;
pub const LXB_CSS_SYNTAX_TOKENIZER_ERROR_UNEOF: lxb_css_syntax_tokenizer_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_css_syntax_tokenizer_error_id_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_error_add(
    mut parse_errors: *mut lexbor_array_obj_t,
    mut pos: *const lxb_char_t,
    mut id: lxb_css_syntax_tokenizer_error_id_t,
) -> *mut lxb_css_syntax_tokenizer_error_t {
    if php_zend_type_core::ptr_is_absent(parse_errors.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_syntax_tokenizer_error_t>();
    }
    let mut entry: *mut lxb_css_syntax_tokenizer_error_t = ::core::ptr::null_mut::<
        lxb_css_syntax_tokenizer_error_t,
    >();
    entry = lexbor_array_obj_push(parse_errors) as *mut lxb_css_syntax_tokenizer_error_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_syntax_tokenizer_error_t>();
    }
    (*entry).id = id;
    (*entry).pos = pos;
    return entry;
}
