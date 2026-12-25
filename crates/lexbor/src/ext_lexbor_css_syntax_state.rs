#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_strtod_internal(
        start: *const lxb_char_t,
        length: size_t,
        exp: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn lexbor_str_data_casecmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
    fn lxb_css_syntax_codepoint_to_ascii(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        cp: lxb_codepoint_t,
    );
    fn lxb_css_syntax_tokenizer_error_add(
        parse_errors: *mut lexbor_array_obj_t,
        pos: *const lxb_char_t,
        id: lxb_css_syntax_tokenizer_error_id_t,
    ) -> *mut lxb_css_syntax_tokenizer_error_t;
    static lexbor_str_res_map_hex: [lxb_char_t; 256];
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_codepoint_t = uint32_t;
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
pub struct lxb_css_syntax_tokenizer {
    pub tokens: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub mraw: *mut lexbor_mraw_t,
    pub first: *mut lxb_css_syntax_token_t,
    pub last: *mut lxb_css_syntax_token_t,
    pub in_begin: *const lxb_char_t,
    pub in_end: *const lxb_char_t,
    pub in_p: *const lxb_char_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub offset: size_t,
    pub opt: ::core::ffi::c_uint,
    pub status: lxb_status_t,
    pub with_comment: bool,
    pub with_unicode_range: bool,
}
pub type lxb_css_syntax_token_t = lxb_css_syntax_token;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token {
    pub types: lxb_css_syntax_token_u,
    pub type_0: lxb_css_syntax_token_type_t,
    pub offset: uintptr_t,
    pub cloned: bool,
    pub next: *mut lxb_css_syntax_token_t,
}
pub type lxb_css_syntax_token_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_SYNTAX_TOKEN__LAST_ENTRY: lxb_css_syntax_token_type_t = 29;
pub const LXB_CSS_SYNTAX_TOKEN__END: lxb_css_syntax_token_type_t = 28;
pub const LXB_CSS_SYNTAX_TOKEN__TERMINATED: lxb_css_syntax_token_type_t = 28;
pub const LXB_CSS_SYNTAX_TOKEN__EOF: lxb_css_syntax_token_type_t = 27;
pub const LXB_CSS_SYNTAX_TOKEN_RC_BRACKET: lxb_css_syntax_token_type_t = 26;
pub const LXB_CSS_SYNTAX_TOKEN_LC_BRACKET: lxb_css_syntax_token_type_t = 25;
pub const LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS: lxb_css_syntax_token_type_t = 24;
pub const LXB_CSS_SYNTAX_TOKEN_L_PARENTHESIS: lxb_css_syntax_token_type_t = 23;
pub const LXB_CSS_SYNTAX_TOKEN_RS_BRACKET: lxb_css_syntax_token_type_t = 22;
pub const LXB_CSS_SYNTAX_TOKEN_LS_BRACKET: lxb_css_syntax_token_type_t = 21;
pub const LXB_CSS_SYNTAX_TOKEN_COMMA: lxb_css_syntax_token_type_t = 20;
pub const LXB_CSS_SYNTAX_TOKEN_SEMICOLON: lxb_css_syntax_token_type_t = 19;
pub const LXB_CSS_SYNTAX_TOKEN_COLON: lxb_css_syntax_token_type_t = 18;
pub const LXB_CSS_SYNTAX_TOKEN_CDC: lxb_css_syntax_token_type_t = 17;
pub const LXB_CSS_SYNTAX_TOKEN_CDO: lxb_css_syntax_token_type_t = 16;
pub const LXB_CSS_SYNTAX_TOKEN_PERCENTAGE: lxb_css_syntax_token_type_t = 15;
pub const LXB_CSS_SYNTAX_TOKEN_NUMBER: lxb_css_syntax_token_type_t = 14;
pub const LXB_CSS_SYNTAX_TOKEN_UNICODE_RANGE: lxb_css_syntax_token_type_t = 13;
pub const LXB_CSS_SYNTAX_TOKEN_DELIM: lxb_css_syntax_token_type_t = 12;
pub const LXB_CSS_SYNTAX_TOKEN_DIMENSION: lxb_css_syntax_token_type_t = 11;
pub const LXB_CSS_SYNTAX_TOKEN_WHITESPACE: lxb_css_syntax_token_type_t = 10;
pub const LXB_CSS_SYNTAX_TOKEN_COMMENT: lxb_css_syntax_token_type_t = 9;
pub const LXB_CSS_SYNTAX_TOKEN_BAD_URL: lxb_css_syntax_token_type_t = 8;
pub const LXB_CSS_SYNTAX_TOKEN_URL: lxb_css_syntax_token_type_t = 7;
pub const LXB_CSS_SYNTAX_TOKEN_BAD_STRING: lxb_css_syntax_token_type_t = 6;
pub const LXB_CSS_SYNTAX_TOKEN_STRING: lxb_css_syntax_token_type_t = 5;
pub const LXB_CSS_SYNTAX_TOKEN_HASH: lxb_css_syntax_token_type_t = 4;
pub const LXB_CSS_SYNTAX_TOKEN_AT_KEYWORD: lxb_css_syntax_token_type_t = 3;
pub const LXB_CSS_SYNTAX_TOKEN_FUNCTION: lxb_css_syntax_token_type_t = 2;
pub const LXB_CSS_SYNTAX_TOKEN_IDENT: lxb_css_syntax_token_type_t = 1;
pub const LXB_CSS_SYNTAX_TOKEN_UNDEF: lxb_css_syntax_token_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union lxb_css_syntax_token_u {
    pub base: lxb_css_syntax_token_base_t,
    pub comment: lxb_css_syntax_token_comment_t,
    pub number: lxb_css_syntax_token_number_t,
    pub dimension: lxb_css_syntax_token_dimension_t,
    pub percentage: lxb_css_syntax_token_percentage_t,
    pub hash: lxb_css_syntax_token_hash_t,
    pub string: lxb_css_syntax_token_string_t,
    pub bad_string: lxb_css_syntax_token_bad_string_t,
    pub delim: lxb_css_syntax_token_delim_t,
    pub unicode_range: lxb_css_syntax_token_unicode_range_t,
    pub lparenthesis: lxb_css_syntax_token_l_parenthesis_t,
    pub rparenthesis: lxb_css_syntax_token_r_parenthesis_t,
    pub cdc: lxb_css_syntax_token_cdc_t,
    pub function: lxb_css_syntax_token_function_t,
    pub ident: lxb_css_syntax_token_ident_t,
    pub url: lxb_css_syntax_token_url_t,
    pub bad_url: lxb_css_syntax_token_bad_url_t,
    pub at_keyword: lxb_css_syntax_token_at_keyword_t,
    pub whitespace: lxb_css_syntax_token_whitespace_t,
    pub terminated: lxb_css_syntax_token_terminated_t,
}
pub type lxb_css_syntax_token_terminated_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_base_t = lxb_css_syntax_token_base;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_base {
    pub begin: *const lxb_char_t,
    pub length: size_t,
    pub user_id: uintptr_t,
}
pub type lxb_css_syntax_token_whitespace_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_string_t = lxb_css_syntax_token_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_string {
    pub base: lxb_css_syntax_token_base_t,
    pub data: *const lxb_char_t,
    pub length: size_t,
}
pub type lxb_css_syntax_token_at_keyword_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_bad_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_ident_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_function_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_cdc_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_r_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_l_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_unicode_range_t = lxb_css_syntax_token_unicode_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_unicode_range {
    pub base: lxb_css_syntax_token_base_t,
    pub start: lxb_codepoint_t,
    pub end: lxb_codepoint_t,
}
pub type lxb_css_syntax_token_delim_t = lxb_css_syntax_token_delim;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_delim {
    pub base: lxb_css_syntax_token_base_t,
    pub character: lxb_codepoint_t,
}
pub type lxb_css_syntax_token_bad_string_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_hash_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_percentage_t = lxb_css_syntax_token_number_t;
pub type lxb_css_syntax_token_number_t = lxb_css_syntax_token_number;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_number {
    pub base: lxb_css_syntax_token_base_t,
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub have_sign: bool,
}
pub type lxb_css_syntax_token_dimension_t = lxb_css_syntax_token_dimension;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_dimension {
    pub num: lxb_css_syntax_token_number_t,
    pub str_0: lxb_css_syntax_token_string_t,
}
pub type lxb_css_syntax_token_comment_t = lxb_css_syntax_token_string_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
pub type lxb_css_syntax_tokenizer_t = lxb_css_syntax_tokenizer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_css_syntax_tokenizer_error_id_t,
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LEXBOR_STR_RES_SLIP: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const LXB_CSS_SYNTAX_RES_NAME_START: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut lxb_css_syntax_res_name_map: [lxb_char_t; 256] = [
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
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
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
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0,
];
pub const LXB_CSS_SYNTAX_ERROR_CODEPOINT: ::core::ffi::c_int = 0x1fffff
    as ::core::ffi::c_int;
