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
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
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
pub type lxb_tag_id_t = uintptr_t;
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
pub type lxb_html_token_type_t = ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_error_t {
    pub id: lxb_html_tree_error_id_t,
    pub line: size_t,
    pub column: size_t,
    pub length: size_t,
}
static mut unknown: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut errors: [lexbor_str_t; 42] = [lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
}; 42];
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_error_add(
    mut parse_errors: *mut lexbor_array_obj_t,
    mut token: *mut lxb_html_token_t,
    mut id: lxb_html_tree_error_id_t,
) -> *mut lxb_html_tree_error_t {
    if php_zend_type_core::ptr_is_absent(parse_errors.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tree_error_t>();
    }
    let mut entry: *mut lxb_html_tree_error_t = lexbor_array_obj_push(parse_errors)
        as *mut lxb_html_tree_error_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tree_error_t>();
    }
    (*entry).id = id;
    (*entry).line = (*token).line;
    (*entry).column = (*token).column;
    (*entry).length = (*token).end.offset_from((*token).begin) as ::core::ffi::c_long
        as size_t;
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_error_to_string(
    mut id: lxb_html_tree_error_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if id as usize
        >= (::core::mem::size_of::<[lexbor_str_t; 42]>() as usize)
            .wrapping_div(::core::mem::size_of::<lexbor_str_t>() as usize)
    {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = unknown.length;
        }
        return unknown.data;
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = errors[id as usize].length;
    }
    return errors[id as usize].data;
}
unsafe extern "C" fn run_static_initializers() {
    unknown = lexbor_str_t {
        data: b"unknown error\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    errors = [
        lexbor_str_t {
            data: b"unexpected token\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected closed token\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"null character\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected character token\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected token in initial mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"bad doctype token in initial mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in before html mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected closed token in before html mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 44]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in before head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected closed token in before head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 44]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"non void html element start tag with trailing solidus\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 54]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"head token in head mode\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected closed token in head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"template closed token without opening in head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 51]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"template element is not current in head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in head noscript mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token after head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"head token after head mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in body mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"bad ending open elements is wrong\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"open elements is wrong\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected element in open elements stack\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing element in open elements stack\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"no body element in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing element in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected element in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected element in active formatting stack\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 46]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected end of file\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"characters in table text\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in table mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in select mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token after body mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token in frameset mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token after frameset mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"doctype token foreign content mode\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"select in scope\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"fragment parsing select in context parse input\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 47]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"fragment parsing select in context parse select\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 48]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"hr parsing select option optgroup in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"option parsing option in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"optgroup parsing option optgroup in scope\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
