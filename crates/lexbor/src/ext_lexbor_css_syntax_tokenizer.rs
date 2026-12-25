#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_create() -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lexbor_dobject_create() -> *mut lexbor_dobject_t;
    fn lexbor_dobject_init(
        dobject: *mut lexbor_dobject_t,
        chunk_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_dobject_clean(dobject: *mut lexbor_dobject_t);
    fn lexbor_dobject_destroy(
        dobject: *mut lexbor_dobject_t,
        destroy_self: bool,
    ) -> *mut lexbor_dobject_t;
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_create() -> *mut lexbor_mraw_t;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_clean(mraw: *mut lexbor_mraw_t);
    fn lexbor_mraw_destroy(
        mraw: *mut lexbor_mraw_t,
        destroy_self: bool,
    ) -> *mut lexbor_mraw_t;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lxb_css_syntax_token_string_make(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_state_delim(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_comment(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_whitespace(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_string(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_hash(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_lparenthesis(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_rparenthesis(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_plus(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_comma(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_minus(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_full_stop(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_colon(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_semicolon(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_less_sign(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_at(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_ls_bracket(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_rsolidus(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_rs_bracket(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_lc_bracket(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_rc_bracket(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_consume_before_numeric(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_ident_like(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_ident_like_not_url_start(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_ident_like_not_url(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_css_syntax_state_ident_like_not_url_surrogate(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        token: *mut lxb_css_syntax_token_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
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
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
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
pub type lxb_css_syntax_tokenizer_t = lxb_css_syntax_tokenizer;
pub type lxb_css_syntax_tokenizer_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_syntax_tokenizer_t,
        *mut lxb_css_syntax_token_t,
        *const lxb_char_t,
        *const lxb_char_t,
    ) -> *const lxb_char_t,
>;
pub type lxb_css_syntax_tokenizer_opt = ::core::ffi::c_uint;
pub const LXB_CSS_SYNTAX_TOKENIZER_OPT_UNDEF: lxb_css_syntax_tokenizer_opt = 0;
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
static mut length: size_t = 0;
static mut length_0: size_t = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_syntax_tokenizer_status(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    return (*tkz).status;
}
static mut lxb_css_syntax_state_res_map: [lxb_css_syntax_tokenizer_state_f; 256] = unsafe {
    [
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_whitespace
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_whitespace
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_whitespace
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_whitespace
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_whitespace
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_string
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_hash
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_string
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_lparenthesis
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_rparenthesis
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_plus
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_comma
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_minus
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_full_stop
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_comment
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_consume_before_numeric
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_colon
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_semicolon
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_less_sign
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_at
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ls_bracket
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_rsolidus
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_rs_bracket
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_lc_bracket
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_rc_bracket
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_delim
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_surrogate
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
        Some(
            lxb_css_syntax_state_ident_like_not_url_start
                as unsafe extern "C" fn(
                    *mut lxb_css_syntax_tokenizer_t,
                    *mut lxb_css_syntax_token_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    ]
};
static mut lxb_css_syntax_tokenizer_important: [lxb_char_t; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [lxb_char_t; 10]>(*b"important\0")
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_create() -> *mut lxb_css_syntax_tokenizer_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_css_syntax_tokenizer_t>() as size_t,
    ) as *mut lxb_css_syntax_tokenizer_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_init(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut tmp_size: ::core::ffi::c_uint = 1024 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    (*tkz).tokens = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*tkz).tokens,
        128 as size_t,
        ::core::mem::size_of::<lxb_css_syntax_token_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).mraw = lexbor_mraw_create();
    status = lexbor_mraw_init((*tkz).mraw, 4096 as size_t);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).start = lexbor_malloc(tmp_size as size_t) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*tkz).start.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*tkz).pos = (*tkz).start;
    (*tkz).end = (*tkz).start.offset(tmp_size as isize);
    (*tkz).parse_errors = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tkz).parse_errors,
        16 as size_t,
        ::core::mem::size_of::<lxb_css_syntax_tokenizer_error_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tkz).first = ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
    (*tkz).last = ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
    (*tkz).offset = 0 as size_t;
    (*tkz).with_comment = false_0 != 0;
    (*tkz).with_unicode_range = false_0 != 0;
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tkz).opt = LXB_CSS_SYNTAX_TOKENIZER_OPT_UNDEF as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_clean(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    lexbor_mraw_clean((*tkz).mraw);
    lexbor_array_obj_clean((*tkz).parse_errors);
    lexbor_dobject_clean((*tkz).tokens);
    (*tkz).in_begin = ::core::ptr::null::<lxb_char_t>();
    (*tkz).in_p = ::core::ptr::null::<lxb_char_t>();
    (*tkz).in_end = ::core::ptr::null::<lxb_char_t>();
    (*tkz).first = ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
    (*tkz).last = ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
    (*tkz).pos = (*tkz).start;
    (*tkz).offset = 0 as size_t;
    (*tkz).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_destroy(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> *mut lxb_css_syntax_tokenizer_t {
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_syntax_tokenizer_t>();
    }
    if php_zend_type_core::ptr_is_present((*tkz).tokens.is_null()) {
        (*tkz).tokens = lexbor_dobject_destroy((*tkz).tokens, true_0 != 0);
    }
    (*tkz).mraw = lexbor_mraw_destroy((*tkz).mraw, true_0 != 0);
    (*tkz).parse_errors = lexbor_array_obj_destroy((*tkz).parse_errors, true_0 != 0);
    if php_zend_type_core::ptr_is_present((*tkz).start.is_null()) {
        (*tkz).start = lexbor_free((*tkz).start as *mut ::core::ffi::c_void)
            as *mut lxb_char_t;
    }
    return lexbor_free(tkz as *mut ::core::ffi::c_void)
        as *mut lxb_css_syntax_tokenizer_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_token(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> *mut lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    begin = (*tkz).in_p;
    end = (*tkz).in_end;
    token = lexbor_dobject_calloc((*tkz).tokens) as *mut lxb_css_syntax_token_t;
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
    }
    if php_zend_type_core::ptr_is_absent((*tkz).first.is_null()) {
        (*tkz).first = token;
    }
    if php_zend_type_core::ptr_is_present((*tkz).last.is_null()) {
        status = lxb_css_syntax_token_string_make(tkz, (*tkz).last);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
        }
        (*(*tkz).last).next = token;
    }
    (*tkz).last = token;
    loop {
        let ref mut fresh0 = (*(token as *mut lxb_css_syntax_token_base_t)).begin;
        *fresh0 = begin;
        if begin < end {
            begin = lxb_css_syntax_state_res_map[*begin as usize]
                .expect("non-null function pointer")(tkz, token, begin, end);
            if php_zend_type_core::ptr_is_absent(begin.is_null()) {
                return ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
            }
        } else {
            (*token).type_0 = LXB_CSS_SYNTAX_TOKEN__EOF;
        }
        (*token).offset = (*tkz).offset as uintptr_t;
        (*(token as *mut lxb_css_syntax_token_base_t)).length = begin
            .offset_from((*tkz).in_p) as ::core::ffi::c_long as size_t;
        (*tkz).offset = (*tkz)
            .offset
            .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length);
        (*tkz).in_p = begin;
        if !((*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_COMMENT as ::core::ffi::c_int as ::core::ffi::c_uint
            && !(*tkz).with_comment)
        {
            break;
        }
    }
    return token;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_lookup_colon(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> bool {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    if php_zend_type_core::ptr_is_present((*tkz).first.is_null()) && !(*(*tkz).first).next.is_null() {
        token = (*(*tkz).first).next;
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_present((*token).next.is_null()) {
                return (*(*token).next).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int
                        as ::core::ffi::c_uint;
            }
        } else if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return true_0 != 0
        }
        return false_0 != 0;
    }
    p = (*tkz).in_p;
    end = (*tkz).in_end;
    while p < end {
        match *p as ::core::ffi::c_int {
            58 => return true_0 != 0,
            13 | 12 | 9 | 32 | 10 => {
                p = p.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => return false_0 != 0,
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_lookup_important(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut stop: lxb_css_syntax_token_type_t,
    stop_ch: lxb_char_t,
) -> bool {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    p = (*tkz).in_p;
    end = (*tkz).in_end;
    if php_zend_type_core::ptr_is_present((*tkz).first.is_null()) && !(*(*tkz).first).next.is_null() {
        token = (*(*tkz).first).next;
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return false_0 != 0;
        }
        if !((*(token as *mut lxb_css_syntax_token_ident_t)).length == length
            && lexbor_str_data_ncasecmp(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                &raw const lxb_css_syntax_tokenizer_important as *const lxb_char_t,
                length,
            ) as ::core::ffi::c_int != 0)
        {
            return false_0 != 0;
        }
        if php_zend_type_core::ptr_is_present((*token).next.is_null()) {
            token = (*token).next;
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                if php_zend_type_core::ptr_is_absent((*token).next.is_null()) {
                    return lxb_css_syntax_tokenizer_lookup_important_end(
                        tkz,
                        p,
                        end,
                        stop_ch,
                    );
                }
                token = (*token).next;
            }
            return (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_SEMICOLON as ::core::ffi::c_int
                    as ::core::ffi::c_uint
                || (*token).type_0 as ::core::ffi::c_uint == stop as ::core::ffi::c_uint
                || (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int
                        as ::core::ffi::c_uint;
        }
        return lxb_css_syntax_tokenizer_lookup_important_end(tkz, p, end, stop_ch);
    }
    return lxb_css_syntax_tokenizer_lookup_important_ch(tkz, p, end, stop_ch);
}
unsafe extern "C" fn lxb_css_syntax_tokenizer_lookup_important_ch(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut p: *const lxb_char_t,
    mut end: *const lxb_char_t,
    stop_ch: lxb_char_t,
) -> bool {
    if !(end.offset_from(p) as ::core::ffi::c_long as size_t >= length_0
        && lexbor_str_data_ncasecmp(
            p,
            &raw const lxb_css_syntax_tokenizer_important as *const lxb_char_t,
            length_0,
        ) as ::core::ffi::c_int != 0)
    {
        return false_0 != 0;
    }
    return lxb_css_syntax_tokenizer_lookup_important_end(
        tkz,
        p.offset(length_0 as isize),
        end,
        stop_ch,
    );
}
unsafe extern "C" fn lxb_css_syntax_tokenizer_lookup_important_end(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut p: *const lxb_char_t,
    mut end: *const lxb_char_t,
    stop_ch: lxb_char_t,
) -> bool {
    while p < end {
        match *p as ::core::ffi::c_int {
            59 => return true_0 != 0,
            13 | 12 | 9 | 32 | 10 => {
                p = p.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {
                return php_zend_type_core::value_is_nonzero(stop_ch as ::core::ffi::c_int)
                    && stop_ch as ::core::ffi::c_int == *p as ::core::ffi::c_int;
            }
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_lookup_declaration_ws_end(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut stop: lxb_css_syntax_token_type_t,
    stop_ch: lxb_char_t,
) -> bool {
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if php_zend_type_core::ptr_is_present((*tkz).first.is_null()) && !(*(*tkz).first).next.is_null() {
        token = (*(*tkz).first).next;
        match (*token).type_0 as ::core::ffi::c_uint {
            12 => {
                if (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    != '!' as i32 as lxb_codepoint_t
                {
                    return lxb_css_syntax_tokenizer_lookup_important(tkz, stop, stop_ch);
                }
                return false_0 != 0;
            }
            19 => return true_0 != 0,
            _ => {
                return (*token).type_0 as ::core::ffi::c_uint
                    == stop_ch as ::core::ffi::c_uint
                    || (*token).type_0 as ::core::ffi::c_uint
                        == LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int
                            as ::core::ffi::c_uint;
            }
        }
    }
    p = (*tkz).in_p;
    end = (*tkz).in_end;
    if p < end {
        match *p as ::core::ffi::c_int {
            59 => return true_0 != 0,
            33 => {
                p = p.offset(1 as ::core::ffi::c_int as isize);
                return lxb_css_syntax_tokenizer_lookup_important_ch(
                    tkz,
                    p,
                    end,
                    stop_ch,
                );
            }
            _ => {
                return php_zend_type_core::value_is_nonzero(stop_ch as ::core::ffi::c_int)
                    && stop_ch as ::core::ffi::c_int == *p as ::core::ffi::c_int;
            }
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_tokenizer_status_noi(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    return lxb_css_syntax_tokenizer_status(tkz);
}
unsafe extern "C" fn run_static_initializers() {
    length = (::core::mem::size_of::<[lxb_char_t; 10]>() as size_t)
        .wrapping_sub(1 as size_t);
    length_0 = (::core::mem::size_of::<[lxb_char_t; 10]>() as size_t)
        .wrapping_sub(1 as size_t);
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