static mut lxb_css_syntax_replacement_length: size_t = 3 as size_t;
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_valid_escape(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    if *data as ::core::ffi::c_int == 0x5c as ::core::ffi::c_int {
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end
            || *data as ::core::ffi::c_int != 0xa as ::core::ffi::c_int
                && *data as ::core::ffi::c_int != 0xc as ::core::ffi::c_int
                && *data as ::core::ffi::c_int != 0xd as ::core::ffi::c_int
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_non_ascii(mut cp: lxb_codepoint_t) -> bool {
    if cp <= 0x2040 as lxb_codepoint_t {
        if cp <= 0xf6 as lxb_codepoint_t {
            if cp >= 0xb7 as lxb_codepoint_t && cp <= 0xb7 as lxb_codepoint_t {
                return true_0 != 0
            } else if cp >= 0xc0 as lxb_codepoint_t {
                if cp <= 0xd6 as lxb_codepoint_t {
                    return true_0 != 0
                } else if cp >= 0xd8 as lxb_codepoint_t {
                    return true_0 != 0
                }
            }
        } else if cp >= 0xf8 as lxb_codepoint_t {
            if cp <= 0x1fff as lxb_codepoint_t {
                if cp <= 0x37d as lxb_codepoint_t {
                    return true_0 != 0
                } else if cp >= 0x37f as lxb_codepoint_t {
                    return true_0 != 0
                }
            } else if cp >= 0x200c as lxb_codepoint_t {
                if cp <= 0x200d as lxb_codepoint_t {
                    return true_0 != 0
                } else if cp >= 0x203f as lxb_codepoint_t {
                    return true_0 != 0
                }
            }
        }
    } else if cp >= 0x2070 as lxb_codepoint_t {
        if cp <= 0xd7ff as lxb_codepoint_t {
            if cp <= 0x218f as lxb_codepoint_t {
                return true_0 != 0
            } else if cp >= 0x2c00 as lxb_codepoint_t {
                if cp <= 0x2fef as lxb_codepoint_t {
                    return true_0 != 0
                } else if cp >= 0x3001 as lxb_codepoint_t {
                    return true_0 != 0
                }
            }
        } else if cp >= 0xf900 as lxb_codepoint_t {
            if cp <= 0xfffd as lxb_codepoint_t {
                if cp <= 0xfdcf as lxb_codepoint_t {
                    return true_0 != 0
                } else if cp >= 0xfdf0 as lxb_codepoint_t {
                    return true_0 != 0
                }
            } else if cp >= 0x10000 as lxb_codepoint_t {
                if cp <= 0x10ffff as lxb_codepoint_t {
                    return true_0 != 0;
                }
            }
        }
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_start_ident_utf_8_80(
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    let mut cp: lxb_codepoint_t = 0;
    cp = lxb_css_syntax_state_decode_utf_8_up_80(data, end);
    if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
        return true_0 != 0;
    }
    return lxb_css_syntax_state_non_ascii(cp);
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_string_realloc(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut upto: size_t,
) -> lxb_status_t {
    let mut len: size_t = (*tkz).pos.offset_from((*tkz).start) as ::core::ffi::c_long
        as size_t;
    let mut size: size_t = ((*tkz).end.offset_from((*tkz).start) as ::core::ffi::c_long
        as size_t)
        .wrapping_add(upto);
    let mut tmp: *mut lxb_char_t = lexbor_realloc(
        (*tkz).start as *mut ::core::ffi::c_void,
        size,
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return (*tkz).status;
    }
    (*tkz).start = tmp;
    (*tkz).pos = tmp.offset(len as isize);
    (*tkz).end = tmp.offset(size as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_string_append(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if (*tkz).end.offset_from((*tkz).pos) as ::core::ffi::c_long as size_t <= length {
        if lxb_css_syntax_string_realloc(tkz, length.wrapping_add(1024 as size_t))
            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
        {
            return (*tkz).status;
        }
    }
    memcpy(
        (*tkz).pos as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        length,
    );
    (*tkz).pos = (*tkz).pos.offset(length as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_string_term(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    if (*tkz).pos >= (*tkz).end as *mut lxb_char_t {
        if lxb_css_syntax_string_realloc(tkz, 1024 as size_t)
            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
        {
            return (*tkz).status;
        }
    }
    *(*tkz).pos = 0 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_string_set(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
) -> *const lxb_char_t {
    if lxb_css_syntax_state_string_term(tkz)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return ::core::ptr::null::<lxb_char_t>();
    }
    let ref mut fresh0 = (*(token as *mut lxb_css_syntax_token_string_t)).data;
    *fresh0 = (*tkz).start;
    (*(token as *mut lxb_css_syntax_token_string_t)).length = (*tkz)
        .pos
        .offset_from((*tkz).start) as ::core::ffi::c_long as size_t;
    (*tkz).pos = (*tkz).start;
    return data;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_dimension_set(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
) -> *const lxb_char_t {
    if lxb_css_syntax_state_string_term(tkz)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return ::core::ptr::null::<lxb_char_t>();
    }
    let ref mut fresh10 = (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data;
    *fresh10 = (*tkz).start;
    (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length = (*tkz)
        .pos
        .offset_from((*tkz).start) as ::core::ffi::c_long as size_t;
    (*tkz).pos = (*tkz).start;
    return data;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_delim_set(
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut ch: lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_DELIM;
    (*(token as *mut lxb_css_syntax_token_delim_t)).character = ch as lxb_codepoint_t;
    (*(token as *mut lxb_css_syntax_token_base_t)).length = 1 as size_t;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_state_delim_set_cp(
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut cp: lxb_codepoint_t = 0;
    if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh11 = data;
        data = data.offset(1);
        cp = *fresh11 as lxb_codepoint_t;
    } else {
        cp = lxb_css_syntax_state_decode_utf_8_up_80(&raw mut data, end);
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_DELIM;
    (*(token as *mut lxb_css_syntax_token_delim_t)).character = cp;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_delim(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    lxb_css_syntax_state_delim_set(token, data, *data);
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_comment(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut failed: bool = false;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    data = data.offset(1 as ::core::ffi::c_int as isize);
    if data >= end || *data as ::core::ffi::c_int != 0x2a as ::core::ffi::c_int {
        return lxb_css_syntax_state_delim_set(
            token,
            data.offset(-(1 as ::core::ffi::c_int as isize)),
            '/' as i32 as lxb_char_t,
        );
    }
    data = data.offset(1);
    begin = data;
    failed = true_0 != 0;
    loop {
        if !(data < end) {
            current_block = 479107131381816815;
            break;
        }
        match *data as ::core::ffi::c_int {
            42 => {
                data = data.offset(1 as ::core::ffi::c_int as isize);
                if data >= end {
                    if data.offset_from(begin) as ::core::ffi::c_long
                        > 0 as ::core::ffi::c_long
                    {
                        let mut status: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            data.offset_from(begin) as ::core::ffi::c_long as size_t,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    current_block = 12849489945732768636;
                    break;
                } else {
                    if !(*data as ::core::ffi::c_int == 0x2f as ::core::ffi::c_int) {
                        continue;
                    }
                    if data.offset_from(begin) as ::core::ffi::c_long
                        - 1 as ::core::ffi::c_long > 0 as ::core::ffi::c_long
                    {
                        let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            (data.offset_from(begin) as ::core::ffi::c_long
                                - 1 as ::core::ffi::c_long) as size_t,
                        );
                        if status_0
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    data = data.offset(1 as ::core::ffi::c_int as isize);
                    failed = false_0 != 0;
                    current_block = 12849489945732768636;
                    break;
                }
            }
            13 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long > 0 as ::core::ffi::c_long
                {
                    let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        (data.offset_from(begin) as ::core::ffi::c_long
                            + 1 as ::core::ffi::c_long) as size_t,
                    );
                    if status_1 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                if data.offset(1 as ::core::ffi::c_int as isize) < end
                    && *data.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                {
                    data = data.offset(1 as ::core::ffi::c_int as isize);
                }
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            12 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long > 0 as ::core::ffi::c_long
                {
                    let mut status_2: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        (data.offset_from(begin) as ::core::ffi::c_long
                            + 1 as ::core::ffi::c_long) as size_t,
                    );
                    if status_2 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            0 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_3: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_3 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                    let mut status_4: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                            as *const lxb_char_t,
                        lxb_css_syntax_replacement_length,
                    );
                    if status_4 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {
                if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                    let mut _bad: *const lxb_char_t = data;
                    let mut cp: lxb_codepoint_t = lxb_css_syntax_state_decode_utf_8_up_80(
                        &raw mut data,
                        end,
                    );
                    if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                        if _bad.offset_from(begin) as ::core::ffi::c_long
                            > 0 as ::core::ffi::c_long
                        {
                            let mut status_5: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                begin,
                                _bad.offset_from(begin) as ::core::ffi::c_long as size_t,
                            );
                            if status_5
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                            let mut status_6: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                    as *const lxb_char_t,
                                lxb_css_syntax_replacement_length,
                            );
                            if status_6
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        begin = data;
                    }
                    continue;
                }
            }
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
    }
    match current_block {
        479107131381816815 => {
            if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long)
            {
                let mut status_7: lxb_status_t = lxb_css_syntax_string_append(
                    tkz,
                    begin,
                    data.offset_from(begin) as ::core::ffi::c_long as size_t,
                );
                if status_7 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
        }
        _ => {}
    }
    if failed {
        lxb_css_syntax_tokenizer_error_add(
            (*tkz).parse_errors,
            data,
            LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINCO,
        );
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_COMMENT;
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_whitespace(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    begin = data;
    loop {
        match *data as ::core::ffi::c_int {
            13 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long > 0 as ::core::ffi::c_long
                {
                    let mut status: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        (data.offset_from(begin) as ::core::ffi::c_long
                            + 1 as ::core::ffi::c_long) as size_t,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                if data.offset(1 as ::core::ffi::c_int as isize) < end
                    && *data.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                {
                    data = data.offset(1 as ::core::ffi::c_int as isize);
                }
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            12 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long > 0 as ::core::ffi::c_long
                {
                    let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        (data.offset_from(begin) as ::core::ffi::c_long
                            + 1 as ::core::ffi::c_long) as size_t,
                    );
                    if status_0 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            9 | 32 | 10 => {}
            _ => {
                break;
            }
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if !(data < end) {
            break;
        }
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_WHITESPACE;
    if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long) {
        let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
            tkz,
            begin,
            data.offset_from(begin) as ::core::ffi::c_long as size_t,
        );
        if status_1 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_string(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut mark: lxb_char_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut cp: lxb_codepoint_t = 0;
    let fresh3 = data;
    data = data.offset(1);
    mark = *fresh3;
    begin = data;
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_STRING;
    loop {
        if !(data < end) {
            current_block = 17995254032144898061;
            break;
        }
        match *data as ::core::ffi::c_int {
            0 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                    let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                            as *const lxb_char_t,
                        lxb_css_syntax_replacement_length,
                    );
                    if status_0 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            10 | 13 | 12 => {
                lxb_css_syntax_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_CSS_SYNTAX_TOKENIZER_ERROR_NEINST,
                );
                (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_BAD_STRING;
                current_block = 3786413488111459151;
                break;
            }
            92 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_1 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                data = data.offset(1 as ::core::ffi::c_int as isize);
                begin = data;
                if data >= end {
                    data = lxb_css_syntax_state_escaped(tkz, data, end);
                    begin = data;
                    continue;
                } else {
                    match *data as ::core::ffi::c_int {
                        13 => {
                            if data.offset(1 as ::core::ffi::c_int as isize) < end
                                && *data.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                            {
                                data = data.offset(1 as ::core::ffi::c_int as isize);
                            }
                            begin = data.offset(1 as ::core::ffi::c_int as isize);
                        }
                        10 | 12 => {
                            begin = data.offset(1 as ::core::ffi::c_int as isize);
                        }
                        0 => {
                            if data.offset_from(begin) as ::core::ffi::c_long
                                > 0 as ::core::ffi::c_long
                            {
                                let mut status_2: lxb_status_t = lxb_css_syntax_string_append(
                                    tkz,
                                    begin,
                                    data.offset_from(begin) as ::core::ffi::c_long as size_t,
                                );
                                if status_2
                                    != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                {
                                    return ::core::ptr::null::<lxb_char_t>();
                                }
                            }
                            if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                                let mut status_3: lxb_status_t = lxb_css_syntax_string_append(
                                    tkz,
                                    b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const lxb_char_t,
                                    lxb_css_syntax_replacement_length,
                                );
                                if status_3
                                    != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                {
                                    return ::core::ptr::null::<lxb_char_t>();
                                }
                            }
                            begin = data.offset(1 as ::core::ffi::c_int as isize);
                        }
                        _ => {
                            if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            {
                                data = lxb_css_syntax_state_escaped(tkz, data, end);
                                begin = data;
                            } else {
                                cp = lxb_css_syntax_state_decode_utf_8_up_80(
                                    &raw mut data,
                                    end,
                                );
                                if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                                    if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                                        let mut status_4: lxb_status_t = lxb_css_syntax_string_append(
                                            tkz,
                                            b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                                as *const lxb_char_t,
                                            lxb_css_syntax_replacement_length,
                                        );
                                        if status_4
                                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                        {
                                            return ::core::ptr::null::<lxb_char_t>();
                                        }
                                    }
                                    begin = data;
                                }
                            }
                            continue;
                        }
                    }
                }
            }
            _ => {
                if *data as ::core::ffi::c_int == mark as ::core::ffi::c_int {
                    if data.offset_from(begin) as ::core::ffi::c_long
                        > 0 as ::core::ffi::c_long
                    {
                        let mut status_5: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            data.offset_from(begin) as ::core::ffi::c_long as size_t,
                        );
                        if status_5
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    return lxb_css_syntax_state_string_set(
                        tkz,
                        token,
                        data.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
                if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                    let mut _bad: *const lxb_char_t = data;
                    let mut cp_0: lxb_codepoint_t = lxb_css_syntax_state_decode_utf_8_up_80(
                        &raw mut data,
                        end,
                    );
                    if cp_0 == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                        if _bad.offset_from(begin) as ::core::ffi::c_long
                            > 0 as ::core::ffi::c_long
                        {
                            let mut status_6: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                begin,
                                _bad.offset_from(begin) as ::core::ffi::c_long as size_t,
                            );
                            if status_6
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                            let mut status_7: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                    as *const lxb_char_t,
                                lxb_css_syntax_replacement_length,
                            );
                            if status_7
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        begin = data;
                    }
                    continue;
                }
            }
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
    }
    match current_block {
        17995254032144898061 => {
            lxb_css_syntax_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINST,
            );
        }
        _ => {}
    }
    if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long) {
        let mut status_8: lxb_status_t = lxb_css_syntax_string_append(
            tkz,
            begin,
            data.offset_from(begin) as ::core::ffi::c_long as size_t,
        );
        if status_8 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_hash(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut ch: lxb_char_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    data = data.offset(1 as ::core::ffi::c_int as isize);
    if data >= end {
        return lxb_css_syntax_state_delim_set(
            token,
            data.offset(-(1 as ::core::ffi::c_int as isize)),
            '#' as i32 as lxb_char_t,
        );
    }
    if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
        begin = data;
        if lxb_css_syntax_state_start_ident_utf_8_80(&raw mut data, end) {
            data = begin;
        } else {
            return lxb_css_syntax_state_delim_set(
                token,
                begin.offset(-(1 as ::core::ffi::c_int as isize)),
                '#' as i32 as lxb_char_t,
            )
        }
    } else if lxb_css_syntax_res_name_map[*data as usize] as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        if !(php_zend_type_core::value_is_zero(*data as ::core::ffi::c_int)) {
            if *data as ::core::ffi::c_int != 0x5c as ::core::ffi::c_int {
                if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                    begin = data;
                    if lxb_css_syntax_state_start_ident_utf_8_80(&raw mut data, end) {
                        data = begin;
                        current_block = 3664243806597003526;
                    } else {
                        current_block = 3512920355445576850;
                    }
                } else {
                    current_block = 3512920355445576850;
                }
                match current_block {
                    3664243806597003526 => {}
                    _ => {
                        return lxb_css_syntax_state_delim_set(
                            token,
                            data.offset(-(1 as ::core::ffi::c_int as isize)),
                            '#' as i32 as lxb_char_t,
                        );
                    }
                }
            } else {
                data = data.offset(1 as ::core::ffi::c_int as isize);
                if data < end {
                    ch = *data;
                    if ch as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int == 0xc as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int == 0xd as ::core::ffi::c_int
                    {
                        return lxb_css_syntax_state_delim_set(
                            token,
                            data.offset(-(2 as ::core::ffi::c_int as isize)),
                            '#' as i32 as lxb_char_t,
                        );
                    }
                }
                data = data.offset(-(1 as ::core::ffi::c_int as isize));
            }
        }
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_HASH;
    return lxb_css_syntax_state_consume_ident(tkz, token, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_lparenthesis(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_L_PARENTHESIS;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_rparenthesis(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_plus(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    data = data.offset(1 as ::core::ffi::c_int as isize);
    if data >= end {
        return lxb_css_syntax_state_delim_set(
            token,
            data.offset(-(1 as ::core::ffi::c_int as isize)),
            '+' as i32 as lxb_char_t,
        );
    }
    if *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
        && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int
    {
        (*(token as *mut lxb_css_syntax_token_number_t)).have_sign = true_0 != 0;
        return lxb_css_syntax_state_consume_numeric(tkz, token, data, end);
    }
    if *data as ::core::ffi::c_int == 0x2e as ::core::ffi::c_int {
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end {
            return lxb_css_syntax_state_delim_set(
                token,
                data.offset(-(2 as ::core::ffi::c_int as isize)),
                '+' as i32 as lxb_char_t,
            );
        }
        if *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
            && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int
        {
            (*(token as *mut lxb_css_syntax_token_number_t)).have_sign = true_0 != 0;
            return lxb_css_syntax_state_consume_numeric(
                tkz,
                token,
                data.offset(-(1 as ::core::ffi::c_int as isize)),
                end,
            );
        }
        data = data.offset(-(1 as ::core::ffi::c_int as isize));
    }
    return lxb_css_syntax_state_delim_set(
        token,
        data.offset(-(1 as ::core::ffi::c_int as isize)),
        '+' as i32 as lxb_char_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_comma(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_COMMA;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_minus(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut number: *mut lxb_css_syntax_token_number_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_number_t,
    >();
    if lxb_css_syntax_state_start_number(data, end) {
        data = lxb_css_syntax_state_consume_numeric(
            tkz,
            token,
            data.offset(1 as ::core::ffi::c_int as isize),
            end,
        );
        number = token as *mut lxb_css_syntax_token_number_t;
        (*number).num = -(*number).num;
        (*(token as *mut lxb_css_syntax_token_number_t)).have_sign = true_0 != 0;
        return data;
    }
    if data.offset(3 as ::core::ffi::c_int as isize) <= end {
        if *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0x2d as ::core::ffi::c_int
            && *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x3e as ::core::ffi::c_int
        {
            (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_CDC;
            return data.offset(3 as ::core::ffi::c_int as isize);
        }
    }
    if lxb_css_syntax_state_start_ident_sequence(data, end) {
        return lxb_css_syntax_state_ident_like_not_url(tkz, token, data, end);
    }
    return lxb_css_syntax_state_delim_set(token, data, '-' as i32 as lxb_char_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_full_stop(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if lxb_css_syntax_state_start_number(data, end) {
        (*(token as *mut lxb_css_syntax_token_number_t)).have_sign = false_0 != 0;
        return lxb_css_syntax_state_consume_numeric(tkz, token, data, end);
    }
    return lxb_css_syntax_state_delim_set(token, data, '.' as i32 as lxb_char_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_colon(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_COLON;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_semicolon(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_SEMICOLON;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_less_sign(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if data.offset(4 as ::core::ffi::c_int as isize) <= end {
        if *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0x21 as ::core::ffi::c_int
            && *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x2d as ::core::ffi::c_int
            && *data.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x2d as ::core::ffi::c_int
        {
            (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_CDO;
            return data.offset(4 as ::core::ffi::c_int as isize);
        }
    }
    return lxb_css_syntax_state_delim_set(token, data, '<' as i32 as lxb_char_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_at(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    data = data.offset(1 as ::core::ffi::c_int as isize);
    if lxb_css_syntax_state_start_ident_sequence(data, end) {
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_AT_KEYWORD;
        return lxb_css_syntax_state_consume_ident(tkz, token, data, end);
    }
    return lxb_css_syntax_state_delim_set(
        token,
        data.offset(-(1 as ::core::ffi::c_int as isize)),
        '@' as i32 as lxb_char_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_ls_bracket(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_LS_BRACKET;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_rsolidus(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if lxb_css_syntax_state_valid_escape(data, end) {
        return lxb_css_syntax_state_ident_like(tkz, token, data, end);
    }
    return lxb_css_syntax_state_delim_set(token, data, '\\' as i32 as lxb_char_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_rs_bracket(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_RS_BRACKET;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_lc_bracket(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_LC_BRACKET;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_rc_bracket(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_RC_BRACKET;
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_consume_numeric_set(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut start: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut is_float: bool,
    mut e_is_negative: bool,
    mut exponent: ::core::ffi::c_int,
    mut e_digit: ::core::ffi::c_int,
) {
    if e_is_negative {
        exponent = e_digit - exponent;
        exponent = -exponent;
    } else {
        exponent = e_digit + exponent;
    }
    let mut num: ::core::ffi::c_double = lexbor_strtod_internal(
        start,
        end.offset_from(start) as ::core::ffi::c_long as size_t,
        exponent,
    );
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_NUMBER;
    (*(token as *mut lxb_css_syntax_token_number_t)).is_float = is_float;
    (*(token as *mut lxb_css_syntax_token_number_t)).num = num;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_consume_before_numeric(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*(token as *mut lxb_css_syntax_token_number_t)).have_sign = false_0 != 0;
    return lxb_css_syntax_state_consume_numeric(tkz, token, data, end);
}
unsafe extern "C" fn lxb_css_syntax_state_consume_numeric(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut e_is_negative: bool = false;
    let mut is_float: bool = false;
    let mut exponent: ::core::ffi::c_int = 0;
    let mut e_digit: ::core::ffi::c_int = 0;
    let mut ch: lxb_char_t = 0;
    let mut buf_p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut buf_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut t_str: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    let mut str: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    let mut buf: [lxb_char_t; 128] = [0; 128];
    buf_p = &raw mut buf as *mut lxb_char_t;
    buf_end = (&raw mut buf as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 128]>() as usize as isize);
    str = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0;
    t_str = str as *mut ::core::ffi::c_void as *mut lxb_css_syntax_token_t;
    while *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
        && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int
    {
        if buf_p != buf_end as *mut lxb_char_t {
            let fresh5 = buf_p;
            buf_p = buf_p.offset(1);
            *fresh5 = *data;
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end {
            lxb_css_syntax_consume_numeric_set(
                tkz,
                token,
                &raw mut buf as *mut lxb_char_t,
                buf_p,
                false_0 != 0,
                false_0 != 0,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            return data;
        }
    }
    exponent = 0 as ::core::ffi::c_int;
    is_float = false_0 != 0;
    if *data as ::core::ffi::c_int == 0x2e as ::core::ffi::c_int {
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end || (*data as ::core::ffi::c_int) < 0x30 as ::core::ffi::c_int
            || *data as ::core::ffi::c_int > 0x39 as ::core::ffi::c_int
        {
            lxb_css_syntax_consume_numeric_set(
                tkz,
                token,
                &raw mut buf as *mut lxb_char_t,
                buf_p,
                false_0 != 0,
                false_0 != 0,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            return data.offset(-(1 as ::core::ffi::c_int as isize));
        }
        begin = buf_p;
        loop {
            if buf_p != buf_end as *mut lxb_char_t {
                let fresh6 = buf_p;
                buf_p = buf_p.offset(1);
                *fresh6 = *data;
            }
            data = data.offset(1 as ::core::ffi::c_int as isize);
            if !(data < end && *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
                && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int)
            {
                break;
            }
        }
        exponent = -(buf_p.offset_from(begin) as ::core::ffi::c_long
            as ::core::ffi::c_int);
        is_float = true_0 != 0;
        if data >= end {
            lxb_css_syntax_consume_numeric_set(
                tkz,
                token,
                &raw mut buf as *mut lxb_char_t,
                buf_p,
                true_0 != 0,
                false_0 != 0,
                exponent,
                0 as ::core::ffi::c_int,
            );
            return data;
        }
    }
    ch = *data;
    if ch as ::core::ffi::c_int != 0x45 as ::core::ffi::c_int
        && ch as ::core::ffi::c_int != 0x65 as ::core::ffi::c_int
    {
        lxb_css_syntax_consume_numeric_set(
            tkz,
            token,
            &raw mut buf as *mut lxb_char_t,
            buf_p,
            is_float,
            false_0 != 0,
            exponent,
            0 as ::core::ffi::c_int,
        );
        return lxb_css_syntax_state_consume_numeric_name_start(tkz, token, data, end);
    }
    let ref mut fresh7 = (*(t_str as *mut lxb_css_syntax_token_base_t)).begin;
    *fresh7 = data;
    data = data.offset(1 as ::core::ffi::c_int as isize);
    if data >= end {
        data = data.offset(-(1 as ::core::ffi::c_int as isize));
        (*(t_str as *mut lxb_css_syntax_token_base_t)).length = 1 as size_t;
        if 1 as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            let mut status: lxb_status_t = lxb_css_syntax_string_append(
                tkz,
                data,
                1 as size_t,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return ::core::ptr::null::<lxb_char_t>();
            }
        }
        lxb_css_syntax_consume_numeric_set(
            tkz,
            token,
            &raw mut buf as *mut lxb_char_t,
            buf_p,
            is_float,
            false_0 != 0,
            exponent,
            0 as ::core::ffi::c_int,
        );
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_DIMENSION;
        return lxb_css_syntax_state_dimension_set(
            tkz,
            token,
            data.offset(1 as ::core::ffi::c_int as isize),
        );
    }
    e_is_negative = false_0 != 0;
    let mut current_block_59: u64;
    match *data as ::core::ffi::c_int {
        45 => {
            e_is_negative = true_0 != 0;
            current_block_59 = 10529928424890701275;
        }
        43 => {
            current_block_59 = 10529928424890701275;
        }
        _ => {
            current_block_59 = 10150597327160359210;
        }
    }
    match current_block_59 {
        10529928424890701275 => {
            data = data.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => {}
    }
    if data >= end || (*data as ::core::ffi::c_int) < 0x30 as ::core::ffi::c_int
        || *data as ::core::ffi::c_int > 0x39 as ::core::ffi::c_int
    {
        data = data.offset(-(1 as ::core::ffi::c_int as isize));
        if *data as ::core::ffi::c_int != ch as ::core::ffi::c_int {
            data = data.offset(-(1 as ::core::ffi::c_int as isize));
        }
        lxb_css_syntax_consume_numeric_set(
            tkz,
            token,
            &raw mut buf as *mut lxb_char_t,
            buf_p,
            is_float,
            false_0 != 0,
            exponent,
            0 as ::core::ffi::c_int,
        );
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_DIMENSION;
        begin = lxb_css_syntax_state_consume_ident(tkz, t_str, data, end);
        let ref mut fresh8 = (*(t_str as *mut lxb_css_syntax_token_base_t)).begin;
        *fresh8 = data;
        (*(t_str as *mut lxb_css_syntax_token_base_t)).length = begin.offset_from(data)
            as ::core::ffi::c_long as size_t;
        return begin;
    }
    e_digit = 0 as ::core::ffi::c_int;
    loop {
        if e_digit < INT_MAX / 10 as ::core::ffi::c_int {
            e_digit = *data as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int
                + e_digit * 0xa as ::core::ffi::c_int;
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end {
            lxb_css_syntax_consume_numeric_set(
                tkz,
                token,
                &raw mut buf as *mut lxb_char_t,
                buf_p,
                true_0 != 0,
                e_is_negative,
                exponent,
                e_digit,
            );
            return data;
        }
        if !(*data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
            && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int)
        {
            break;
        }
    }
    lxb_css_syntax_consume_numeric_set(
        tkz,
        token,
        &raw mut buf as *mut lxb_char_t,
        buf_p,
        true_0 != 0,
        e_is_negative,
        exponent,
        e_digit,
    );
    return lxb_css_syntax_state_consume_numeric_name_start(tkz, token, data, end);
}
unsafe extern "C" fn lxb_css_syntax_state_consume_numeric_name_start(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut t_str: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    let mut str: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    if lxb_css_syntax_state_start_ident_sequence(data, end) {
        str = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0;
        t_str = str as *mut ::core::ffi::c_void as *mut lxb_css_syntax_token_t;
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_DIMENSION;
        p = lxb_css_syntax_state_consume_ident(tkz, t_str, data, end);
        let ref mut fresh9 = (*(t_str as *mut lxb_css_syntax_token_base_t)).begin;
        *fresh9 = data;
        (*(t_str as *mut lxb_css_syntax_token_base_t)).length = p.offset_from(data)
            as ::core::ffi::c_long as size_t;
        return p;
    }
    if *data as ::core::ffi::c_int == 0x25 as ::core::ffi::c_int {
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_PERCENTAGE;
        return data.offset(1 as ::core::ffi::c_int as isize);
    }
    return data;
}
unsafe extern "C" fn lxb_css_syntax_state_consume_ident(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    begin = data;
    while data < end {
        if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if lxb_css_syntax_res_name_map[*data as usize] as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            {
                if *data as ::core::ffi::c_int == 0x5c as ::core::ffi::c_int {
                    if data.offset_from(begin) as ::core::ffi::c_long
                        > 0 as ::core::ffi::c_long
                    {
                        let mut status: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            data.offset_from(begin) as ::core::ffi::c_long as size_t,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    data = data.offset(1 as ::core::ffi::c_int as isize);
                    if data < end {
                        if *data as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                            || *data as ::core::ffi::c_int == 0xc as ::core::ffi::c_int
                            || *data as ::core::ffi::c_int == 0xd as ::core::ffi::c_int
                        {
                            data = data.offset(-(1 as ::core::ffi::c_int as isize));
                            begin = data;
                            break;
                        }
                    }
                    data = lxb_css_syntax_state_escaped(tkz, data, end);
                    if php_zend_type_core::ptr_is_absent(data.is_null()) {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                    begin = data;
                    continue;
                } else {
                    if !(php_zend_type_core::value_is_zero(*data as ::core::ffi::c_int)) {
                        break;
                    }
                    if data.offset_from(begin) as ::core::ffi::c_long
                        > 0 as ::core::ffi::c_long
                    {
                        let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            data.offset_from(begin) as ::core::ffi::c_long as size_t,
                        );
                        if status_0
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                        let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                as *const lxb_char_t,
                            lxb_css_syntax_replacement_length,
                        );
                        if status_1
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    begin = data.offset(1 as ::core::ffi::c_int as isize);
                }
            }
            data = data.offset(1 as ::core::ffi::c_int as isize);
        } else {
            let mut _bad: *const lxb_char_t = data;
            let mut cp: lxb_codepoint_t = lxb_css_syntax_state_decode_utf_8_up_80(
                &raw mut data,
                end,
            );
            if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                if _bad.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_2: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        _bad.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_2 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                    let mut status_3: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                            as *const lxb_char_t,
                        lxb_css_syntax_replacement_length,
                    );
                    if status_3 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                begin = data;
            } else {
                if lxb_css_syntax_state_non_ascii(cp) {
                    continue;
                }
                data = _bad;
                break;
            }
        }
    }
    if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long) {
        let mut status_4: lxb_status_t = lxb_css_syntax_string_append(
            tkz,
            begin,
            data.offset_from(begin) as ::core::ffi::c_long as size_t,
        );
        if status_4 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
unsafe extern "C" fn lxb_css_syntax_state_consume_unicode_range(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut mq: bool = false;
    let mut count: ::core::ffi::c_uint = 0;
    let mut question: ::core::ffi::c_uint = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut range_start: lxb_codepoint_t = 0;
    let mut range_end: lxb_codepoint_t = 0;
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_UNICODE_RANGE;
    data = data.offset(2 as ::core::ffi::c_int as isize);
    mq = true_0 != 0;
    loop {
        cp = 0 as lxb_codepoint_t;
        count = 6 as ::core::ffi::c_uint;
        while data < end && count > 0 as ::core::ffi::c_uint {
            if lexbor_str_res_map_hex[*data as usize] as ::core::ffi::c_int
                == LEXBOR_STR_RES_SLIP
            {
                if *data as ::core::ffi::c_int == 0x3f as ::core::ffi::c_int
                    && php_zend_type_core::value_is_nonzero(mq as ::core::ffi::c_int)
                {
                    question = 0 as ::core::ffi::c_uint;
                    loop {
                        question = question.wrapping_add(1 as ::core::ffi::c_uint);
                        count = count.wrapping_sub(1 as ::core::ffi::c_uint);
                        data = data.offset(1 as ::core::ffi::c_int as isize);
                        if !(data < end
                            && *data as ::core::ffi::c_int == 0x3f as ::core::ffi::c_int
                            && count > 0 as ::core::ffi::c_uint)
                        {
                            break;
                        }
                    }
                    range_start = cp
                        << (4 as ::core::ffi::c_uint).wrapping_mul(question);
                    range_end = range_start
                        | (((1 as ::core::ffi::c_int)
                            << (4 as ::core::ffi::c_uint).wrapping_mul(question))
                            - 1 as ::core::ffi::c_int) as lxb_codepoint_t;
                    (*(token as *mut lxb_css_syntax_token_unicode_range_t)).start = range_start;
                    (*(token as *mut lxb_css_syntax_token_unicode_range_t)).end = range_end;
                    return data;
                }
                break;
            } else {
                cp <<= 4 as ::core::ffi::c_int;
                cp |= lexbor_str_res_map_hex[*data as usize] as lxb_codepoint_t;
                count = count.wrapping_sub(1 as ::core::ffi::c_uint);
                data = data.offset(1 as ::core::ffi::c_int as isize);
            }
        }
        if !mq {
            break;
        }
        mq = false_0 != 0;
        (*(token as *mut lxb_css_syntax_token_unicode_range_t)).start = cp;
        if data.offset(2 as ::core::ffi::c_int as isize) > end
            || *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0x2d as ::core::ffi::c_int
            || lexbor_str_res_map_hex[*data.offset(1 as ::core::ffi::c_int as isize)
                as usize] as ::core::ffi::c_int == LEXBOR_STR_RES_SLIP
        {
            (*(token as *mut lxb_css_syntax_token_unicode_range_t)).end = cp;
            return data;
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
    }
    (*(token as *mut lxb_css_syntax_token_unicode_range_t)).end = cp;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_ident_like(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut ch: lxb_char_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut str: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    static mut url: [lxb_char_t; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [lxb_char_t; 4]>(*b"url\0")
    };
    if php_zend_type_core::value_is_nonzero((*tkz).with_unicode_range as ::core::ffi::c_int)
        && data.offset(3 as ::core::ffi::c_int as isize) <= end
        && *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0x2b as ::core::ffi::c_int
        && (lexbor_str_res_map_hex[*data.offset(2 as ::core::ffi::c_int as isize)
            as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int
            || *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x3f as ::core::ffi::c_int)
    {
        return lxb_css_syntax_state_consume_unicode_range(tkz, token, data, end);
    }
    data = lxb_css_syntax_state_consume_ident(tkz, token, data, end);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        if data < end && *data as ::core::ffi::c_int == '(' as i32 {
            data = data.offset(1 as ::core::ffi::c_int as isize);
            str = token as *mut lxb_css_syntax_token_string_t;
            if (*str).length != 3 as size_t
                || !lexbor_str_data_casecmp(
                    (*str).data,
                    &raw const url as *const lxb_char_t,
                )
            {
                (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_FUNCTION;
                return data;
            }
            begin = data;
            while data < end {
                ch = *data;
                if ch as ::core::ffi::c_int != ' ' as i32
                    && ch as ::core::ffi::c_int != '\t' as i32
                    && ch as ::core::ffi::c_int != '\n' as i32
                    && ch as ::core::ffi::c_int != '\u{c}' as i32
                    && ch as ::core::ffi::c_int != '\r' as i32
                {
                    if ch as ::core::ffi::c_int == 0x22 as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int == 0x27 as ::core::ffi::c_int
                    {
                        break;
                    }
                    (*tkz).pos = (*tkz).start;
                    return lxb_css_syntax_state_url(tkz, token, data, end);
                } else {
                    data = data.offset(1);
                }
            }
            (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_FUNCTION;
            return begin;
        }
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_IDENT;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_ident_like_not_url_start(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut begin: *const lxb_char_t = data;
    if lxb_css_syntax_state_start_ident_utf_8_80(&raw mut data, end) {
        return lxb_css_syntax_state_ident_like_not_url(tkz, token, begin, end);
    }
    return lxb_css_syntax_state_delim_set_cp(token, begin, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_ident_like_not_url(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    data = lxb_css_syntax_state_consume_ident(tkz, token, data, end);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null::<lxb_char_t>();
    }
    if data < end && *data as ::core::ffi::c_int == '(' as i32 {
        (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_FUNCTION;
        return data.offset(1 as ::core::ffi::c_int as isize);
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_IDENT;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_state_ident_like_not_url_surrogate(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut begin: *const lxb_char_t = data;
    if data.offset(3 as ::core::ffi::c_int as isize) <= end {
        let mut srp: lxb_codepoint_t = ((*data.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as lxb_codepoint_t;
        if srp
            >= ((0xa0 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | 0x80 as ::core::ffi::c_int) as lxb_codepoint_t
            && srp
                <= ((0xbf as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | 0xbf as ::core::ffi::c_int) as lxb_codepoint_t
        {
            return lxb_css_syntax_state_ident_like_not_url(tkz, token, data, end);
        }
    }
    if lxb_css_syntax_state_start_ident_utf_8_80(&raw mut data, end) {
        return lxb_css_syntax_state_ident_like_not_url(tkz, token, begin, end);
    }
    return lxb_css_syntax_state_delim_set_cp(token, begin, end);
}
unsafe extern "C" fn lxb_css_syntax_state_url(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut ch: lxb_char_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    *(*tkz).pos = 0 as lxb_char_t;
    begin = data;
    's_11: loop {
        if !(data < end) {
            current_block = 2472048668343472511;
            break;
        }
        match *data as ::core::ffi::c_int {
            0 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                    let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                            as *const lxb_char_t,
                        lxb_css_syntax_replacement_length,
                    );
                    if status_0 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                begin = data.offset(1 as ::core::ffi::c_int as isize);
            }
            41 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_1 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                data = data.offset(1 as ::core::ffi::c_int as isize);
                current_block = 6950232832756584165;
                break;
            }
            34 | 39 | 40 | 11 | 127 => {
                current_block = 17109028696649545080;
                break;
            }
            92 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_2: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_2 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                data = data.offset(1 as ::core::ffi::c_int as isize);
                if data >= end {
                    lxb_css_syntax_tokenizer_error_add(
                        (*tkz).parse_errors,
                        data,
                        LXB_CSS_SYNTAX_TOKENIZER_ERROR_WRESINUR,
                    );
                } else {
                    ch = *data;
                    if ch as ::core::ffi::c_int == 0xa as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int == 0xc as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int == 0xd as ::core::ffi::c_int
                    {
                        lxb_css_syntax_tokenizer_error_add(
                            (*tkz).parse_errors,
                            data,
                            LXB_CSS_SYNTAX_TOKENIZER_ERROR_WRESINUR,
                        );
                        return lxb_css_syntax_state_bad_url(tkz, token, data, end);
                    }
                }
                data = lxb_css_syntax_state_escaped(tkz, data, end);
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    return ::core::ptr::null::<lxb_char_t>();
                }
                begin = data;
                continue;
            }
            9 | 10 | 12 | 13 | 32 => {
                if data.offset_from(begin) as ::core::ffi::c_long
                    > 0 as ::core::ffi::c_long
                {
                    let mut status_3: lxb_status_t = lxb_css_syntax_string_append(
                        tkz,
                        begin,
                        data.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status_3 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                data = data.offset(1 as ::core::ffi::c_int as isize);
                while data < end {
                    ch = *data;
                    if ch as ::core::ffi::c_int != ' ' as i32
                        && ch as ::core::ffi::c_int != '\t' as i32
                        && ch as ::core::ffi::c_int != '\n' as i32
                        && ch as ::core::ffi::c_int != '\u{c}' as i32
                        && ch as ::core::ffi::c_int != '\r' as i32
                    {
                        if *data as ::core::ffi::c_int == 0x29 as ::core::ffi::c_int {
                            data = data.offset(1 as ::core::ffi::c_int as isize);
                            current_block = 6950232832756584165;
                            break 's_11;
                        } else {
                            return lxb_css_syntax_state_bad_url(tkz, token, data, end)
                        }
                    } else {
                        data = data.offset(1 as ::core::ffi::c_int as isize);
                    }
                }
                lxb_css_syntax_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINUR,
                );
                current_block = 6950232832756584165;
                break;
            }
            _ => {
                if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                    let mut _bad: *const lxb_char_t = data;
                    let mut cp: lxb_codepoint_t = lxb_css_syntax_state_decode_utf_8_up_80(
                        &raw mut data,
                        end,
                    );
                    if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                        if _bad.offset_from(begin) as ::core::ffi::c_long
                            > 0 as ::core::ffi::c_long
                        {
                            let mut status_4: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                begin,
                                _bad.offset_from(begin) as ::core::ffi::c_long as size_t,
                            );
                            if status_4
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                            let mut status_5: lxb_status_t = lxb_css_syntax_string_append(
                                tkz,
                                b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                    as *const lxb_char_t,
                                lxb_css_syntax_replacement_length,
                            );
                            if status_5
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        begin = data;
                    }
                    continue;
                } else if *data as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int
                    || *data as ::core::ffi::c_int >= 0xe as ::core::ffi::c_int
                        && *data as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int
                {
                    current_block = 17109028696649545080;
                    break;
                }
            }
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
    }
    match current_block {
        2472048668343472511 => {
            if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long)
            {
                let mut status_6: lxb_status_t = lxb_css_syntax_string_append(
                    tkz,
                    begin,
                    data.offset_from(begin) as ::core::ffi::c_long as size_t,
                );
                if status_6 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
            lxb_css_syntax_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINUR,
            );
        }
        17109028696649545080 => {
            if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long)
            {
                let mut status_7: lxb_status_t = lxb_css_syntax_string_append(
                    tkz,
                    begin,
                    data.offset_from(begin) as ::core::ffi::c_long as size_t,
                );
                if status_7 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
            lxb_css_syntax_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_CSS_SYNTAX_TOKENIZER_ERROR_QOINUR,
            );
            return lxb_css_syntax_state_bad_url(tkz, token, data, end);
        }
        _ => {}
    }
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_URL;
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
unsafe extern "C" fn lxb_css_syntax_state_bad_url(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    (*token).type_0 = LXB_CSS_SYNTAX_TOKEN_BAD_URL;
    begin = data;
    while data < end {
        if *data as ::core::ffi::c_int == 0x29 as ::core::ffi::c_int {
            if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long)
            {
                let mut status: lxb_status_t = lxb_css_syntax_string_append(
                    tkz,
                    begin,
                    data.offset_from(begin) as ::core::ffi::c_long as size_t,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
            return lxb_css_syntax_state_string_set(
                tkz,
                token,
                data.offset(1 as ::core::ffi::c_int as isize),
            );
        } else {
            if *data as ::core::ffi::c_int == 0x5c as ::core::ffi::c_int {
                data = data.offset(1 as ::core::ffi::c_int as isize);
                if data >= end {
                    break;
                }
            }
            if *data as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                let mut _bad: *const lxb_char_t = data;
                let mut cp: lxb_codepoint_t = lxb_css_syntax_state_decode_utf_8_up_80(
                    &raw mut data,
                    end,
                );
                if cp == LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t {
                    if _bad.offset_from(begin) as ::core::ffi::c_long
                        > 0 as ::core::ffi::c_long
                    {
                        let mut status_0: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            begin,
                            _bad.offset_from(begin) as ::core::ffi::c_long as size_t,
                        );
                        if status_0
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    if php_zend_type_core::value_is_positive(lxb_css_syntax_replacement_length) {
                        let mut status_1: lxb_status_t = lxb_css_syntax_string_append(
                            tkz,
                            b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char
                                as *const lxb_char_t,
                            lxb_css_syntax_replacement_length,
                        );
                        if status_1
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    begin = data;
                }
            } else {
                data = data.offset(1 as ::core::ffi::c_int as isize);
            }
        }
    }
    if php_zend_type_core::value_is_positive(data.offset_from(begin) as ::core::ffi::c_long) {
        let mut status_2: lxb_status_t = lxb_css_syntax_string_append(
            tkz,
            begin,
            data.offset_from(begin) as ::core::ffi::c_long as size_t,
        );
        if status_2 != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    return lxb_css_syntax_state_string_set(tkz, token, data);
}
unsafe extern "C" fn lxb_css_syntax_state_escaped(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut count: ::core::ffi::c_uint = 0;
    let mut cp: lxb_codepoint_t = 0;
    cp = 0 as lxb_codepoint_t;
    count = 0 as ::core::ffi::c_uint;
    loop {
        if !(count < 6 as ::core::ffi::c_uint) {
            current_block = 17407779659766490442;
            break;
        }
        if data >= end {
            if count == 0 as ::core::ffi::c_uint {
                lxb_css_syntax_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_CSS_SYNTAX_TOKENIZER_ERROR_EOINES,
                );
            }
            current_block = 10076252540655763654;
            break;
        } else if lexbor_str_res_map_hex[*data as usize] as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
        {
            if !(count == 0 as ::core::ffi::c_uint) {
                current_block = 17407779659766490442;
                break;
            }
            if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                let fresh4 = data;
                data = data.offset(1);
                cp = *fresh4 as lxb_codepoint_t;
            } else {
                cp = lxb_css_syntax_state_decode_utf_8_up_80(&raw mut data, end);
            }
            current_block = 10076252540655763654;
            break;
        } else {
            cp <<= 4 as ::core::ffi::c_int;
            cp |= lexbor_str_res_map_hex[*data as usize] as lxb_codepoint_t;
            count = count.wrapping_add(1);
            data = data.offset(1);
        }
    }
    match current_block {
        17407779659766490442 => {
            if data < end {
                match *data as ::core::ffi::c_int {
                    13 => {
                        data = data.offset(1 as ::core::ffi::c_int as isize);
                        if !(data >= end) {
                            if *data as ::core::ffi::c_int == 0xa as ::core::ffi::c_int {
                                data = data.offset(1 as ::core::ffi::c_int as isize);
                            }
                        }
                    }
                    9 | 32 | 10 | 12 => {
                        data = data.offset(1 as ::core::ffi::c_int as isize);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    if ((*tkz).end.offset_from((*tkz).pos) as ::core::ffi::c_long)
        < 6 as ::core::ffi::c_long
    {
        if lxb_css_syntax_string_realloc(tkz, 1024 as size_t)
            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
        {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    lxb_css_syntax_codepoint_to_ascii(tkz, cp);
    return data;
}
unsafe extern "C" fn lxb_css_syntax_state_start_number(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    match *data as ::core::ffi::c_int {
        43 | 45 => {
            data = data.offset(1 as ::core::ffi::c_int as isize);
            if data >= end {
                return false_0 != 0;
            }
            if *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
                && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int
            {
                return true_0 != 0;
            }
        }
        _ => {}
    }
    if *data as ::core::ffi::c_int >= 0x30 as ::core::ffi::c_int
        && *data as ::core::ffi::c_int <= 0x39 as ::core::ffi::c_int
    {
        return true_0 != 0;
    }
    if *data as ::core::ffi::c_int == 0x2e as ::core::ffi::c_int {
        data = data.offset(1 as ::core::ffi::c_int as isize);
        if data >= end || (*data as ::core::ffi::c_int) < 0x30 as ::core::ffi::c_int
            || *data as ::core::ffi::c_int > 0x39 as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_syntax_state_start_ident_sequence(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    if data >= end {
        return false_0 != 0;
    }
    if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        if *data as ::core::ffi::c_int == 0x2d as ::core::ffi::c_int {
            data = data.offset(1 as ::core::ffi::c_int as isize);
            if data >= end {
                return false_0 != 0;
            }
            if (*data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                if *data as ::core::ffi::c_int == 0x2d as ::core::ffi::c_int
                    || lxb_css_syntax_res_name_map[*data as usize] as ::core::ffi::c_int
                        == LXB_CSS_SYNTAX_RES_NAME_START
                    || lxb_css_syntax_state_valid_escape(data, end) as ::core::ffi::c_int
                        != 0 || php_zend_type_core::value_is_zero(*data as ::core::ffi::c_int)
                {
                    return true_0 != 0;
                }
            }
        } else if *data as ::core::ffi::c_int == 0x5c as ::core::ffi::c_int {
            return lxb_css_syntax_state_valid_escape(data, end)
        }
        return lxb_css_syntax_res_name_map[*data as usize] as ::core::ffi::c_int
            == LXB_CSS_SYNTAX_RES_NAME_START
            || php_zend_type_core::value_is_zero(*data as ::core::ffi::c_int);
    }
    return lxb_css_syntax_state_start_ident_utf_8_80(&raw mut data, end);
}
unsafe extern "C" fn lxb_css_syntax_state_decode_utf_8_up_80(
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut ch: lxb_char_t = 0;
    let mut lower: lxb_char_t = 0;
    let mut upper: lxb_char_t = 0;
    let mut needed: ::core::ffi::c_uint = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut cp: lxb_codepoint_t = 0;
    p = *data;
    let fresh1 = p;
    p = p.offset(1);
    ch = *fresh1;
    if ch as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
        if (ch as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
            *data = p;
            return LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t;
        }
        needed = 1 as ::core::ffi::c_uint;
        lower = 0x80 as lxb_char_t;
        upper = 0xbf as lxb_char_t;
        cp = (ch as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int) as lxb_codepoint_t;
    } else if ch as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
        needed = 2 as ::core::ffi::c_uint;
        lower = (if ch as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int {
            0xa0 as ::core::ffi::c_int
        } else {
            0x80 as ::core::ffi::c_int
        }) as lxb_char_t;
        upper = (if ch as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
            0x9f as ::core::ffi::c_int
        } else {
            0xbf as ::core::ffi::c_int
        }) as lxb_char_t;
        cp = (ch as ::core::ffi::c_int & 0xf as ::core::ffi::c_int) as lxb_codepoint_t;
    } else if ch as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int {
        needed = 3 as ::core::ffi::c_uint;
        lower = (if ch as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int {
            0x90 as ::core::ffi::c_int
        } else {
            0x80 as ::core::ffi::c_int
        }) as lxb_char_t;
        upper = (if ch as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int {
            0x8f as ::core::ffi::c_int
        } else {
            0xbf as ::core::ffi::c_int
        }) as lxb_char_t;
        cp = (ch as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) as lxb_codepoint_t;
    } else {
        *data = p;
        return LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t;
    }
    loop {
        if p >= end || (*p as ::core::ffi::c_int) < lower as ::core::ffi::c_int
            || *p as ::core::ffi::c_int > upper as ::core::ffi::c_int
        {
            *data = p;
            return LXB_CSS_SYNTAX_ERROR_CODEPOINT as lxb_codepoint_t;
        }
        let fresh2 = p;
        p = p.offset(1);
        cp = cp << 6 as ::core::ffi::c_int
            | (*fresh2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                as lxb_codepoint_t;
        lower = 0x80 as lxb_char_t;
        upper = 0xbf as lxb_char_t;
        needed = needed.wrapping_sub(1);
        if !(needed != 0 as ::core::ffi::c_uint) {
            break;
        }
    }
    *data = p;
    return cp;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
