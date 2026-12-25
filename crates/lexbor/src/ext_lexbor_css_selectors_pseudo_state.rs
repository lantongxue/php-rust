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
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lxb_css_syntax_token_consume(tkz: *mut lxb_css_syntax_tokenizer_t);
    fn lxb_css_syntax_token_error(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        module_name: *const ::core::ffi::c_char,
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_syntax_parser_components_push(
        parser: *mut lxb_css_parser_t,
        comp: *const lxb_css_syntax_cb_components_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_anb_handler(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        anb: *mut lxb_css_syntax_anb_t,
    ) -> lxb_status_t;
    fn lxb_css_parser_fail(parser: *mut lxb_css_parser_t, status: lxb_status_t) -> bool;
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_failed(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_unexpected_data(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
    ) -> bool;
    fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_state_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_complex_list(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_relative_list(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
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
pub type lxb_css_log_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_LOG_SYNTAX_ERROR: lxb_css_log_type_t = 3;
pub const LXB_CSS_LOG_ERROR: lxb_css_log_type_t = 2;
pub const LXB_CSS_LOG_WARNING: lxb_css_log_type_t = 1;
pub const LXB_CSS_LOG_INFO: lxb_css_log_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_message_t {
    pub text: lexbor_str_t,
    pub type_0: lxb_css_log_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_anb_t {
    pub a: ::core::ffi::c_long,
    pub b: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_anb_of_t {
    pub anb: lxb_css_syntax_anb_t,
    pub of: *mut lxb_css_selector_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_contains_t {
    pub str_0: lexbor_str_t,
    pub insensitive: bool,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_parser_state_set(
    mut parser: *mut lxb_css_parser_t,
    mut state: lxb_css_parser_state_f,
) {
    (*(*parser).rules).state = state;
}
static mut lxb_css_selectors_comp: lxb_css_syntax_cb_components_t = unsafe {
    lxb_css_syntax_cb_components {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_state_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_selectors_state_pseudo_of_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    }
};
#[inline]
unsafe extern "C" fn lxb_css_selectors_state_pseudo_anb_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_selectors_state_pseudo_anb(parser, token, ctx);
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
        (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
            lxb_css_selector_list_t,
        >();
        return lxb_css_parser_failed(parser);
    }
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function__undef(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_fail(
        parser,
        LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_current(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_dir(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_fail(
        parser,
        LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_has(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_relative_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_is(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_lang(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_fail(
        parser,
        LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_not(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_child(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_of_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_col(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_anb_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_last_child(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_of_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_last_col(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_anb_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_last_of_type(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_anb_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_nth_of_type(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_pseudo_anb_begin(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_where(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*(*parser).selectors).list_last = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_element_function__undef(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function_lexbor_contains(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut current_block: u64;
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut contains: *mut lxb_css_selector_contains_t = ::core::ptr::null_mut::<
        lxb_css_selector_contains_t,
    >();
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut length: size_t = 0;
    selectors = (*parser).selectors;
    selector = (*(*selectors).list_last).last;
    loop {
        match (*token).type_0 as ::core::ffi::c_uint {
            5 => {
                data = (*token).types.string.data;
                length = (*token).types.string.length;
                break;
            }
            1 => {
                data = (*token).types.ident.data;
                length = (*token).types.ident.length;
                break;
            }
            10 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status != 0;
                }
            }
            _ => {
                lxb_css_parser_unexpected_data(parser, token);
                return lxb_css_parser_failed(parser);
            }
        }
    }
    contains = lexbor_mraw_alloc(
        (*(*parser).memory).mraw,
        ::core::mem::size_of::<lxb_css_selector_contains_t>() as size_t,
    ) as *mut lxb_css_selector_contains_t;
    if php_zend_type_core::ptr_is_absent(contains.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    (*contains).insensitive = false_0 != 0;
    str = &raw mut (*contains).str_0;
    (*str).data = lexbor_mraw_alloc(
        (*(*parser).memory).mraw,
        length.wrapping_add(1 as size_t),
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    memcpy(
        (*str).data as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        length,
    );
    (*str).length = length;
    *(*str).data.offset(length as isize) = '\0' as i32 as lxb_char_t;
    (*selector).u.pseudo.data = contains as *mut ::core::ffi::c_void;
    loop {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return (*(*parser).tkz).status != 0;
        }
        match (*token).type_0 as ::core::ffi::c_uint {
            28 => {
                current_block = 1924505913685386279;
                break;
            }
            10 => {
                continue;
            }
            1 => {}
            _ => {
                current_block = 5015703418827534696;
                break;
            }
        }
        data = (*token).types.ident.data;
        length = (*token).types.ident.length;
        if php_zend_type_core::value_is_one(length)
            && (*data as ::core::ffi::c_int == 'i' as i32
                || *data as ::core::ffi::c_int == 'I' as i32)
        {
            current_block = 1118134448028020070;
            break;
        } else {
            current_block = 5015703418827534696;
            break;
        }
    }
    match current_block {
        1118134448028020070 => {
            (*contains).insensitive = true_0 != 0;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return (*(*parser).tkz).status != 0;
            }
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status != 0;
                }
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 5015703418827534696;
            } else {
                current_block = 1924505913685386279;
            }
        }
        _ => {}
    }
    match current_block {
        5015703418827534696 => {
            lexbor_mraw_free(
                (*(*parser).memory).mraw,
                (*contains).str_0.data as *mut ::core::ffi::c_void,
            );
            lexbor_mraw_free(
                (*(*parser).memory).mraw,
                contains as *mut ::core::ffi::c_void,
            );
            lxb_css_parser_unexpected_data(parser, token);
            return lxb_css_parser_failed(parser);
        }
        _ => {
            (*(*parser).selectors).list = ::core::ptr::null_mut::<
                lxb_css_selector_list_t,
            >();
            return lxb_css_parser_success(parser);
        }
    };
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_anb(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    let mut anbof: *mut lxb_css_selector_anb_of_t = ::core::ptr::null_mut::<
        lxb_css_selector_anb_of_t,
    >();
    selectors = (*parser).selectors;
    anbof = lexbor_mraw_alloc(
        (*(*parser).memory).mraw,
        ::core::mem::size_of::<lxb_css_selector_anb_of_t>() as size_t,
    ) as *mut lxb_css_selector_anb_of_t;
    if php_zend_type_core::ptr_is_absent(anbof.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    (*parser).status = lxb_css_syntax_anb_handler(parser, token, &raw mut (*anbof).anb);
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lexbor_mraw_free((*(*parser).memory).mraw, anbof as *mut ::core::ffi::c_void);
        return true_0 != 0;
    }
    list = (*selectors).list_last;
    (*(*list).last).u.pseudo.data = anbof as *mut ::core::ffi::c_void;
    (*anbof).of = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_of_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    let mut ident: *mut lxb_css_syntax_token_ident_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_ident_t,
    >();
    static mut of: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b"of\0")
    };
    selectors = (*parser).selectors;
    lxb_css_selectors_state_pseudo_anb(parser, token, ctx);
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
        (*selectors).list_last = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if lxb_css_syntax_token_error(
                    parser,
                    token,
                    b"Selectors\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                return lxb_css_parser_memory_fail(parser);
            }
        }
        return lxb_css_parser_failed(parser);
    }
    list = (*selectors).list_last;
    (*selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
        }
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ident = token as *mut lxb_css_syntax_token_ident_t;
        if (*ident).length
            == (::core::mem::size_of::<[lxb_char_t; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && lexbor_str_data_ncasecmp(
                (*ident).data,
                &raw const of as *const lxb_char_t,
                (*ident).length,
            ) as ::core::ffi::c_int != 0
        {
            lxb_css_syntax_token_consume((*parser).tkz);
            (*selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
            (*selectors).list_last = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            rule = lxb_css_syntax_parser_components_push(
                parser,
                &raw const lxb_css_selectors_comp,
                Some(
                    lxb_css_selectors_state_pseudo_of_back
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
                list as *mut ::core::ffi::c_void,
                LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
            );
            if php_zend_type_core::ptr_is_absent(rule.is_null()) {
                lexbor_mraw_free(
                    (*(*parser).memory).mraw,
                    (*(*list).last).u.pseudo.data,
                );
                return lxb_css_parser_memory_fail(parser);
            }
            lxb_css_parser_state_set(
                parser,
                Some(
                    lxb_css_selectors_state_complex_list
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            );
            return true_0 != 0;
        }
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_of_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut anbof: *mut lxb_css_selector_anb_of_t = ::core::ptr::null_mut::<
        lxb_css_selector_anb_of_t,
    >();
    let mut list: *mut lxb_css_selector_list_t = ctx as *mut lxb_css_selector_list_t;
    anbof = (*(*list).last).u.pseudo.data as *mut lxb_css_selector_anb_of_t;
    (*anbof).of = (*(*parser).selectors).list;
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_of_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    (*(*parser).selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    return lxb_css_parser_success(parser);
}
