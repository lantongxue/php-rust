#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lxb_css_log_format(
        log: *mut lxb_css_log_t,
        type_0: lxb_css_log_type_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_token(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> *mut lxb_css_syntax_token_t;
    fn lxb_css_syntax_token_consume(tkz: *mut lxb_css_syntax_tokenizer_t);
    fn lxb_css_syntax_tokenizer_lookup_colon(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> bool;
    fn lxb_css_syntax_tokenizer_lookup_important(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        stop: lxb_css_syntax_token_type_t,
        stop_ch: lxb_char_t,
    ) -> bool;
    fn lxb_css_syntax_tokenizer_lookup_declaration_ws_end(
        tkz: *mut lxb_css_syntax_tokenizer_t,
        stop: lxb_css_syntax_token_type_t,
        stop_ch: lxb_char_t,
    ) -> bool;
    fn lxb_css_syntax_stack_expand(
        parser: *mut lxb_css_parser_t,
        count: size_t,
    ) -> lxb_status_t;
    fn lxb_css_parser_types_push(
        parser: *mut lxb_css_parser_t,
        type_0: lxb_css_syntax_token_type_t,
    ) -> lxb_status_t;
    fn lxb_css_state_success(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_state_stop(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_state_blank(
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_parser_token_end(
    mut parser: *mut lxb_css_parser_t,
    mut offset: size_t,
) -> *const lxb_css_syntax_token_t {
    (*parser).token_end.offset = offset as uintptr_t;
    return &raw mut (*parser).token_end;
}
static mut lxb_css_err_rc: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
#[inline]
unsafe extern "C" fn lxb_css_syntax_parser_failed(
    mut parser: *mut lxb_css_parser_t,
    mut status: lxb_status_t,
) -> *const lxb_css_syntax_token_t {
    (*parser).status = status;
    return ::core::ptr::null::<lxb_css_syntax_token_t>();
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_parser_do_phase_again(
    mut parser: *mut lxb_css_parser_t,
) -> *const lxb_css_syntax_token_t {
    (*parser).fake_null = true_0 != 0;
    return ::core::ptr::null::<lxb_css_syntax_token_t>();
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_parser_call_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> *const lxb_css_syntax_token_t {
    let mut rules: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    lxb_css_syntax_parser_stack_pop(parser);
    rules = (*parser).rules;
    if (*parser).rules <= (*parser).rules_begin {
        (*rules).state = Some(
            lxb_css_state_stop
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ) as lxb_css_parser_state_f;
        return token;
    }
    return (*rules).back.expect("non-null function pointer")(parser, token, rules);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_run(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    (*parser).loop_0 = true_0 != 0;
    loop {
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            if (*parser).fake_null {
                (*parser).fake_null = false_0 != 0;
            } else {
                return (*parser).status
            }
        } else {
            while (*(*parser).rules)
                .state
                .expect(
                    "non-null function pointer",
                )(parser, token, (*(*parser).rules).context) as ::core::ffi::c_int
                == false_0
            {}
        }
        if !(*parser).loop_0 {
            break;
        }
    }
    return (*parser).status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_token(
    mut parser: *mut lxb_css_parser_t,
) -> *const lxb_css_syntax_token_t {
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    let mut rule: *mut lxb_css_syntax_rule_t = (*parser).rules;
    token = lxb_css_syntax_token((*parser).tkz);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
    }
    return (*rule).phase.expect("non-null function pointer")(parser, token, rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_token_wo_ws(
    mut parser: *mut lxb_css_parser_t,
) -> *const lxb_css_syntax_token_t {
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_syntax_parser_token(parser);
    }
    return token;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_consume(
    mut parser: *mut lxb_css_parser_t,
) {
    if !(*(*parser).rules).skip_consume {
        lxb_css_syntax_token_consume((*parser).tkz);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_list_rules_push(
    mut parser: *mut lxb_css_parser_t,
    mut cb_rules: *const lxb_css_syntax_cb_list_rules_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_list_rules
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: Some(
            lxb_css_state_blank
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        back: Some(
            lxb_css_syntax_parser_list_rules_back
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 {
            list_rules: cb_rules,
        },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: false,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_at_rule_push(
    mut parser: *mut lxb_css_parser_t,
    mut at_rule: *const lxb_css_syntax_cb_at_rule_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
    mut nested: bool,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_at_rule
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: (*at_rule).prelude,
        back: Some(
            lxb_css_syntax_parser_at_back_to_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 {
            at_rule: at_rule,
        },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: nested,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_qualified_push(
    mut parser: *mut lxb_css_parser_t,
    mut qualified: *const lxb_css_syntax_cb_qualified_rule_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
    mut nested: bool,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_qualified_rule
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: (*qualified).prelude,
        back: Some(
            lxb_css_syntax_parser_qualified_back_to_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 {
            qualified_rule: qualified,
        },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: nested,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_block_push(
    mut parser: *mut lxb_css_parser_t,
    mut block: *const lxb_css_syntax_cb_block_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_block
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: Some(
            lxb_css_state_blank
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        back: Some(
            lxb_css_syntax_parser_block_back
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 { block: block },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: LXB_CSS_SYNTAX_TOKEN_UNDEF,
        nested: false,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_declarations_push(
    mut parser: *mut lxb_css_parser_t,
    mut declr: *const lxb_css_syntax_cb_declarations_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
    mut name_validate: bool,
    mut nested: bool,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut phase: lxb_css_syntax_state_f = None;
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    phase = (if !name_validate {
        Some(
            lxb_css_syntax_parser_declarations_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        )
    } else {
        Some(
            lxb_css_syntax_parser_declarations_validate
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        )
    }) as lxb_css_syntax_state_f;
    *rule = lxb_css_syntax_rule {
        phase: phase,
        state: Some(
            lxb_css_state_blank
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        back: Some(
            lxb_css_syntax_parser_declaration_back_to_value
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 {
            declarations: declr,
        },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: nested,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_components_push(
    mut parser: *mut lxb_css_parser_t,
    mut comp: *const lxb_css_syntax_cb_components_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_components
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: (*comp).prelude,
        back: Some(
            lxb_css_syntax_parser_components_back_to_value
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 {
            components: comp,
        },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: false,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_function_push(
    mut parser: *mut lxb_css_parser_t,
    mut func: *const lxb_css_syntax_cb_function_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_function
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: (*func).value,
        back: Some(
            lxb_css_syntax_parser_function_back
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 { func: func },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: LXB_CSS_SYNTAX_TOKEN_UNDEF,
        nested: false,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_pipe_push(
    mut parser: *mut lxb_css_parser_t,
    mut pipe: *const lxb_css_syntax_cb_pipe_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if (*parser).rules.offset(1 as ::core::ffi::c_int as isize) >= (*parser).rules_end {
        (*parser).status = lxb_css_syntax_stack_expand(parser, 1 as size_t);
        if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
        }
    }
    (*(*parser).rules).back_state = back;
    (*parser).rules = (*parser).rules.offset(1);
    rule = (*parser).rules;
    *rule = lxb_css_syntax_rule {
        phase: Some(
            lxb_css_syntax_parser_pipe
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        state: (*pipe).prelude,
        back: Some(
            lxb_css_syntax_parser_pipe_back
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ),
        back_state: None,
        context: ctx,
        context_old: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        returned: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        cbx: C2RustUnnamed_0 { pipe: pipe },
        offset: 0,
        deep: 0,
        begin: 0,
        block_end: stop,
        nested: false,
        skip_consume: false,
        important: false,
        failed: false,
    };
    return rule;
}
unsafe extern "C" fn lxb_css_syntax_parser_stack_pop(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_syntax_rule_t {
    let fresh0 = (*parser).rules;
    (*parser).rules = (*parser).rules.offset(-1);
    return fresh0;
}
unsafe extern "C" fn lxb_css_syntax_parser_list_rules(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).skip_consume = true_0 != 0;
    loop {
        (*rule).offset = (*token)
            .offset
            .wrapping_add(
                (*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t,
            ) as size_t;
        match (*token).type_0 as ::core::ffi::c_uint {
            10 | 17 | 16 => {
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
            }
            3 => {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_list_rules_at
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                current_block = 3512920355445576850;
                break;
            }
            27 => {
                current_block = 17806910910573613658;
                break;
            }
            _ => {
                if (*rule).block_end as ::core::ffi::c_uint
                    == (*token).type_0 as ::core::ffi::c_uint
                    && php_zend_type_core::value_is_zero((*rule).deep)
                {
                    current_block = 17806910910573613658;
                    break;
                } else {
                    current_block = 1856101646708284338;
                    break;
                }
            }
        }
    }
    match current_block {
        17806910910573613658 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
            return lxb_css_parser_token_end(parser, 0 as size_t);
        }
        1856101646708284338 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_list_rules_qualified
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
        }
        _ => {}
    }
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_list_rules_at(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut list_rules: *const lxb_css_syntax_cb_list_rules_t = (*rule).cbx.list_rules;
    return lxb_css_syntax_parser_at_begin(
        parser,
        token,
        rule,
        (*list_rules).next,
        (*list_rules).at_rule,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_syntax_parser_list_rules_qualified(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut qualified_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut qualified: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut cb: lxb_css_syntax_begin_qualified_rule_f = None;
    let mut list_rules: *const lxb_css_syntax_cb_list_rules_t = ::core::ptr::null::<
        lxb_css_syntax_cb_list_rules_t,
    >();
    let mut cb_qualified: *const lxb_css_syntax_cb_qualified_rule_t = ::core::ptr::null::<
        lxb_css_syntax_cb_qualified_rule_t,
    >();
    qualified_ctx = NULL;
    list_rules = (*rule).cbx.list_rules;
    cb = (*list_rules).qualified_rule;
    (*rule).skip_consume = false_0 != 0;
    cb_qualified = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut qualified_ctx);
    if php_zend_type_core::ptr_is_absent(cb_qualified.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    qualified = lxb_css_syntax_parser_qualified_push(
        parser,
        cb_qualified,
        (*list_rules).next,
        qualified_ctx,
        (*rule).block_end,
        false_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(qualified.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
        );
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_list_rules_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_list_rules
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = true_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_at_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
    mut back_state: lxb_css_parser_state_f,
    mut cb: lxb_css_syntax_begin_at_rule_f,
    mut nested: bool,
) -> *const lxb_css_syntax_token_t {
    let mut at_rule_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut at_rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut cb_at_rule: *const lxb_css_syntax_cb_at_rule_t = ::core::ptr::null::<
        lxb_css_syntax_cb_at_rule_t,
    >();
    at_rule_ctx = NULL;
    (*rule).skip_consume = false_0 != 0;
    cb_at_rule = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut at_rule_ctx);
    if php_zend_type_core::ptr_is_absent(cb_at_rule.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    at_rule = lxb_css_syntax_parser_at_rule_push(
        parser,
        cb_at_rule,
        back_state,
        at_rule_ctx,
        (*rule).block_end,
        nested,
    );
    if php_zend_type_core::ptr_is_absent(at_rule.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
        );
    }
    lxb_css_syntax_token_consume((*parser).tkz);
    token = lxb_css_syntax_token((*parser).tkz);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_token_consume((*parser).tkz);
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_at_rule(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    let mut msg: *const lxb_css_log_message_t = ::core::ptr::null::<
        lxb_css_log_message_t,
    >();
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).offset = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    if (*rule).block_end as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
        && php_zend_type_core::value_is_zero((*rule).deep)
    {
        (*rule).phase = Some(
            lxb_css_syntax_parser_at_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ) as lxb_css_syntax_state_f;
    } else {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                );
                current_block = 2873832966593178012;
            }
            2 | 23 => {
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                );
                current_block = 2873832966593178012;
            }
            25 => {
                if php_zend_type_core::value_is_zero((*rule).deep) {
                    (*rule).phase = Some(
                        lxb_css_syntax_parser_at_block
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut lxb_css_syntax_rule_t,
                            ) -> *const lxb_css_syntax_token_t,
                    ) as lxb_css_syntax_state_f;
                    (*rule).back = Some(
                        lxb_css_syntax_parser_end_back
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut lxb_css_syntax_rule_t,
                            ) -> *const lxb_css_syntax_token_t,
                    ) as lxb_css_syntax_state_f;
                    (*rule).skip_consume = true_0 != 0;
                    return lxb_css_parser_token_end(parser, (*token).offset as size_t);
                }
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                );
                current_block = 2873832966593178012;
            }
            26 => {
                if php_zend_type_core::value_is_nonzero((*rule).deep) {
                    if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
                    {
                        (*parser).types_pos = (*parser).types_pos.offset(-1);
                        (*rule).deep = (*rule).deep.wrapping_sub(1);
                    }
                    current_block = 17478428563724192186;
                } else {
                    msg = lxb_css_log_format(
                        (*parser).log,
                        LXB_CSS_LOG_SYNTAX_ERROR,
                        b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw const lxb_css_err_rc,
                    );
                    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                        return lxb_css_syntax_parser_failed(
                            parser,
                            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                as lxb_status_t,
                        );
                    }
                    if (*rule).nested {
                        (*rule).phase = Some(
                            lxb_css_syntax_parser_at_prelude_end
                                as unsafe extern "C" fn(
                                    *mut lxb_css_parser_t,
                                    *const lxb_css_syntax_token_t,
                                    *mut lxb_css_syntax_rule_t,
                                ) -> *const lxb_css_syntax_token_t,
                        ) as lxb_css_syntax_state_f;
                        current_block = 10180875127139519238;
                    } else {
                        current_block = 17478428563724192186;
                    }
                }
                match current_block {
                    10180875127139519238 => {}
                    _ => return token,
                }
            }
            22 | 24 => {
                if php_zend_type_core::value_is_nonzero((*rule).deep)
                    && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
                {
                    (*parser).types_pos = (*parser).types_pos.offset(-1);
                    (*rule).deep = (*rule).deep.wrapping_sub(1);
                }
                return token;
            }
            19 => {
                if php_zend_type_core::value_is_zero((*rule).deep) {
                    (*rule).phase = Some(
                        lxb_css_syntax_parser_at_prelude_end_consule_token
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut lxb_css_syntax_rule_t,
                            ) -> *const lxb_css_syntax_token_t,
                    ) as lxb_css_syntax_state_f;
                } else {
                    return token
                }
                current_block = 10180875127139519238;
            }
            27 => {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_at_prelude_end
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                current_block = 10180875127139519238;
            }
            _ => return token,
        }
        match current_block {
            10180875127139519238 => {}
            _ => {
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
        }
    }
    (*rule).skip_consume = true_0 != 0;
    return lxb_css_parser_token_end(parser, (*token).offset as size_t);
}
unsafe extern "C" fn lxb_css_syntax_parser_at_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut at_rule: *const lxb_css_syntax_cb_at_rule_t = (*rule).cbx.at_rule;
    status = (*at_rule)
        .prelude_end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    return lxb_css_syntax_parser_block_begin(
        parser,
        token,
        rule,
        (*at_rule).prelude,
        (*at_rule).block,
    );
}
unsafe extern "C" fn lxb_css_syntax_parser_at_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut at_rule: *const lxb_css_syntax_cb_at_rule_t = (*rule).cbx.at_rule;
    (*rule).phase = Some(
        lxb_css_syntax_parser_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = Some(
        lxb_css_state_success
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut ::core::ffi::c_void,
            ) -> bool,
    ) as lxb_css_parser_state_f;
    status = (*at_rule)
        .prelude_end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_at_prelude_end_consule_token(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut at_rule: *const lxb_css_syntax_cb_at_rule_t = (*rule).cbx.at_rule;
    (*rule).phase = Some(
        lxb_css_syntax_parser_end_consume_token
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    status = (*at_rule)
        .prelude_end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_at_back_to_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_at_rule
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_qualified_rule(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    let mut msg: *const lxb_css_log_message_t = ::core::ptr::null::<
        lxb_css_log_message_t,
    >();
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).offset = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    if !((*rule).block_end as ::core::ffi::c_uint
        == (*token).type_0 as ::core::ffi::c_uint && php_zend_type_core::value_is_zero((*rule).deep))
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                current_block = 4734241427616982247;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            2 | 23 => {
                current_block = 1760194286177680343;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            25 => {
                current_block = 5026192884532505437;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            26 => {
                current_block = 7449063476455210692;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            22 | 24 => {
                current_block = 12837844547765245679;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            27 => {}
            _ => {
                current_block = 17014541118654010563;
                match current_block {
                    17014541118654010563 => return token,
                    7449063476455210692 => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep) {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 11307063007268554308;
                        } else {
                            msg = lxb_css_log_format(
                                (*parser).log,
                                LXB_CSS_LOG_SYNTAX_ERROR,
                                b"%S\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw const lxb_css_err_rc,
                            );
                            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                                return lxb_css_syntax_parser_failed(
                                    parser,
                                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                                        as lxb_status_t,
                                );
                            }
                            if (*rule).nested {
                                current_block = 1360856434145170581;
                            } else {
                                current_block = 11307063007268554308;
                            }
                        }
                        match current_block {
                            1360856434145170581 => {}
                            _ => return token,
                        }
                    }
                    5026192884532505437 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_qualified_rule_block
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).back = Some(
                                lxb_css_syntax_parser_end_back
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            (*rule).skip_consume = true_0 != 0;
                            return lxb_css_parser_token_end(
                                parser,
                                (*token).offset as size_t,
                            );
                        }
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    4734241427616982247 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 11932355480408055363;
                    }
                    1760194286177680343 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 11932355480408055363;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    1360856434145170581 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
        }
    }
    (*rule).phase = Some(
        lxb_css_syntax_parser_qualified_prelude_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).skip_consume = true_0 != 0;
    return lxb_css_parser_token_end(parser, (*token).offset as size_t);
}
unsafe extern "C" fn lxb_css_syntax_parser_qualified_rule_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut qualified_rule: *const lxb_css_syntax_cb_qualified_rule_t = ::core::ptr::null::<
        lxb_css_syntax_cb_qualified_rule_t,
    >();
    qualified_rule = (*rule).cbx.qualified_rule;
    (*parser).status = (*qualified_rule)
        .prelude_end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return ::core::ptr::null::<lxb_css_syntax_token_t>();
    }
    return lxb_css_syntax_parser_block_begin(
        parser,
        token,
        rule,
        (*qualified_rule).prelude,
        (*qualified_rule).block,
    );
}
unsafe extern "C" fn lxb_css_syntax_parser_qualified_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut qualified_rule: *const lxb_css_syntax_cb_qualified_rule_t = ::core::ptr::null::<
        lxb_css_syntax_cb_qualified_rule_t,
    >();
    qualified_rule = (*rule).cbx.qualified_rule;
    (*parser).status = (*qualified_rule)
        .prelude_end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return ::core::ptr::null::<lxb_css_syntax_token_t>();
    }
    (*rule).phase = Some(
        lxb_css_syntax_parser_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = Some(
        lxb_css_state_success
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut ::core::ffi::c_void,
            ) -> bool,
    ) as lxb_css_parser_state_f;
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_qualified_back_to_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_qualified_rule
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_block_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
    mut back_state: lxb_css_parser_state_f,
    mut cb: lxb_css_syntax_begin_block_f,
) -> *const lxb_css_syntax_token_t {
    let mut block_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut block: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut cb_block: *const lxb_css_syntax_cb_block_t = ::core::ptr::null::<
        lxb_css_syntax_cb_block_t,
    >();
    block_ctx = NULL;
    (*rule).skip_consume = false_0 != 0;
    cb_block = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut block_ctx);
    if php_zend_type_core::ptr_is_absent(cb_block.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    block = lxb_css_syntax_parser_block_push(parser, cb_block, back_state, block_ctx);
    if php_zend_type_core::ptr_is_absent(block.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
        );
    }
    lxb_css_syntax_token_consume((*parser).tkz);
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    loop {
        (*rule).offset = (*token)
            .offset
            .wrapping_add(
                (*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t,
            ) as size_t;
        match (*token).type_0 as ::core::ffi::c_uint {
            19 | 10 => {
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
            }
            26 => {
                if php_zend_type_core::value_is_zero((*rule).deep) {
                    current_block = 17216689946888361452;
                    break;
                } else {
                    current_block = 1917311967535052937;
                    break;
                }
            }
            27 => {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_end
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                current_block = 12147880666119273379;
                break;
            }
            3 => {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_block_at
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                current_block = 12147880666119273379;
                break;
            }
            1 => {
                if lxb_css_syntax_tokenizer_lookup_colon((*parser).tkz) {
                    current_block = 4956146061682418353;
                    break;
                } else {
                    current_block = 2497345631158940666;
                    break;
                }
            }
            _ => {
                current_block = 2497345631158940666;
                break;
            }
        }
    }
    match current_block {
        1917311967535052937 => {
            if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
            {
                (*parser).types_pos = (*parser).types_pos.offset(-1);
                (*rule).deep = (*rule).deep.wrapping_sub(1);
            }
            return token;
        }
        2497345631158940666 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_block_qualified
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
        }
        17216689946888361452 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_end_consume_token
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
        }
        4956146061682418353 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_block_declarations
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
        }
        _ => {}
    }
    (*rule).skip_consume = true_0 != 0;
    return lxb_css_parser_token_end(parser, 0 as size_t);
}
unsafe extern "C" fn lxb_css_syntax_parser_block_at(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut block: *const lxb_css_syntax_cb_block_t = (*rule).cbx.block;
    return lxb_css_syntax_parser_at_begin(
        parser,
        token,
        rule,
        (*block).next,
        (*block).at_rule,
        true_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_syntax_parser_block_declarations(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut declr_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut declr_rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut cb: lxb_css_syntax_begin_declarations_f = None;
    let mut block: *const lxb_css_syntax_cb_block_t = ::core::ptr::null::<
        lxb_css_syntax_cb_block_t,
    >();
    let mut cb_declr: *const lxb_css_syntax_cb_declarations_t = ::core::ptr::null::<
        lxb_css_syntax_cb_declarations_t,
    >();
    declr_ctx = NULL;
    block = (*rule).cbx.block;
    cb = (*block).declarations;
    (*rule).skip_consume = false_0 != 0;
    cb_declr = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut declr_ctx);
    if php_zend_type_core::ptr_is_absent(cb_declr.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    declr_rule = lxb_css_syntax_parser_declarations_push(
        parser,
        cb_declr,
        (*block).next,
        declr_ctx,
        LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
        false_0 != 0,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(declr_rule.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
        );
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_block_qualified(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut qualified_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut qualified: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut block: *const lxb_css_syntax_cb_block_t = ::core::ptr::null::<
        lxb_css_syntax_cb_block_t,
    >();
    let mut cb: lxb_css_syntax_begin_qualified_rule_f = None;
    let mut cb_qualified: *const lxb_css_syntax_cb_qualified_rule_t = ::core::ptr::null::<
        lxb_css_syntax_cb_qualified_rule_t,
    >();
    qualified_ctx = NULL;
    block = (*rule).cbx.block;
    cb = (*block).qualified_rule;
    (*rule).skip_consume = false_0 != 0;
    cb_qualified = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut qualified_ctx);
    if php_zend_type_core::ptr_is_absent(cb_qualified.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    qualified = lxb_css_syntax_parser_qualified_push(
        parser,
        cb_qualified,
        (*block).next,
        qualified_ctx,
        LXB_CSS_SYNTAX_TOKEN_SEMICOLON,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(qualified.is_null()) {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
        );
    }
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_block_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_block
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = true_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_validate(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        || !lxb_css_syntax_tokenizer_lookup_colon((*parser).tkz)
    {
        (*rule).phase = Some(
            lxb_css_syntax_parser_declarations_drop
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ) as lxb_css_syntax_state_f;
        (*rule).state = (*(*rule).cbx.cb).failed;
        (*rule).begin = (*token).offset as size_t;
        (*rule).context_old = (*rule).context;
        (*rule).context = NULL;
        (*rule).failed = true_0 != 0;
        (*parser).offset.value_end = 0 as size_t;
        return lxb_css_syntax_token_parser_do_phase_again(parser);
    }
    return lxb_css_syntax_parser_declarations_begin(parser, token, rule);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut declr_ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut cb: lxb_css_syntax_declaration_name_f = None;
    declr_ctx = NULL;
    cb = (*(*rule).cbx.declarations).name;
    (*rule).state = cb
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, &raw mut declr_ctx);
    if (*rule).state.is_none() {
        return lxb_css_syntax_parser_failed(
            parser,
            LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t,
        );
    }
    (*rule).phase = Some(
        lxb_css_syntax_parser_declarations_name
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).context_old = (*rule).context;
    (*rule).context = declr_ctx;
    (*rule).skip_consume = false_0 != 0;
    lxb_css_syntax_token_consume((*parser).tkz);
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_name(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_token_consume((*parser).tkz);
        token = lxb_css_syntax_token((*parser).tkz);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
        }
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<lxb_css_syntax_token_t>();
    }
    lxb_css_syntax_token_consume((*parser).tkz);
    token = lxb_css_syntax_token((*parser).tkz);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_token_consume((*parser).tkz);
        token = lxb_css_syntax_token((*parser).tkz);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
        }
    }
    (*rule).begin = (*token).offset as size_t;
    (*parser).offset.value_end = 0 as size_t;
    (*rule).phase = Some(
        lxb_css_syntax_parser_declarations_value
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    return lxb_css_syntax_parser_declarations_value(parser, token, rule);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_value(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut imp: bool = false;
    let mut offset: size_t = 0;
    let mut status: lxb_status_t = 0;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    loop {
        (*rule).offset = (*token)
            .offset
            .wrapping_add(
                (*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t,
            ) as size_t;
        if (*rule).block_end as ::core::ffi::c_uint
            == (*token).type_0 as ::core::ffi::c_uint && php_zend_type_core::value_is_zero((*rule).deep)
        {
            current_block = 14528948964428215510;
            break;
        }
        match (*token).type_0 as ::core::ffi::c_uint {
            10 => {
                if php_zend_type_core::value_is_nonzero((*rule).deep) {
                    return token;
                }
                imp = lxb_css_syntax_tokenizer_lookup_declaration_ws_end(
                    (*parser).tkz,
                    (*rule).block_end,
                    (if (*rule).block_end as ::core::ffi::c_uint
                        == LXB_CSS_SYNTAX_TOKEN_RC_BRACKET as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        0x7d as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) as lxb_char_t,
                );
                if !imp {
                    return token;
                }
                (*parser).offset.value_end = (*token).offset as size_t;
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    (*rule).important = true_0 != 0;
                    (*parser).offset.important_begin = (*token).offset as size_t;
                    lxb_css_syntax_token_consume((*parser).tkz);
                    token = lxb_css_syntax_token((*parser).tkz);
                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                        return lxb_css_syntax_parser_failed(
                            parser,
                            (*(*parser).tkz).status,
                        );
                    }
                    (*parser).offset.important_end = (*token)
                        .offset
                        .wrapping_add(
                            (*(token as *mut lxb_css_syntax_token_base_t)).length
                                as uintptr_t,
                        ) as size_t;
                    lxb_css_syntax_token_consume((*parser).tkz);
                    token = lxb_css_syntax_token((*parser).tkz);
                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                        return lxb_css_syntax_parser_failed(
                            parser,
                            (*(*parser).tkz).status,
                        );
                    }
                    if (*token).type_0 as ::core::ffi::c_uint
                        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        lxb_css_syntax_token_consume((*parser).tkz);
                        token = lxb_css_syntax_token((*parser).tkz);
                        if php_zend_type_core::ptr_is_absent(token.is_null()) {
                            return lxb_css_syntax_parser_failed(
                                parser,
                                (*(*parser).tkz).status,
                            );
                        }
                    }
                } else {
                    (*parser).offset.important_begin = 0 as size_t;
                    (*parser).offset.important_end = 0 as size_t;
                }
            }
            19 => {
                if php_zend_type_core::value_is_zero((*rule).deep) {
                    (*rule).phase = Some(
                        lxb_css_syntax_parser_declarations_next
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut lxb_css_syntax_rule_t,
                            ) -> *const lxb_css_syntax_token_t,
                    ) as lxb_css_syntax_state_f;
                    offset = (*token).offset as size_t;
                    (*parser).offset.value_begin = (*rule).begin;
                    (*parser).offset.end = offset;
                    if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                        (*parser).offset.value_end = offset;
                        (*parser).offset.important_begin = 0 as size_t;
                        (*parser).offset.important_end = 0 as size_t;
                    }
                    lxb_css_syntax_token_consume((*parser).tkz);
                    return lxb_css_parser_token_end(parser, offset);
                }
                return token;
            }
            12 => {
                if (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    != '!' as i32 as lxb_codepoint_t
                {
                    return token;
                }
                imp = lxb_css_syntax_tokenizer_lookup_important(
                    (*parser).tkz,
                    (*rule).block_end,
                    (if (*rule).block_end as ::core::ffi::c_uint
                        == LXB_CSS_SYNTAX_TOKEN_RC_BRACKET as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        0x7d as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) as lxb_char_t,
                );
                if !imp {
                    return token;
                }
                (*rule).important = true_0 != 0;
                (*parser).offset.value_end = (*token).offset as size_t;
                (*parser).offset.important_begin = (*token).offset as size_t;
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
                (*parser).offset.important_end = (*token)
                    .offset
                    .wrapping_add(
                        (*(token as *mut lxb_css_syntax_token_base_t)).length
                            as uintptr_t,
                    ) as size_t;
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    lxb_css_syntax_token_consume((*parser).tkz);
                    token = lxb_css_syntax_token((*parser).tkz);
                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                        return lxb_css_syntax_parser_failed(
                            parser,
                            (*(*parser).tkz).status,
                        );
                    }
                }
            }
            21 => {
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                );
                current_block = 12961834331865314435;
                break;
            }
            2 | 23 => {
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                );
                current_block = 12961834331865314435;
                break;
            }
            25 => {
                status = lxb_css_parser_types_push(
                    parser,
                    LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                );
                current_block = 12961834331865314435;
                break;
            }
            26 | 22 | 24 => {
                if php_zend_type_core::value_is_nonzero((*rule).deep)
                    && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
                {
                    (*parser).types_pos = (*parser).types_pos.offset(-1);
                    (*rule).deep = (*rule).deep.wrapping_sub(1);
                }
                return token;
            }
            27 => {
                current_block = 14528948964428215510;
                break;
            }
            _ => return token,
        }
    }
    match current_block {
        14528948964428215510 => {
            (*parser).offset.value_begin = (*rule).begin;
            (*parser).offset.end = (*token).offset as size_t;
            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                (*parser).offset.value_end = (*token).offset as size_t;
                (*parser).offset.important_begin = 0 as size_t;
                (*parser).offset.important_end = 0 as size_t;
            }
            (*rule).phase = Some(
                lxb_css_syntax_parser_declaration_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
            (*rule).skip_consume = true_0 != 0;
            return lxb_css_parser_token_end(parser, (*token).offset as size_t);
        }
        _ => {
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return lxb_css_syntax_parser_failed(parser, status);
            }
            (*rule).deep = (*rule).deep.wrapping_add(1);
            return token;
        }
    };
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_drop(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut offset: size_t = 0;
    let mut status: lxb_status_t = 0;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).offset = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    if !((*rule).block_end as ::core::ffi::c_uint
        == (*token).type_0 as ::core::ffi::c_uint && php_zend_type_core::value_is_zero((*rule).deep))
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            19 => {
                current_block = 5448432793071188214;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            21 => {
                current_block = 1755427213534173193;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            2 | 23 => {
                current_block = 3425815108616652110;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            25 => {
                current_block = 182562009829147926;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            26 => {
                current_block = 12491576746588794161;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            22 | 24 => {
                current_block = 3149654308718089054;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
            27 => {}
            _ => {
                current_block = 15946480809576314221;
                match current_block {
                    15946480809576314221 => return token,
                    12491576746588794161 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            if (*rule).nested {
                                current_block = 5098113243332250217;
                            } else {
                                current_block = 18386322304582297246;
                            }
                        } else {
                            if *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                            {
                                (*parser).types_pos = (*parser).types_pos.offset(-1);
                                (*rule).deep = (*rule).deep.wrapping_sub(1);
                            }
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            5098113243332250217 => {}
                            _ => return token,
                        }
                    }
                    5448432793071188214 => {
                        if php_zend_type_core::value_is_zero((*rule).deep) {
                            (*rule).phase = Some(
                                lxb_css_syntax_parser_declarations_next
                                    as unsafe extern "C" fn(
                                        *mut lxb_css_parser_t,
                                        *const lxb_css_syntax_token_t,
                                        *mut lxb_css_syntax_rule_t,
                                    ) -> *const lxb_css_syntax_token_t,
                            ) as lxb_css_syntax_state_f;
                            offset = (*token).offset as size_t;
                            (*parser).offset.value_begin = (*rule).begin;
                            (*parser).offset.end = offset;
                            if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
                                (*parser).offset.value_end = offset;
                                (*parser).offset.important_begin = 0 as size_t;
                                (*parser).offset.important_end = 0 as size_t;
                            }
                            lxb_css_syntax_token_consume((*parser).tkz);
                            return lxb_css_parser_token_end(parser, offset);
                        }
                        return token;
                    }
                    1755427213534173193 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    3425815108616652110 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                        current_block = 18377268871191777778;
                    }
                    182562009829147926 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                        current_block = 18377268871191777778;
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                match current_block {
                    5098113243332250217 => {}
                    _ => {
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return lxb_css_syntax_parser_failed(parser, status);
                        }
                        (*rule).deep = (*rule).deep.wrapping_add(1);
                        return token;
                    }
                }
            }
        }
    }
    (*parser).offset.value_begin = (*rule).begin;
    (*parser).offset.end = (*token).offset as size_t;
    if php_zend_type_core::value_is_zero((*parser).offset.value_end) {
        (*parser).offset.value_end = (*token).offset as size_t;
        (*parser).offset.important_begin = 0 as size_t;
        (*parser).offset.important_end = 0 as size_t;
    }
    (*rule).phase = Some(
        lxb_css_syntax_parser_declaration_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).skip_consume = true_0 != 0;
    return lxb_css_parser_token_end(parser, (*token).offset as size_t);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_next(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut out_rule: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut status: lxb_status_t = 0;
    let mut name: lxb_css_syntax_declaration_name_f = None;
    if (*rule).state
        != Some(
            lxb_css_state_success
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    {
        (*rule).skip_consume = true_0 != 0;
        return lxb_css_parser_token_end(parser, (*token).offset as size_t);
    }
    status = (*(*rule).cbx.declarations)
        .end
        .expect(
            "non-null function pointer",
        )(
        parser,
        (*rule).context_old,
        (*rule).context,
        token,
        &raw mut (*parser).offset,
        (*rule).important,
        (*rule).failed,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    let mut current_block_35: u64;
    loop {
        match (*token).type_0 as ::core::ffi::c_uint {
            19 | 10 => {
                lxb_css_syntax_token_consume((*parser).tkz);
                token = lxb_css_syntax_token((*parser).tkz);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
                }
            }
            27 => {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_declarations_end
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                current_block_35 = 5689316957504528238;
                break;
            }
            1 => {
                if lxb_css_syntax_tokenizer_lookup_colon((*parser).tkz) {
                    current_block_35 = 13586036798005543211;
                    break;
                } else {
                    current_block_35 = 12213493055128581218;
                    break;
                }
            }
            _ => {
                current_block_35 = 12213493055128581218;
                break;
            }
        }
    }
    match current_block_35 {
        13586036798005543211 => {
            out_rule = NULL;
            name = (*(*rule).cbx.declarations).name;
            (*rule).skip_consume = true_0 != 0;
            (*rule).state = name
                .expect(
                    "non-null function pointer",
                )(parser, token, (*rule).context, &raw mut out_rule);
            if (*rule).state.is_none() {
                return lxb_css_syntax_parser_failed(
                    parser,
                    LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                        as lxb_status_t,
                );
            }
            (*rule).context = out_rule;
            lxb_css_syntax_token_consume((*parser).tkz);
            (*rule).phase = Some(
                lxb_css_syntax_parser_declarations_name
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
            (*rule).context = out_rule;
        }
        12213493055128581218 => {
            if (*rule).nested {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_declarations_end
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
            } else {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_declarations_drop
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
                (*rule).state = (*(*rule).cbx.cb).failed;
                (*rule).begin = (*token).offset as size_t;
                (*rule).context = NULL;
                (*rule).failed = true_0 != 0;
                (*parser).offset.value_end = 0 as size_t;
                return lxb_css_syntax_token_parser_do_phase_again(parser);
            }
        }
        _ => {}
    }
    (*rule).skip_consume = false_0 != 0;
    (*rule).important = false_0 != 0;
    (*rule).failed = false_0 != 0;
    return lxb_css_syntax_token_parser_do_phase_again(parser);
}
unsafe extern "C" fn lxb_css_syntax_parser_declaration_back_to_value(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_declarations_value
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_declaration_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    return lxb_css_syntax_parser_declaration_end_handler(
        parser,
        token,
        rule,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_syntax_parser_declaration_end_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
    mut skip_token: bool,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    if (*rule).state
        != Some(
            lxb_css_state_success
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    {
        (*rule).skip_consume = true_0 != 0;
        return lxb_css_parser_token_end(parser, (*token).offset as size_t);
    }
    status = (*(*rule).cbx.declarations)
        .end
        .expect(
            "non-null function pointer",
        )(
        parser,
        (*rule).context_old,
        (*rule).context,
        token,
        &raw mut (*parser).offset,
        (*rule).important,
        (*rule).failed,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    return lxb_css_syntax_parser_declarations_end_h(parser, token, rule, skip_token);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    return lxb_css_syntax_parser_declarations_end_h(parser, token, rule, false_0 != 0);
}
unsafe extern "C" fn lxb_css_syntax_parser_declarations_end_h(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
    mut skip_token: bool,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    (*rule).context = (*rule).context_old;
    status = (*(*rule).cbx.cb)
        .end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, false_0 != 0);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    if skip_token {
        lxb_css_syntax_token_consume((*parser).tkz);
        token = lxb_css_syntax_token((*parser).tkz);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
        }
    }
    return lxb_css_syntax_parser_call_back(parser, token);
}
unsafe extern "C" fn lxb_css_syntax_parser_components(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).offset = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    if !((*rule).block_end as ::core::ffi::c_uint
        == (*token).type_0 as ::core::ffi::c_uint && php_zend_type_core::value_is_zero((*rule).deep))
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                current_block = 15869827964522844507;
                match current_block {
                    11446687632901319839 => return token,
                    15869827964522844507 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                    }
                    7019997512684127307 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                    }
                    15022917351791060390 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
            2 | 23 => {
                current_block = 7019997512684127307;
                match current_block {
                    11446687632901319839 => return token,
                    15869827964522844507 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                    }
                    7019997512684127307 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                    }
                    15022917351791060390 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
            25 => {
                current_block = 15022917351791060390;
                match current_block {
                    11446687632901319839 => return token,
                    15869827964522844507 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                    }
                    7019997512684127307 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                    }
                    15022917351791060390 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
            26 | 22 | 24 => {
                current_block = 15297707084638226184;
                match current_block {
                    11446687632901319839 => return token,
                    15869827964522844507 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                    }
                    7019997512684127307 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                    }
                    15022917351791060390 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
            27 => {}
            _ => {
                current_block = 11446687632901319839;
                match current_block {
                    11446687632901319839 => return token,
                    15869827964522844507 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RS_BRACKET,
                        );
                    }
                    7019997512684127307 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
                        );
                    }
                    15022917351791060390 => {
                        status = lxb_css_parser_types_push(
                            parser,
                            LXB_CSS_SYNTAX_TOKEN_RC_BRACKET,
                        );
                    }
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*rule).deep)
                            && *(*parser)
                                .types_pos
                                .offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uint
                                == (*token).type_0 as ::core::ffi::c_uint
                        {
                            (*parser).types_pos = (*parser).types_pos.offset(-1);
                            (*rule).deep = (*rule).deep.wrapping_sub(1);
                        }
                        return token;
                    }
                }
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return lxb_css_syntax_parser_failed(parser, status);
                }
                (*rule).deep = (*rule).deep.wrapping_add(1);
                return token;
            }
        }
    }
    (*rule).phase = Some(
        lxb_css_syntax_parser_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).skip_consume = true_0 != 0;
    return lxb_css_parser_token_end(parser, (*token).offset as size_t);
}
unsafe extern "C" fn lxb_css_syntax_parser_components_back_to_value(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_components
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_function(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    if (*rule).offset > (*token).offset as size_t {
        return token;
    }
    (*rule).offset = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    match (*token).type_0 as ::core::ffi::c_uint {
        21 => {
            status = lxb_css_parser_types_push(parser, LXB_CSS_SYNTAX_TOKEN_RS_BRACKET);
            current_block = 224731115979188411;
        }
        2 | 23 => {
            status = lxb_css_parser_types_push(
                parser,
                LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS,
            );
            current_block = 224731115979188411;
        }
        25 => {
            status = lxb_css_parser_types_push(parser, LXB_CSS_SYNTAX_TOKEN_RC_BRACKET);
            current_block = 224731115979188411;
        }
        24 => {
            if php_zend_type_core::value_is_zero((*rule).deep) {
                (*rule).phase = Some(
                    lxb_css_syntax_parser_end_consume_token
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut lxb_css_syntax_rule_t,
                        ) -> *const lxb_css_syntax_token_t,
                ) as lxb_css_syntax_state_f;
            } else {
                if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
                {
                    (*parser).types_pos = (*parser).types_pos.offset(-1);
                    (*rule).deep = (*rule).deep.wrapping_sub(1);
                }
                return token;
            }
            current_block = 3301674529067098861;
        }
        26 | 22 => {
            if php_zend_type_core::value_is_nonzero((*rule).deep)
                && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
            {
                (*parser).types_pos = (*parser).types_pos.offset(-1);
                (*rule).deep = (*rule).deep.wrapping_sub(1);
            }
            return token;
        }
        27 => {
            (*rule).phase = Some(
                lxb_css_syntax_parser_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut lxb_css_syntax_rule_t,
                    ) -> *const lxb_css_syntax_token_t,
            ) as lxb_css_syntax_state_f;
            current_block = 3301674529067098861;
        }
        _ => return token,
    }
    match current_block {
        3301674529067098861 => {
            (*rule).skip_consume = true_0 != 0;
            return lxb_css_parser_token_end(parser, (*token).offset as size_t);
        }
        _ => {
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return lxb_css_syntax_parser_failed(parser, status);
            }
            (*rule).deep = (*rule).deep.wrapping_add(1);
            return token;
        }
    };
}
unsafe extern "C" fn lxb_css_syntax_parser_function_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_function
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_pipe(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    if (*rule).block_end as ::core::ffi::c_uint == (*token).type_0 as ::core::ffi::c_uint
        && php_zend_type_core::value_is_zero((*rule).deep)
        || (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*rule).phase = Some(
            lxb_css_syntax_parser_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_rule_t,
                ) -> *const lxb_css_syntax_token_t,
        ) as lxb_css_syntax_state_f;
        (*rule).skip_consume = true_0 != 0;
        return lxb_css_parser_token_end(parser, (*token).offset as size_t);
    }
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_pipe_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_pipe
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = (*rule).back_state;
    (*rule).skip_consume = false_0 != 0;
    return token;
}
unsafe extern "C" fn lxb_css_syntax_parser_end_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    (*rule).phase = Some(
        lxb_css_syntax_parser_end
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut lxb_css_syntax_rule_t,
            ) -> *const lxb_css_syntax_token_t,
    ) as lxb_css_syntax_state_f;
    (*rule).state = Some(
        lxb_css_state_blank
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut ::core::ffi::c_void,
            ) -> bool,
    ) as lxb_css_parser_state_f;
    return token;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut base: *mut lxb_css_syntax_cb_base_t = ::core::ptr::null_mut::<
        lxb_css_syntax_cb_base_t,
    >();
    (*rule).skip_consume = true_0 != 0;
    if (*rule).state
        != Some(
            lxb_css_state_success
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    {
        return lxb_css_parser_token_end(parser, (*token).offset as size_t);
    }
    base = (*rule).cbx.user as *mut lxb_css_syntax_cb_base_t;
    status = (*base)
        .end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    (*rule).skip_consume = false_0 != 0;
    return lxb_css_syntax_parser_call_back(parser, token);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parser_end_consume_token(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut rule: *mut lxb_css_syntax_rule_t,
) -> *const lxb_css_syntax_token_t {
    let mut status: lxb_status_t = 0;
    let mut base: *mut lxb_css_syntax_cb_base_t = ::core::ptr::null_mut::<
        lxb_css_syntax_cb_base_t,
    >();
    (*rule).skip_consume = true_0 != 0;
    if (*rule).state
        != Some(
            lxb_css_state_success
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    {
        return lxb_css_parser_token_end(parser, (*token).offset as size_t);
    }
    base = (*rule).cbx.user as *mut lxb_css_syntax_cb_base_t;
    status = (*base)
        .end
        .expect(
            "non-null function pointer",
        )(parser, token, (*rule).context, (*rule).failed);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_syntax_parser_failed(parser, status);
    }
    (*rule).skip_consume = false_0 != 0;
    lxb_css_syntax_token_consume((*parser).tkz);
    token = lxb_css_syntax_token((*parser).tkz);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_syntax_parser_failed(parser, (*(*parser).tkz).status);
    }
    return lxb_css_syntax_parser_call_back(parser, token);
}
unsafe extern "C" fn run_static_initializers() {
    lxb_css_err_rc = lexbor_str_t {
        data: b"Unexpected token in qualified rule: RC_BRACKET\0" as *const u8
            as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 47]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
