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
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_css_rule_list_serialize(
        list: *const lxb_css_rule_list_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_rule_at_destroy(
        at: *mut lxb_css_rule_at_t,
        self_destroy: bool,
    ) -> *mut lxb_css_rule_at_t;
    fn lxb_css_make_data(
        parser: *mut lxb_css_parser_t,
        str: *mut lexbor_str_t,
        begin: size_t,
        end: size_t,
    ) -> lxb_status_t;
    fn lxb_css_serialize_str_handler(
        style: *const ::core::ffi::c_void,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        cb: lxb_css_style_serialize_f,
    ) -> lxb_status_t;
    fn lxb_css_at_rule__undef_prelude(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule__undef_prelude_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule__undef_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
    fn lxb_css_at_rule__undef_prelude_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule__undef_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule__custom_prelude(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule__custom_prelude_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule__custom_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
    fn lxb_css_at_rule__custom_prelude_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule__custom_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_namespace_prelude(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_namespace_prelude_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_namespace_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
    fn lxb_css_at_rule_namespace_prelude_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_namespace_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_media_prelude(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_media_prelude_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_media_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
    fn lxb_css_at_rule_media_prelude_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_media_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_font_face_prelude(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_font_face_prelude_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_at_rule_font_face_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
    fn lxb_css_at_rule_font_face_prelude_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_at_rule_font_face_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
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
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_memory {
    pub objs: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub tree: *mut lexbor_mraw_t,
    pub ref_count: size_t,
}
pub type lxb_css_memory_t = lxb_css_memory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_parser {
    pub tkz: *mut lxb_css_syntax_tokenizer_t,
    pub selectors: *mut lxb_css_selectors_t,
    pub memory: *mut lxb_css_memory_t,
    pub rules_begin: *mut lxb_css_syntax_rule_t,
    pub rules_end: *mut lxb_css_syntax_rule_t,
    pub rules: *mut lxb_css_syntax_rule_t,
    pub states_begin: *mut lxb_css_parser_state_t,
    pub states_end: *mut lxb_css_parser_state_t,
    pub states: *mut lxb_css_parser_state_t,
    pub types_begin: *mut lxb_css_syntax_token_type_t,
    pub types_end: *mut lxb_css_syntax_token_type_t,
    pub types_pos: *mut lxb_css_syntax_token_type_t,
    pub token_end: lxb_css_syntax_token_t,
    pub str_0: lexbor_str_t,
    pub str_size: size_t,
    pub log: *mut lxb_css_log_t,
    pub stage: lxb_css_parser_stage_t,
    pub offset: lxb_css_syntax_declaration_offset_t,
    pub loop_0: bool,
    pub fake_null: bool,
    pub my_tkz: bool,
    pub status: lxb_status_t,
}
pub type lxb_css_syntax_declaration_offset_t = lxb_css_syntax_declaration_offset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_declaration_offset {
    pub value_begin: size_t,
    pub value_end: size_t,
    pub important_begin: size_t,
    pub important_end: size_t,
    pub end: size_t,
}
pub type lxb_css_parser_stage_t = ::core::ffi::c_uint;
pub const LXB_CSS_PARSER_END: lxb_css_parser_stage_t = 3;
pub const LXB_CSS_PARSER_STOP: lxb_css_parser_stage_t = 2;
pub const LXB_CSS_PARSER_RUN: lxb_css_parser_stage_t = 1;
pub const LXB_CSS_PARSER_CLEAN: lxb_css_parser_stage_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_t {
    pub messages: lexbor_array_obj_t,
    pub mraw: *mut lexbor_mraw_t,
    pub self_mraw: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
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
pub type lxb_css_parser_state_t = lxb_css_parser_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_parser_state {
    pub state: lxb_css_parser_state_f,
    pub context: *mut ::core::ffi::c_void,
    pub root: bool,
}
pub type lxb_css_parser_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
pub type lxb_css_parser_t = lxb_css_parser;
pub type lxb_css_syntax_rule_t = lxb_css_syntax_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_rule {
    pub phase: lxb_css_syntax_state_f,
    pub state: lxb_css_parser_state_f,
    pub back: lxb_css_syntax_state_f,
    pub back_state: lxb_css_parser_state_f,
    pub context: *mut ::core::ffi::c_void,
    pub context_old: *mut ::core::ffi::c_void,
    pub returned: *mut ::core::ffi::c_void,
    pub cbx: C2RustUnnamed_0,
    pub offset: size_t,
    pub deep: size_t,
    pub begin: size_t,
    pub block_end: lxb_css_syntax_token_type_t,
    pub nested: bool,
    pub skip_consume: bool,
    pub important: bool,
    pub failed: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub cb: *const lxb_css_syntax_cb_base_t,
    pub list_rules: *const lxb_css_syntax_cb_list_rules_t,
    pub at_rule: *const lxb_css_syntax_cb_at_rule_t,
    pub qualified_rule: *const lxb_css_syntax_cb_qualified_rule_t,
    pub components: *const lxb_css_syntax_cb_components_t,
    pub declarations: *const lxb_css_syntax_cb_declarations_t,
    pub func: *const lxb_css_syntax_cb_function_t,
    pub block: *const lxb_css_syntax_cb_block_t,
    pub pipe: *const lxb_css_syntax_cb_pipe_t,
    pub user: *mut ::core::ffi::c_void,
}
pub type lxb_css_syntax_cb_pipe_t = lxb_css_syntax_cb_pipe;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_pipe {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_base_t = lxb_css_syntax_cb_base;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_base {
    pub failed: lxb_css_parser_state_f,
    pub end: lxb_css_syntax_cb_done_f,
}
pub type lxb_css_syntax_cb_done_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> lxb_status_t,
>;
pub type lxb_css_syntax_cb_block_t = lxb_css_syntax_cb_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_block {
    pub cb: lxb_css_syntax_cb_base_t,
    pub next: lxb_css_parser_state_f,
    pub at_rule: lxb_css_syntax_begin_at_rule_f,
    pub declarations: lxb_css_syntax_begin_declarations_f,
    pub qualified_rule: lxb_css_syntax_begin_qualified_rule_f,
}
pub type lxb_css_syntax_begin_qualified_rule_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_qualified_rule_t,
>;
pub type lxb_css_syntax_cb_qualified_rule_t = lxb_css_syntax_cb_qualified_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_qualified_rule {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
    pub prelude_end: lxb_css_syntax_cb_done_f,
    pub block: lxb_css_syntax_begin_block_f,
}
pub type lxb_css_syntax_begin_block_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t,
>;
pub type lxb_css_syntax_begin_declarations_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_declarations_t,
>;
pub type lxb_css_syntax_cb_declarations_t = lxb_css_syntax_cb_declarations;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_declarations {
    pub cb: lxb_css_syntax_cb_base_t,
    pub name: lxb_css_syntax_declaration_name_f,
    pub end: lxb_css_syntax_declaration_end_f,
}
pub type lxb_css_syntax_declaration_end_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        *const lxb_css_syntax_token_t,
        *mut lxb_css_syntax_declaration_offset_t,
        bool,
        bool,
    ) -> lxb_status_t,
>;
pub type lxb_css_syntax_declaration_name_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> lxb_css_parser_state_f,
>;
pub type lxb_css_syntax_begin_at_rule_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_at_rule_t,
>;
pub type lxb_css_syntax_cb_at_rule_t = lxb_css_syntax_cb_at_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_at_rule {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
    pub prelude_end: lxb_css_syntax_cb_done_f,
    pub block: lxb_css_syntax_begin_block_f,
}
pub type lxb_css_syntax_cb_function_t = lxb_css_syntax_cb_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_function {
    pub cb: lxb_css_syntax_cb_base_t,
    pub value: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_components_t = lxb_css_syntax_cb_components;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_components {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_list_rules_t = lxb_css_syntax_cb_list_rules;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_list_rules {
    pub cb: lxb_css_syntax_cb_base_t,
    pub next: lxb_css_parser_state_f,
    pub at_rule: lxb_css_syntax_begin_at_rule_f,
    pub qualified_rule: lxb_css_syntax_begin_qualified_rule_f,
}
pub type lxb_css_syntax_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut lxb_css_syntax_rule_t,
    ) -> *const lxb_css_syntax_token_t,
>;
pub type lxb_css_selectors_t = lxb_css_selectors;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selectors {
    pub list: *mut lxb_css_selector_list_t,
    pub list_last: *mut lxb_css_selector_list_t,
    pub parent: *mut lxb_css_selector_t,
    pub combinator: lxb_css_selector_combinator_t,
    pub comb_default: lxb_css_selector_combinator_t,
    pub error: uintptr_t,
    pub status: bool,
    pub err_in_function: bool,
    pub failed: bool,
}
pub type lxb_css_selector_combinator_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_COMBINATOR__LAST_ENTRY: lxb_css_selector_combinator_t = 6;
pub const LXB_CSS_SELECTOR_COMBINATOR_CELL: lxb_css_selector_combinator_t = 5;
pub const LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING: lxb_css_selector_combinator_t = 4;
pub const LXB_CSS_SELECTOR_COMBINATOR_SIBLING: lxb_css_selector_combinator_t = 3;
pub const LXB_CSS_SELECTOR_COMBINATOR_CHILD: lxb_css_selector_combinator_t = 2;
pub const LXB_CSS_SELECTOR_COMBINATOR_CLOSE: lxb_css_selector_combinator_t = 1;
pub const LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT: lxb_css_selector_combinator_t = 0;
pub type lxb_css_selector_t = lxb_css_selector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector {
    pub type_0: lxb_css_selector_type_t,
    pub combinator: lxb_css_selector_combinator_t,
    pub name: lexbor_str_t,
    pub ns: lexbor_str_t,
    pub u: lxb_css_selector_u,
    pub next: *mut lxb_css_selector_t,
    pub prev: *mut lxb_css_selector_t,
    pub list: *mut lxb_css_selector_list_t,
}
pub type lxb_css_selector_list_t = lxb_css_selector_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_list {
    pub first: *mut lxb_css_selector_t,
    pub last: *mut lxb_css_selector_t,
    pub parent: *mut lxb_css_selector_t,
    pub next: *mut lxb_css_selector_list_t,
    pub prev: *mut lxb_css_selector_list_t,
    pub memory: *mut lxb_css_memory_t,
    pub specificity: lxb_css_selector_specificity_t,
}
pub type lxb_css_selector_specificity_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union lxb_css_selector_u {
    pub attribute: lxb_css_selector_attribute_t,
    pub pseudo: lxb_css_selector_pseudo_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_pseudo_t {
    pub type_0: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_attribute_t {
    pub match_0: lxb_css_selector_match_t,
    pub modifier: lxb_css_selector_modifier_t,
    pub value: lexbor_str_t,
}
pub type lxb_css_selector_modifier_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MODIFIER__LAST_ENTRY: lxb_css_selector_modifier_t = 3;
pub const LXB_CSS_SELECTOR_MODIFIER_S: lxb_css_selector_modifier_t = 2;
pub const LXB_CSS_SELECTOR_MODIFIER_I: lxb_css_selector_modifier_t = 1;
pub const LXB_CSS_SELECTOR_MODIFIER_UNSET: lxb_css_selector_modifier_t = 0;
pub type lxb_css_selector_match_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MATCH__LAST_ENTRY: lxb_css_selector_match_t = 6;
pub const LXB_CSS_SELECTOR_MATCH_SUBSTRING: lxb_css_selector_match_t = 5;
pub const LXB_CSS_SELECTOR_MATCH_SUFFIX: lxb_css_selector_match_t = 4;
pub const LXB_CSS_SELECTOR_MATCH_PREFIX: lxb_css_selector_match_t = 3;
pub const LXB_CSS_SELECTOR_MATCH_DASH: lxb_css_selector_match_t = 2;
pub const LXB_CSS_SELECTOR_MATCH_INCLUDE: lxb_css_selector_match_t = 1;
pub const LXB_CSS_SELECTOR_MATCH_EQUAL: lxb_css_selector_match_t = 0;
pub type lxb_css_selector_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_TYPE__LAST_ENTRY: lxb_css_selector_type_t = 10;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT_FUNCTION: lxb_css_selector_type_t = 9;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT: lxb_css_selector_type_t = 8;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION: lxb_css_selector_type_t = 7;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS: lxb_css_selector_type_t = 6;
pub const LXB_CSS_SELECTOR_TYPE_ATTRIBUTE: lxb_css_selector_type_t = 5;
pub const LXB_CSS_SELECTOR_TYPE_CLASS: lxb_css_selector_type_t = 4;
pub const LXB_CSS_SELECTOR_TYPE_ID: lxb_css_selector_type_t = 3;
pub const LXB_CSS_SELECTOR_TYPE_ELEMENT: lxb_css_selector_type_t = 2;
pub const LXB_CSS_SELECTOR_TYPE_ANY: lxb_css_selector_type_t = 1;
pub const LXB_CSS_SELECTOR_TYPE__UNDEF: lxb_css_selector_type_t = 0;
pub type lxb_css_syntax_tokenizer_t = lxb_css_syntax_tokenizer;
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
pub type lxb_css_style_create_f = Option<
    unsafe extern "C" fn(*mut lxb_css_memory_t) -> *mut ::core::ffi::c_void,
>;
pub type lxb_css_style_serialize_f = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        lexbor_serialize_cb_f,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_css_style_destroy_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_memory_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_css_rule_t = lxb_css_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule {
    pub type_0: lxb_css_rule_type_t,
    pub next: *mut lxb_css_rule_t,
    pub prev: *mut lxb_css_rule_t,
    pub parent: *mut lxb_css_rule_t,
    pub memory: *mut lxb_css_memory_t,
    pub ref_count: size_t,
}
pub type lxb_css_rule_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_RULE_DECLARATION: lxb_css_rule_type_t = 7;
pub const LXB_CSS_RULE_DECLARATION_LIST: lxb_css_rule_type_t = 6;
pub const LXB_CSS_RULE_BAD_STYLE: lxb_css_rule_type_t = 5;
pub const LXB_CSS_RULE_STYLE: lxb_css_rule_type_t = 4;
pub const LXB_CSS_RULE_AT_RULE: lxb_css_rule_type_t = 3;
pub const LXB_CSS_RULE_LIST: lxb_css_rule_type_t = 2;
pub const LXB_CSS_RULE_STYLESHEET: lxb_css_rule_type_t = 1;
pub const LXB_CSS_RULE_UNDEF: lxb_css_rule_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_list {
    pub rule: lxb_css_rule_t,
    pub first: *mut lxb_css_rule_t,
    pub last: *mut lxb_css_rule_t,
}
pub type lxb_css_rule_list_t = lxb_css_rule_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_at {
    pub rule: lxb_css_rule_t,
    pub type_0: uintptr_t,
    pub u: C2RustUnnamed_1,
    pub name_begin: size_t,
    pub prelude_begin: size_t,
    pub prelude_end: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub undef: *mut lxb_css_at_rule__undef_t,
    pub custom: *mut lxb_css_at_rule__custom_t,
    pub font_face: *mut lxb_css_at_rule_font_face_t,
    pub media: *mut lxb_css_at_rule_media_t,
    pub ns: *mut lxb_css_at_rule_namespace_t,
    pub user: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_at_rule_namespace_t {
    pub reserved: uintptr_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_at_rule_media_t {
    pub block: *mut lxb_css_rule_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_at_rule_font_face_t {
    pub block: *mut lxb_css_rule_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_at_rule__custom_t {
    pub name: lexbor_str_t,
    pub prelude: lexbor_str_t,
    pub block: *mut lxb_css_rule_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_at_rule__undef_t {
    pub type_0: lxb_css_at_rule_type_t,
    pub prelude: lexbor_str_t,
    pub block: *mut lxb_css_rule_list_t,
}
pub type lxb_css_at_rule_type_t = uintptr_t;
pub type lxb_css_rule_at_t = lxb_css_rule_at;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_entry_at_rule_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
    pub cbs: *const ::core::ffi::c_void,
    pub create: lxb_css_style_create_f,
    pub destroy: lxb_css_style_destroy_f,
    pub serialize: lxb_css_style_serialize_f,
    pub initial: *mut ::core::ffi::c_void,
}
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_CSS_AT_RULE__LAST_ENTRY: C2RustUnnamed_2 = 5;
pub const LXB_CSS_AT_RULE_NAMESPACE: C2RustUnnamed_2 = 4;
pub const LXB_CSS_AT_RULE_MEDIA: C2RustUnnamed_2 = 3;
pub const LXB_CSS_AT_RULE_FONT_FACE: C2RustUnnamed_2 = 2;
pub const LXB_CSS_AT_RULE__CUSTOM: C2RustUnnamed_2 = 1;
pub const LXB_CSS_AT_RULE__UNDEF: C2RustUnnamed_2 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_rule_create(
    mut memory: *mut lxb_css_memory_t,
    mut size: size_t,
    mut type_0: lxb_css_rule_type_t,
) -> *mut lxb_css_rule_t {
    let mut rule: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    rule = lexbor_mraw_calloc((*memory).tree, size) as *mut lxb_css_rule_t;
    if php_zend_type_core::ptr_is_absent(rule.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_rule_t>();
    }
    (*rule).type_0 = type_0;
    (*rule).memory = memory;
    return rule;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_at_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_at_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_at_t>() as size_t,
        LXB_CSS_RULE_AT_RULE,
    ) as *mut lxb_css_rule_at_t;
}
static mut lxb_css_at_rule__undef_cb: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_at_rule__undef_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_at_rule__undef_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_at_rule__undef_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_at_rule__undef_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_at_rule__undef_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_at_rule__custom_cb: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_at_rule__custom_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_at_rule__custom_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_at_rule__custom_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_at_rule__custom_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_at_rule__custom_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_at_rule_font_face_cb: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_at_rule_font_face_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_at_rule_font_face_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_at_rule_font_face_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_at_rule_font_face_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_at_rule_font_face_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_at_rule_media_cb: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_at_rule_media_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_at_rule_media_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_at_rule_media_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_at_rule_media_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_at_rule_media_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_at_rule_namespace_cb: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_at_rule_namespace_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_at_rule_namespace_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_at_rule_namespace_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_at_rule_namespace_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_at_rule_namespace_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_at_rule_data: [lxb_css_entry_at_rule_data_t; 5] = unsafe {
    [
        lxb_css_entry_at_rule_data_t {
            name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as uintptr_t,
            cbs: &raw const lxb_css_at_rule__undef_cb as *const ::core::ffi::c_void,
            create: Some(
                lxb_css_at_rule__undef_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_at_rule__undef_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_at_rule__undef_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: ::core::ptr::null::<::core::ffi::c_void>()
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_at_rule_data_t {
            name: b"#\xD1\x81ustom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as uintptr_t,
            cbs: &raw const lxb_css_at_rule__custom_cb as *const ::core::ffi::c_void,
            create: Some(
                lxb_css_at_rule__custom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_at_rule__custom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_at_rule__custom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as uintptr_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_at_rule_data_t {
            name: b"font-face\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_AT_RULE_FONT_FACE as ::core::ffi::c_int as uintptr_t,
            cbs: &raw const lxb_css_at_rule_font_face_cb as *const ::core::ffi::c_void,
            create: Some(
                lxb_css_at_rule_font_face_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_at_rule_font_face_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_at_rule_font_face_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: NULL,
        },
        lxb_css_entry_at_rule_data_t {
            name: b"media\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_AT_RULE_MEDIA as ::core::ffi::c_int as uintptr_t,
            cbs: &raw const lxb_css_at_rule_media_cb as *const ::core::ffi::c_void,
            create: Some(
                lxb_css_at_rule_media_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_at_rule_media_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_at_rule_media_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: NULL,
        },
        lxb_css_entry_at_rule_data_t {
            name: b"namespace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_AT_RULE_NAMESPACE as ::core::ffi::c_int as uintptr_t,
            cbs: &raw const lxb_css_at_rule_namespace_cb as *const ::core::ffi::c_void,
            create: Some(
                lxb_css_at_rule_namespace_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_at_rule_namespace_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_at_rule_namespace_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: NULL,
        },
    ]
};
static mut lxb_css_at_rule_shs: [lexbor_shs_entry_t; 6] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 6];
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_entry_at_rule_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_at_rule_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_entry_at_rule_data_t>();
    }
    return (*entry).value as *const lxb_css_entry_at_rule_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_by_id(
    mut id: uintptr_t,
) -> *const lxb_css_entry_at_rule_data_t {
    return (&raw const lxb_css_at_rule_data as *const lxb_css_entry_at_rule_data_t)
        .offset(id as isize) as *const lxb_css_entry_at_rule_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_create(
    mut parser: *mut lxb_css_parser_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
    mut out_entry: *mut *const lxb_css_entry_at_rule_data_t,
) -> *mut lxb_css_rule_at_t {
    let mut current_block: u64;
    let mut prop: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut entry: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    let mut custom: *mut lxb_css_at_rule__custom_t = ::core::ptr::null_mut::<
        lxb_css_at_rule__custom_t,
    >();
    let mut at: *mut lxb_css_rule_at_t = ::core::ptr::null_mut::<lxb_css_rule_at_t>();
    at = lxb_css_rule_at_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(at.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_rule_at_t>();
    }
    entry = lxb_css_at_rule_by_name(name, length);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        entry = lxb_css_at_rule_by_id(
            LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as uintptr_t,
        );
        prop = (*entry).create.expect("non-null function pointer")((*parser).memory);
        if php_zend_type_core::ptr_is_absent(prop.is_null()) {
            current_block = 2772743603114201011;
        } else {
            custom = prop as *mut lxb_css_at_rule__custom_t;
            lexbor_str_init(&raw mut (*custom).name, (*(*parser).memory).mraw, length);
            if php_zend_type_core::ptr_is_absent((*custom).name.data.is_null()) {
                current_block = 2772743603114201011;
            } else {
                memcpy(
                    (*custom).name.data as *mut ::core::ffi::c_void,
                    name as *const ::core::ffi::c_void,
                    length,
                );
                (*custom).name.length = length;
                *(*custom).name.data.offset((*custom).name.length as isize) = 0
                    as lxb_char_t;
                current_block = 13056961889198038528;
            }
        }
    } else {
        prop = (*entry).create.expect("non-null function pointer")((*parser).memory);
        if php_zend_type_core::ptr_is_absent(prop.is_null()) {
            current_block = 2772743603114201011;
        } else {
            current_block = 13056961889198038528;
        }
    }
    match current_block {
        2772743603114201011 => {
            if php_zend_type_core::ptr_is_present(prop.is_null()) {
                (*entry)
                    .destroy
                    .expect(
                        "non-null function pointer",
                    )((*parser).memory, prop, true_0 != 0);
            }
            if php_zend_type_core::ptr_is_present(at.is_null()) {
                lxb_css_rule_at_destroy(at, true_0 != 0);
            }
            if php_zend_type_core::ptr_is_present(out_entry.is_null()) {
                *out_entry = ::core::ptr::null::<lxb_css_entry_at_rule_data_t>();
            }
            return ::core::ptr::null_mut::<lxb_css_rule_at_t>();
        }
        _ => {
            (*at).type_0 = (*entry).unique;
            (*at).u.user = prop;
            if php_zend_type_core::ptr_is_present(out_entry.is_null()) {
                *out_entry = entry;
            }
            return at;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut value: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_at_rule_type_t,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    data = lxb_css_at_rule_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return value;
    }
    return (*data)
        .destroy
        .expect("non-null function pointer")(memory, value, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_convert_to_undef(
    mut parser: *mut lxb_css_parser_t,
    mut at: *mut lxb_css_rule_at_t,
) -> lxb_status_t {
    let mut undef: *mut lxb_css_at_rule__undef_t = ::core::ptr::null_mut::<
        lxb_css_at_rule__undef_t,
    >();
    undef = lxb_css_at_rule__undef_create((*parser).memory)
        as *mut lxb_css_at_rule__undef_t;
    if php_zend_type_core::ptr_is_absent(undef.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*undef).type_0 = (*at).type_0 as lxb_css_at_rule_type_t;
    lxb_css_at_rule_destroy(
        (*parser).memory,
        at as *mut ::core::ffi::c_void,
        (*undef).type_0,
        false_0 != 0,
    );
    (*at).type_0 = LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as uintptr_t;
    (*at).u.undef = undef;
    return lxb_css_make_data(
        parser,
        &raw mut (*(*at).u.undef).prelude,
        (*at).prelude_begin,
        (*at).prelude_end,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_serialize(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_at_rule_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    data = lxb_css_at_rule_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    return (*data).serialize.expect("non-null function pointer")(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_serialize_str(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_at_rule_type_t,
    mut mraw: *mut lexbor_mraw_t,
    mut str: *mut lexbor_str_t,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    data = lxb_css_at_rule_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_css_serialize_str_handler(style, str, mraw, (*data).serialize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_serialize_name(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_at_rule_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    if type_0 == LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as lxb_css_at_rule_type_t {
        return lxb_css_at_rule__undef_serialize_name(style, cb, ctx)
    } else if type_0
        == LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as lxb_css_at_rule_type_t
    {
        return lxb_css_at_rule__custom_serialize_name(style, cb, ctx)
    }
    data = lxb_css_at_rule_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_serialize_name_str(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_at_rule_type_t,
    mut mraw: *mut lexbor_mraw_t,
    mut str: *mut lexbor_str_t,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    if type_0 == LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as lxb_css_at_rule_type_t {
        return lxb_css_serialize_str_handler(
            style,
            str,
            mraw,
            Some(
                lxb_css_at_rule__undef_serialize_name
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
        )
    } else if type_0
        == LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as lxb_css_at_rule_type_t
    {
        return lxb_css_serialize_str_handler(
            style,
            str,
            mraw,
            Some(
                lxb_css_at_rule__custom_serialize_name
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
        )
    }
    data = lxb_css_at_rule_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        lexbor_str_init(str, mraw, (*data).length);
        if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    lexbor_str_append(str, mraw, (*data).name, (*data).length);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_at_rule__undef_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        return NULL;
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).mraw, style);
    }
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_serialize(
    mut at: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    let mut undef: *const lxb_css_at_rule__undef_t = at
        as *const lxb_css_at_rule__undef_t;
    static mut wc_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b" \0")
    };
    static mut lb_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"{\0")
    };
    static mut rb_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"}\0")
    };
    static mut sm_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b";\0")
    };
    data = lxb_css_at_rule_by_id((*undef).type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_present((*undef).prelude.data.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const wc_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )((*undef).prelude.data, (*undef).prelude.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_present((*undef).block.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const lb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_list_serialize((*undef).block, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const rb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const sm_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_serialize_name(
    mut at: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    let mut undef: *const lxb_css_at_rule__undef_t = at
        as *const lxb_css_at_rule__undef_t;
    data = lxb_css_at_rule_by_id((*undef).type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_at_rule__custom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        return NULL;
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).mraw, style);
    }
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_serialize(
    mut at: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut custom: *const lxb_css_at_rule__custom_t = at
        as *const lxb_css_at_rule__custom_t;
    static mut ws_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b" \0")
    };
    static mut lb_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"{\0")
    };
    static mut rb_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"}\0")
    };
    if php_zend_type_core::ptr_is_present((*custom).prelude.data.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const ws_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )((*custom).prelude.data, (*custom).prelude.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_present((*custom).block.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const lb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_list_serialize((*custom).block, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const rb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_serialize_name(
    mut at: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut custom: *const lxb_css_at_rule__custom_t = at
        as *const lxb_css_at_rule__custom_t;
    return cb
        .expect(
            "non-null function pointer",
        )((*custom).name.data, (*custom).name.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_at_rule_media_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_at_rule__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_at_rule_namespace_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_at_rule__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_at_rule_font_face_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_at_rule__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_serialize(
    mut font_face: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut ff: *const lxb_css_at_rule_font_face_t = font_face
        as *const lxb_css_at_rule_font_face_t;
    static mut lb_str: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b" {\0")
    };
    static mut rb_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"}\0")
    };
    if php_zend_type_core::ptr_is_present((*ff).block.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const lb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_list_serialize((*ff).block, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const rb_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn run_static_initializers() {
    lxb_css_at_rule_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"media\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_at_rule_data
                as *const lxb_css_entry_at_rule_data_t)
                .offset(LXB_CSS_AT_RULE_MEDIA as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_at_rule_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-face\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_at_rule_data
                as *const lxb_css_entry_at_rule_data_t)
                .offset(LXB_CSS_AT_RULE_FONT_FACE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_at_rule_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"namespace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_at_rule_data
                as *const lxb_css_entry_at_rule_data_t)
                .offset(LXB_CSS_AT_RULE_NAMESPACE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_at_rule_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
