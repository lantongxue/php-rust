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
static mut unknown: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut errors: [lexbor_str_t; 49] = [lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
}; 49];
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_error_add(
    mut parse_errors: *mut lexbor_array_obj_t,
    mut pos: *const lxb_char_t,
    mut id: lxb_html_tokenizer_error_id_t,
) -> *mut lxb_html_tokenizer_error_t {
    if php_zend_type_core::ptr_is_absent(parse_errors.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tokenizer_error_t>();
    }
    let mut entry: *mut lxb_html_tokenizer_error_t = lexbor_array_obj_push(parse_errors)
        as *mut lxb_html_tokenizer_error_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tokenizer_error_t>();
    }
    (*entry).id = id;
    (*entry).pos = pos;
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_error_to_string(
    mut id: lxb_html_tokenizer_error_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if id as usize
        >= (::core::mem::size_of::<[lexbor_str_t; 49]>() as usize)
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
            data: b"abrupt closing of empty comment\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"abrupt doctype public identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"abrupt doctype system identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"absence of digits in numeric character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"cdata in html content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"character reference outside unicode range\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"control character in input stream\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"control character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"end tag with attributes\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"duplicate attribute\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"end tag with trailing solidus\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof before tag name\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof in cdata\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof in comment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof in doctype\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof in script html comment like text\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"eof in tag\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"incorrectly closed comment\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"incorrectly opened comment\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"invalid character sequence after doctype name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 46]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"invalid first character of tag name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing attribute value\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing doctype name\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing doctype public identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing doctype system identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing end tag name\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing quote before doctype public identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 47]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing quote before doctype system identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 47]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing semicolon after character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 44]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing whitespace after doctype public keyword\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 48]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing whitespace after doctype system keyword\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 48]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing whitespace before doctype name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing whitespace between attributes\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"missing whitespace between doctype public and system identifiers\0"
                as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 65]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"nested comment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"noncharacter character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"noncharacter in input stream\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"non void html element start tag with trailing solidus\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 54]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"null character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"surrogate character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"surrogate in input stream\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected character after doctype system identifier\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 53]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected character in attribute name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected character in unquoted attribute value\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected equals sign before attribute name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected null character\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected question mark instead of tag name\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unexpected solidus in tag\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        lexbor_str_t {
            data: b"unknown named character reference\0" as *const u8
                as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
