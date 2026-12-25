#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_syntax_token_consume(tkz: *mut lxb_css_syntax_tokenizer_t);
    fn lxb_css_at_rule_create(
        parser: *mut lxb_css_parser_t,
        name: *const lxb_char_t,
        length: size_t,
        out_entry: *mut *const lxb_css_entry_at_rule_data_t,
    ) -> *mut lxb_css_rule_at_t;
    fn lxb_css_property__undef_create(
        memory: *mut lxb_css_memory_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_selectors_clean(selectors: *mut lxb_css_selectors_t);
    fn lxb_css_rule_style_destroy(
        style: *mut lxb_css_rule_style_t,
        self_destroy: bool,
    ) -> *mut lxb_css_rule_style_t;
    fn lxb_css_rule_declaration_destroy(
        declr: *mut lxb_css_rule_declaration_t,
        self_destroy: bool,
    ) -> *mut lxb_css_rule_declaration_t;
    fn lxb_css_parser_stop(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_failed(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_memory_fail_null(
        parser: *mut lxb_css_parser_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_memory_fail_status(parser: *mut lxb_css_parser_t) -> lxb_status_t;
    fn lxb_css_declaration_create(
        parser: *mut lxb_css_parser_t,
        name: *const lxb_char_t,
        length: size_t,
        out_entry: *mut *const lxb_css_entry_data_t,
    ) -> *mut lxb_css_rule_declaration_t;
    fn lxb_css_selectors_state_complex_list(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_make_data(
        parser: *mut lxb_css_parser_t,
        str: *mut lexbor_str_t,
        begin: size_t,
        end: size_t,
    ) -> lxb_status_t;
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
pub struct lxb_css_rule_style {
    pub rule: lxb_css_rule_t,
    pub selector: *mut lxb_css_selector_list_t,
    pub declarations: *mut lxb_css_rule_declaration_list_t,
    pub child: *mut lxb_css_rule_list_t,
    pub prelude_begin: size_t,
    pub prelude_end: size_t,
}
pub type lxb_css_rule_declaration_list_t = lxb_css_rule_declaration_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_declaration_list {
    pub rule: lxb_css_rule_t,
    pub first: *mut lxb_css_rule_t,
    pub last: *mut lxb_css_rule_t,
    pub count: size_t,
}
pub type lxb_css_rule_style_t = lxb_css_rule_style;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_bad_style {
    pub rule: lxb_css_rule_t,
    pub selectors: lexbor_str_t,
    pub declarations: *mut lxb_css_rule_declaration_list_t,
    pub child: *mut lxb_css_rule_list_t,
    pub prelude_begin: size_t,
    pub prelude_end: size_t,
}
pub type lxb_css_rule_bad_style_t = lxb_css_rule_bad_style;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_declaration {
    pub rule: lxb_css_rule_t,
    pub type_0: uintptr_t,
    pub u: C2RustUnnamed_1,
    pub offset: lxb_css_rule_declaration_offset_t,
    pub important: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_declaration_offset_t {
    pub name_begin: size_t,
    pub name_end: size_t,
    pub value_begin: size_t,
    pub value_end: size_t,
    pub important_begin: size_t,
    pub important_end: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub undef: *mut lxb_css_property__undef_t,
    pub custom: *mut lxb_css_property__custom_t,
    pub display: *mut lxb_css_property_display_t,
    pub order: *mut lxb_css_property_order_t,
    pub visibility: *mut lxb_css_property_visibility_t,
    pub width: *mut lxb_css_property_width_t,
    pub height: *mut lxb_css_property_height_t,
    pub box_sizing: *mut lxb_css_property_box_sizing_t,
    pub margin: *mut lxb_css_property_margin_t,
    pub margin_top: *mut lxb_css_property_margin_top_t,
    pub margin_right: *mut lxb_css_property_margin_right_t,
    pub margin_bottom: *mut lxb_css_property_margin_bottom_t,
    pub margin_left: *mut lxb_css_property_margin_left_t,
    pub padding: *mut lxb_css_property_padding_t,
    pub padding_top: *mut lxb_css_property_padding_top_t,
    pub padding_right: *mut lxb_css_property_padding_right_t,
    pub padding_bottom: *mut lxb_css_property_padding_bottom_t,
    pub padding_left: *mut lxb_css_property_padding_left_t,
    pub border: *mut lxb_css_property_border_t,
    pub border_top: *mut lxb_css_property_border_top_t,
    pub border_right: *mut lxb_css_property_border_right_t,
    pub border_bottom: *mut lxb_css_property_border_bottom_t,
    pub border_left: *mut lxb_css_property_border_left_t,
    pub border_top_color: *mut lxb_css_property_border_top_color_t,
    pub border_right_color: *mut lxb_css_property_border_right_color_t,
    pub border_bottom_color: *mut lxb_css_property_border_bottom_color_t,
    pub border_left_color: *mut lxb_css_property_border_left_color_t,
    pub background_color: *mut lxb_css_property_background_color_t,
    pub color: *mut lxb_css_property_color_t,
    pub opacity: *mut lxb_css_property_opacity_t,
    pub position: *mut lxb_css_property_position_t,
    pub top: *mut lxb_css_property_top_t,
    pub right: *mut lxb_css_property_right_t,
    pub bottom: *mut lxb_css_property_bottom_t,
    pub left: *mut lxb_css_property_left_t,
    pub inset_block_start: *mut lxb_css_property_inset_block_start_t,
    pub inset_inline_start: *mut lxb_css_property_inset_inline_start_t,
    pub inset_block_end: *mut lxb_css_property_inset_block_end_t,
    pub inset_inline_end: *mut lxb_css_property_inset_inline_end_t,
    pub text_transform: *mut lxb_css_property_text_transform_t,
    pub text_align: *mut lxb_css_property_text_align_t,
    pub text_align_all: *mut lxb_css_property_text_align_all_t,
    pub text_align_last: *mut lxb_css_property_text_align_last_t,
    pub text_justify: *mut lxb_css_property_text_justify_t,
    pub text_indent: *mut lxb_css_property_text_indent_t,
    pub white_space: *mut lxb_css_property_white_space_t,
    pub tab_size: *mut lxb_css_property_tab_size_t,
    pub word_break: *mut lxb_css_property_word_break_t,
    pub line_break: *mut lxb_css_property_line_break_t,
    pub hyphens: *mut lxb_css_property_hyphens_t,
    pub overflow_wrap: *mut lxb_css_property_overflow_wrap_t,
    pub word_wrap: *mut lxb_css_property_word_wrap_t,
    pub word_spacing: *mut lxb_css_property_word_spacing_t,
    pub letter_spacing: *mut lxb_css_property_letter_spacing_t,
    pub hanging_punctuation: *mut lxb_css_property_hanging_punctuation_t,
    pub font_family: *mut lxb_css_property_font_family_t,
    pub font_weight: *mut lxb_css_property_font_weight_t,
    pub font_stretch: *mut lxb_css_property_font_stretch_t,
    pub font_style: *mut lxb_css_property_font_style_t,
    pub font_size: *mut lxb_css_property_font_size_t,
    pub float_reference: *mut lxb_css_property_float_reference_t,
    pub floatp: *mut lxb_css_property_float_t,
    pub clear: *mut lxb_css_property_clear_t,
    pub float_defer: *mut lxb_css_property_float_defer_t,
    pub float_offset: *mut lxb_css_property_float_offset_t,
    pub wrap_flow: *mut lxb_css_property_wrap_flow_t,
    pub wrap_through: *mut lxb_css_property_wrap_through_t,
    pub flex_direction: *mut lxb_css_property_flex_direction_t,
    pub flex_wrap: *mut lxb_css_property_flex_wrap_t,
    pub flex_flow: *mut lxb_css_property_flex_flow_t,
    pub flex: *mut lxb_css_property_flex_t,
    pub flex_grow: *mut lxb_css_property_flex_grow_t,
    pub flex_shrink: *mut lxb_css_property_flex_shrink_t,
    pub flex_basis: *mut lxb_css_property_flex_basis_t,
    pub justify_content: *mut lxb_css_property_justify_content_t,
    pub align_items: *mut lxb_css_property_align_items_t,
    pub align_self: *mut lxb_css_property_align_self_t,
    pub align_content: *mut lxb_css_property_align_content_t,
    pub dominant_baseline: *mut lxb_css_property_dominant_baseline_t,
    pub vertical_align: *mut lxb_css_property_vertical_align_t,
    pub baseline_source: *mut lxb_css_property_baseline_source_t,
    pub alignment_baseline: *mut lxb_css_property_alignment_baseline_t,
    pub baseline_shift: *mut lxb_css_property_baseline_shift_t,
    pub line_height: *mut lxb_css_property_line_height_t,
    pub z_index: *mut lxb_css_property_z_index_t,
    pub direction: *mut lxb_css_property_direction_t,
    pub unicode_bidi: *mut lxb_css_property_unicode_bidi_t,
    pub writing_mode: *mut lxb_css_property_writing_mode_t,
    pub text_orientation: *mut lxb_css_property_text_orientation_t,
    pub text_combine_upright: *mut lxb_css_property_text_combine_upright_t,
    pub overflow_x: *mut lxb_css_property_overflow_x_t,
    pub overflow_y: *mut lxb_css_property_overflow_y_t,
    pub overflow_block: *mut lxb_css_property_overflow_block_t,
    pub overflow_inline: *mut lxb_css_property_overflow_inline_t,
    pub text_overflow: *mut lxb_css_property_text_overflow_t,
    pub text_decoration_line: *mut lxb_css_property_text_decoration_line_t,
    pub text_decoration_style: *mut lxb_css_property_text_decoration_style_t,
    pub text_decoration_color: *mut lxb_css_property_text_decoration_color_t,
    pub text_decoration: *mut lxb_css_property_text_decoration_t,
    pub user: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_t {
    pub line: lxb_css_property_text_decoration_line_t,
    pub style: lxb_css_property_text_decoration_style_t,
    pub color: lxb_css_property_text_decoration_color_t,
}
pub type lxb_css_value_color_t = lxb_css_property_text_decoration_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_color_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub hex: lxb_css_value_color_hex_t,
    pub rgb: lxb_css_value_color_rgba_t,
    pub hsl: lxb_css_value_color_hsla_t,
    pub hwb: lxb_css_value_color_hsla_t,
    pub lab: lxb_css_value_color_lab_t,
    pub lch: lxb_css_value_color_lch_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lch_t {
    pub l: lxb_css_value_number_percentage_t,
    pub c: lxb_css_value_number_percentage_t,
    pub h: lxb_css_value_hue_t,
    pub a: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_percentage_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub number: lxb_css_value_number_t,
    pub percentage: lxb_css_value_percentage_t,
}
pub type lxb_css_value_number_t = lxb_css_value_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
}
pub type lxb_css_value_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_hue_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub number: lxb_css_value_number_t,
    pub angle: lxb_css_value_angle_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_angle_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_angle_t,
}
pub type lxb_css_unit_angle_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_ANGLE__LAST_ENTRY: lxb_css_unit_angle_t = 26;
pub const LXB_CSS_UNIT_TURN: lxb_css_unit_angle_t = 25;
pub const LXB_CSS_UNIT_RAD: lxb_css_unit_angle_t = 24;
pub const LXB_CSS_UNIT_GRAD: lxb_css_unit_angle_t = 23;
pub const LXB_CSS_UNIT_DEG: lxb_css_unit_angle_t = 22;
pub const LXB_CSS_UNIT_ANGLE__BEGIN: lxb_css_unit_angle_t = 22;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lab_t {
    pub l: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub alpha: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hsla_t {
    pub h: lxb_css_value_hue_t,
    pub s: lxb_css_value_percentage_type_t,
    pub l: lxb_css_value_percentage_type_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_type_t {
    pub type_0: lxb_css_value_type_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_rgba_t {
    pub r: lxb_css_value_number_percentage_t,
    pub g: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_t {
    pub rgba: lxb_css_value_color_hex_rgba_t,
    pub type_0: lxb_css_value_color_hex_type_t,
}
pub type lxb_css_value_color_hex_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_8: lxb_css_value_color_hex_type_t = 3;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_6: lxb_css_value_color_hex_type_t = 2;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_4: lxb_css_value_color_hex_type_t = 1;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3: lxb_css_value_color_hex_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_rgba_t {
    pub r: uint8_t,
    pub g: uint8_t,
    pub b: uint8_t,
    pub a: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_style_t {
    pub type_0: lxb_css_text_decoration_style_type_t,
}
pub type lxb_css_text_decoration_style_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_line_t {
    pub type_0: lxb_css_text_decoration_line_type_t,
    pub underline: lxb_css_text_decoration_line_type_t,
    pub overline: lxb_css_text_decoration_line_type_t,
    pub line_through: lxb_css_text_decoration_line_type_t,
    pub blink: lxb_css_text_decoration_line_type_t,
}
pub type lxb_css_text_decoration_line_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_overflow_t {
    pub type_0: lxb_css_text_overflow_type_t,
}
pub type lxb_css_text_overflow_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_inline_t {
    pub type_0: lxb_css_overflow_inline_type_t,
}
pub type lxb_css_overflow_inline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_block_t {
    pub type_0: lxb_css_overflow_block_type_t,
}
pub type lxb_css_overflow_block_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_y_t {
    pub type_0: lxb_css_overflow_y_type_t,
}
pub type lxb_css_overflow_y_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_x_t {
    pub type_0: lxb_css_overflow_x_type_t,
}
pub type lxb_css_overflow_x_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_combine_upright_t {
    pub type_0: lxb_css_text_combine_upright_type_t,
    pub digits: lxb_css_value_integer_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_integer_t {
    pub num: ::core::ffi::c_long,
}
pub type lxb_css_text_combine_upright_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_orientation_t {
    pub type_0: lxb_css_text_orientation_type_t,
}
pub type lxb_css_text_orientation_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_writing_mode_t {
    pub type_0: lxb_css_writing_mode_type_t,
}
pub type lxb_css_writing_mode_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_unicode_bidi_t {
    pub type_0: lxb_css_unicode_bidi_type_t,
}
pub type lxb_css_unicode_bidi_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_direction_t {
    pub type_0: lxb_css_direction_type_t,
}
pub type lxb_css_direction_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_integer_type_t = lxb_css_property_z_index_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_z_index_t {
    pub type_0: lxb_css_value_type_t,
    pub integer: lxb_css_value_integer_t,
}
pub type lxb_css_value_number_length_percentage_t = lxb_css_property_line_height_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_line_height_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_t,
}
pub type lxb_css_unit_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT__LAST_ENTRY: lxb_css_unit_t = 34;
pub const LXB_CSS_UNIT__UNDEF: lxb_css_unit_t = 0;
pub type lxb_css_value_length_percentage_t = lxb_css_property_baseline_shift_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_baseline_shift_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_alignment_baseline_t {
    pub type_0: lxb_css_alignment_baseline_type_t,
}
pub type lxb_css_alignment_baseline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_baseline_source_t {
    pub type_0: lxb_css_baseline_source_type_t,
}
pub type lxb_css_baseline_source_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_vertical_align_t {
    pub type_0: lxb_css_vertical_align_type_t,
    pub alignment: lxb_css_property_alignment_baseline_t,
    pub shift: lxb_css_property_baseline_shift_t,
}
pub type lxb_css_vertical_align_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_dominant_baseline_t {
    pub type_0: lxb_css_dominant_baseline_type_t,
}
pub type lxb_css_dominant_baseline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_content_t {
    pub type_0: lxb_css_align_content_type_t,
}
pub type lxb_css_align_content_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_self_t {
    pub type_0: lxb_css_align_self_type_t,
}
pub type lxb_css_align_self_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_items_t {
    pub type_0: lxb_css_align_items_type_t,
}
pub type lxb_css_align_items_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_justify_content_t {
    pub type_0: lxb_css_justify_content_type_t,
}
pub type lxb_css_justify_content_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_flex_basis_t = lxb_css_property_width_t;
pub type lxb_css_property_width_t = lxb_css_value_length_percentage_t;
pub type lxb_css_value_number_type_t = lxb_css_property_flex_shrink_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_shrink_t {
    pub type_0: lxb_css_value_type_t,
    pub number: lxb_css_value_number_t,
}
pub type lxb_css_property_flex_grow_t = lxb_css_value_number_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_t {
    pub type_0: lxb_css_flex_type_t,
    pub grow: lxb_css_property_flex_grow_t,
    pub shrink: lxb_css_property_flex_shrink_t,
    pub basis: lxb_css_property_flex_basis_t,
}
pub type lxb_css_flex_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_flow_t {
    pub type_direction: lxb_css_flex_direction_type_t,
    pub wrap: lxb_css_flex_wrap_type_t,
}
pub type lxb_css_flex_wrap_type_t = ::core::ffi::c_uint;
pub type lxb_css_flex_direction_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_wrap_t {
    pub type_0: lxb_css_flex_wrap_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_direction_t {
    pub type_0: lxb_css_flex_direction_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_wrap_through_t {
    pub type_0: lxb_css_wrap_through_type_t,
}
pub type lxb_css_wrap_through_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_wrap_flow_t {
    pub type_0: lxb_css_wrap_flow_type_t,
}
pub type lxb_css_wrap_flow_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_float_offset_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_float_defer_t = lxb_css_value_integer_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_clear_t {
    pub type_0: lxb_css_clear_type_t,
}
pub type lxb_css_clear_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_float_t {
    pub type_0: lxb_css_float_type_t,
    pub length: lxb_css_value_length_type_t,
    pub snap_type: lxb_css_float_type_t,
}
pub type lxb_css_float_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_type_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_float_reference_t {
    pub type_0: lxb_css_float_reference_type_t,
}
pub type lxb_css_float_reference_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_length_percentage_type_t = lxb_css_property_font_size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_size_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_percentage_t,
}
pub type lxb_css_value_angle_type_t = lxb_css_property_font_style_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_style_t {
    pub type_0: lxb_css_value_type_t,
    pub angle: lxb_css_value_angle_t,
}
pub type lxb_css_property_font_stretch_t = lxb_css_value_percentage_type_t;
pub type lxb_css_property_font_weight_t = lxb_css_value_number_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_family_t {
    pub first: *mut lxb_css_property_family_name_t,
    pub last: *mut lxb_css_property_family_name_t,
    pub count: size_t,
}
pub type lxb_css_property_family_name_t = lxb_css_property_family_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_family_name {
    pub generic: bool,
    pub u: C2RustUnnamed_7,
    pub next: *mut lxb_css_property_family_name_t,
    pub prev: *mut lxb_css_property_family_name_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub type_0: lxb_css_font_family_type_t,
    pub str_0: lexbor_str_t,
}
pub type lxb_css_font_family_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_hanging_punctuation_t {
    pub type_first: lxb_css_hanging_punctuation_type_t,
    pub force_allow: lxb_css_hanging_punctuation_type_t,
    pub last: lxb_css_hanging_punctuation_type_t,
}
pub type lxb_css_hanging_punctuation_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_letter_spacing_t = lxb_css_value_length_type_t;
pub type lxb_css_property_word_spacing_t = lxb_css_value_length_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_word_wrap_t {
    pub type_0: lxb_css_word_wrap_type_t,
}
pub type lxb_css_word_wrap_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_wrap_t {
    pub type_0: lxb_css_overflow_wrap_type_t,
}
pub type lxb_css_overflow_wrap_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_hyphens_t {
    pub type_0: lxb_css_hyphens_type_t,
}
pub type lxb_css_hyphens_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_line_break_t {
    pub type_0: lxb_css_line_break_type_t,
}
pub type lxb_css_line_break_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_word_break_t {
    pub type_0: lxb_css_word_break_type_t,
}
pub type lxb_css_word_break_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_number_length_t = lxb_css_property_tab_size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_tab_size_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_white_space_t {
    pub type_0: lxb_css_white_space_type_t,
}
pub type lxb_css_white_space_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_indent_t {
    pub length: lxb_css_value_length_percentage_t,
    pub type_0: lxb_css_text_indent_type_t,
    pub hanging: lxb_css_text_indent_type_t,
    pub each_line: lxb_css_text_indent_type_t,
}
pub type lxb_css_text_indent_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_justify_t {
    pub type_0: lxb_css_text_justify_type_t,
}
pub type lxb_css_text_justify_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_last_t {
    pub type_0: lxb_css_text_align_last_type_t,
}
pub type lxb_css_text_align_last_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_all_t {
    pub type_0: lxb_css_text_align_all_type_t,
}
pub type lxb_css_text_align_all_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_t {
    pub type_0: lxb_css_text_align_type_t,
}
pub type lxb_css_text_align_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_transform_t {
    pub type_case: lxb_css_text_transform_type_t,
    pub full_width: lxb_css_text_transform_type_t,
    pub full_size_kana: lxb_css_text_transform_type_t,
}
pub type lxb_css_text_transform_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_inset_inline_end_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_block_end_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_inline_start_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_block_start_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_position_t {
    pub type_0: lxb_css_position_type_t,
}
pub type lxb_css_position_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_opacity_t = lxb_css_value_number_percentage_t;
pub type lxb_css_property_color_t = lxb_css_value_color_t;
pub type lxb_css_property_background_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_left_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_bottom_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_right_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_top_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_t = lxb_css_property_border_left_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_border_left_t {
    pub style: lxb_css_value_type_t,
    pub width: lxb_css_value_length_type_t,
    pub color: lxb_css_value_color_t,
}
pub type lxb_css_property_border_bottom_t = lxb_css_property_border_t;
pub type lxb_css_property_border_right_t = lxb_css_property_border_t;
pub type lxb_css_property_border_top_t = lxb_css_property_border_t;
pub type lxb_css_property_padding_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_padding_t {
    pub top: lxb_css_property_padding_top_t,
    pub right: lxb_css_property_padding_right_t,
    pub bottom: lxb_css_property_padding_bottom_t,
    pub left: lxb_css_property_padding_left_t,
}
pub type lxb_css_property_margin_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_margin_t {
    pub top: lxb_css_property_margin_top_t,
    pub right: lxb_css_property_margin_right_t,
    pub bottom: lxb_css_property_margin_bottom_t,
    pub left: lxb_css_property_margin_left_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_box_sizing_t {
    pub type_0: lxb_css_box_sizing_type_t,
}
pub type lxb_css_box_sizing_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_height_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_visibility_t {
    pub type_0: lxb_css_visibility_type_t,
}
pub type lxb_css_visibility_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_order_t = lxb_css_value_integer_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_display_t {
    pub a: lxb_css_display_type_t,
    pub b: lxb_css_display_type_t,
    pub c: lxb_css_display_type_t,
}
pub type lxb_css_display_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property__custom_t {
    pub name: lexbor_str_t,
    pub value: lexbor_str_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property__undef_t {
    pub type_0: lxb_css_property_type_t,
    pub value: lexbor_str_t,
}
pub type lxb_css_property_type_t = uintptr_t;
pub type lxb_css_rule_declaration_t = lxb_css_rule_declaration;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_at {
    pub rule: lxb_css_rule_t,
    pub type_0: uintptr_t,
    pub u: C2RustUnnamed_9,
    pub name_begin: size_t,
    pub prelude_begin: size_t,
    pub prelude_end: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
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
pub struct lxb_css_entry_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
    pub state: lxb_css_parser_state_f,
    pub create: lxb_css_style_create_f,
    pub destroy: lxb_css_style_destroy_f,
    pub serialize: lxb_css_style_serialize_f,
    pub initial: *mut ::core::ffi::c_void,
}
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
pub const LXB_CSS_PROPERTY__UNDEF: C2RustUnnamed_10 = 0;
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY__LAST_ENTRY: C2RustUnnamed_10 = 103;
pub const LXB_CSS_PROPERTY_Z_INDEX: C2RustUnnamed_10 = 102;
pub const LXB_CSS_PROPERTY_WRITING_MODE: C2RustUnnamed_10 = 101;
pub const LXB_CSS_PROPERTY_WRAP_THROUGH: C2RustUnnamed_10 = 100;
pub const LXB_CSS_PROPERTY_WRAP_FLOW: C2RustUnnamed_10 = 99;
pub const LXB_CSS_PROPERTY_WORD_WRAP: C2RustUnnamed_10 = 98;
pub const LXB_CSS_PROPERTY_WORD_SPACING: C2RustUnnamed_10 = 97;
pub const LXB_CSS_PROPERTY_WORD_BREAK: C2RustUnnamed_10 = 96;
pub const LXB_CSS_PROPERTY_WIDTH: C2RustUnnamed_10 = 95;
pub const LXB_CSS_PROPERTY_WHITE_SPACE: C2RustUnnamed_10 = 94;
pub const LXB_CSS_PROPERTY_VISIBILITY: C2RustUnnamed_10 = 93;
pub const LXB_CSS_PROPERTY_VERTICAL_ALIGN: C2RustUnnamed_10 = 92;
pub const LXB_CSS_PROPERTY_UNICODE_BIDI: C2RustUnnamed_10 = 91;
pub const LXB_CSS_PROPERTY_TOP: C2RustUnnamed_10 = 90;
pub const LXB_CSS_PROPERTY_TEXT_TRANSFORM: C2RustUnnamed_10 = 89;
pub const LXB_CSS_PROPERTY_TEXT_OVERFLOW: C2RustUnnamed_10 = 88;
pub const LXB_CSS_PROPERTY_TEXT_ORIENTATION: C2RustUnnamed_10 = 87;
pub const LXB_CSS_PROPERTY_TEXT_JUSTIFY: C2RustUnnamed_10 = 86;
pub const LXB_CSS_PROPERTY_TEXT_INDENT: C2RustUnnamed_10 = 85;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_STYLE: C2RustUnnamed_10 = 84;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_LINE: C2RustUnnamed_10 = 83;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_COLOR: C2RustUnnamed_10 = 82;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION: C2RustUnnamed_10 = 81;
pub const LXB_CSS_PROPERTY_TEXT_COMBINE_UPRIGHT: C2RustUnnamed_10 = 80;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_LAST: C2RustUnnamed_10 = 79;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_ALL: C2RustUnnamed_10 = 78;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN: C2RustUnnamed_10 = 77;
pub const LXB_CSS_PROPERTY_TAB_SIZE: C2RustUnnamed_10 = 76;
pub const LXB_CSS_PROPERTY_RIGHT: C2RustUnnamed_10 = 75;
pub const LXB_CSS_PROPERTY_POSITION: C2RustUnnamed_10 = 74;
pub const LXB_CSS_PROPERTY_PADDING_TOP: C2RustUnnamed_10 = 73;
pub const LXB_CSS_PROPERTY_PADDING_RIGHT: C2RustUnnamed_10 = 72;
pub const LXB_CSS_PROPERTY_PADDING_LEFT: C2RustUnnamed_10 = 71;
pub const LXB_CSS_PROPERTY_PADDING_BOTTOM: C2RustUnnamed_10 = 70;
pub const LXB_CSS_PROPERTY_PADDING: C2RustUnnamed_10 = 69;
pub const LXB_CSS_PROPERTY_OVERFLOW_Y: C2RustUnnamed_10 = 68;
pub const LXB_CSS_PROPERTY_OVERFLOW_X: C2RustUnnamed_10 = 67;
pub const LXB_CSS_PROPERTY_OVERFLOW_WRAP: C2RustUnnamed_10 = 66;
pub const LXB_CSS_PROPERTY_OVERFLOW_INLINE: C2RustUnnamed_10 = 65;
pub const LXB_CSS_PROPERTY_OVERFLOW_BLOCK: C2RustUnnamed_10 = 64;
pub const LXB_CSS_PROPERTY_ORDER: C2RustUnnamed_10 = 63;
pub const LXB_CSS_PROPERTY_OPACITY: C2RustUnnamed_10 = 62;
pub const LXB_CSS_PROPERTY_MIN_WIDTH: C2RustUnnamed_10 = 61;
pub const LXB_CSS_PROPERTY_MIN_HEIGHT: C2RustUnnamed_10 = 60;
pub const LXB_CSS_PROPERTY_MAX_WIDTH: C2RustUnnamed_10 = 59;
pub const LXB_CSS_PROPERTY_MAX_HEIGHT: C2RustUnnamed_10 = 58;
pub const LXB_CSS_PROPERTY_MARGIN_TOP: C2RustUnnamed_10 = 57;
pub const LXB_CSS_PROPERTY_MARGIN_RIGHT: C2RustUnnamed_10 = 56;
pub const LXB_CSS_PROPERTY_MARGIN_LEFT: C2RustUnnamed_10 = 55;
pub const LXB_CSS_PROPERTY_MARGIN_BOTTOM: C2RustUnnamed_10 = 54;
pub const LXB_CSS_PROPERTY_MARGIN: C2RustUnnamed_10 = 53;
pub const LXB_CSS_PROPERTY_LINE_HEIGHT: C2RustUnnamed_10 = 52;
pub const LXB_CSS_PROPERTY_LINE_BREAK: C2RustUnnamed_10 = 51;
pub const LXB_CSS_PROPERTY_LETTER_SPACING: C2RustUnnamed_10 = 50;
pub const LXB_CSS_PROPERTY_LEFT: C2RustUnnamed_10 = 49;
pub const LXB_CSS_PROPERTY_JUSTIFY_CONTENT: C2RustUnnamed_10 = 48;
pub const LXB_CSS_PROPERTY_INSET_INLINE_START: C2RustUnnamed_10 = 47;
pub const LXB_CSS_PROPERTY_INSET_INLINE_END: C2RustUnnamed_10 = 46;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_START: C2RustUnnamed_10 = 45;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_END: C2RustUnnamed_10 = 44;
pub const LXB_CSS_PROPERTY_HYPHENS: C2RustUnnamed_10 = 43;
pub const LXB_CSS_PROPERTY_HEIGHT: C2RustUnnamed_10 = 42;
pub const LXB_CSS_PROPERTY_HANGING_PUNCTUATION: C2RustUnnamed_10 = 41;
pub const LXB_CSS_PROPERTY_FONT_WEIGHT: C2RustUnnamed_10 = 40;
pub const LXB_CSS_PROPERTY_FONT_STYLE: C2RustUnnamed_10 = 39;
pub const LXB_CSS_PROPERTY_FONT_STRETCH: C2RustUnnamed_10 = 38;
pub const LXB_CSS_PROPERTY_FONT_SIZE: C2RustUnnamed_10 = 37;
pub const LXB_CSS_PROPERTY_FONT_FAMILY: C2RustUnnamed_10 = 36;
pub const LXB_CSS_PROPERTY_FLOAT_REFERENCE: C2RustUnnamed_10 = 35;
pub const LXB_CSS_PROPERTY_FLOAT_OFFSET: C2RustUnnamed_10 = 34;
pub const LXB_CSS_PROPERTY_FLOAT_DEFER: C2RustUnnamed_10 = 33;
pub const LXB_CSS_PROPERTY_FLOAT: C2RustUnnamed_10 = 32;
pub const LXB_CSS_PROPERTY_FLEX_WRAP: C2RustUnnamed_10 = 31;
pub const LXB_CSS_PROPERTY_FLEX_SHRINK: C2RustUnnamed_10 = 30;
pub const LXB_CSS_PROPERTY_FLEX_GROW: C2RustUnnamed_10 = 29;
pub const LXB_CSS_PROPERTY_FLEX_FLOW: C2RustUnnamed_10 = 28;
pub const LXB_CSS_PROPERTY_FLEX_DIRECTION: C2RustUnnamed_10 = 27;
pub const LXB_CSS_PROPERTY_FLEX_BASIS: C2RustUnnamed_10 = 26;
pub const LXB_CSS_PROPERTY_FLEX: C2RustUnnamed_10 = 25;
pub const LXB_CSS_PROPERTY_DOMINANT_BASELINE: C2RustUnnamed_10 = 24;
pub const LXB_CSS_PROPERTY_DISPLAY: C2RustUnnamed_10 = 23;
pub const LXB_CSS_PROPERTY_DIRECTION: C2RustUnnamed_10 = 22;
pub const LXB_CSS_PROPERTY_COLOR: C2RustUnnamed_10 = 21;
pub const LXB_CSS_PROPERTY_CLEAR: C2RustUnnamed_10 = 20;
pub const LXB_CSS_PROPERTY_BOX_SIZING: C2RustUnnamed_10 = 19;
pub const LXB_CSS_PROPERTY_BOTTOM: C2RustUnnamed_10 = 18;
pub const LXB_CSS_PROPERTY_BORDER_TOP_COLOR: C2RustUnnamed_10 = 17;
pub const LXB_CSS_PROPERTY_BORDER_TOP: C2RustUnnamed_10 = 16;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT_COLOR: C2RustUnnamed_10 = 15;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT: C2RustUnnamed_10 = 14;
pub const LXB_CSS_PROPERTY_BORDER_LEFT_COLOR: C2RustUnnamed_10 = 13;
pub const LXB_CSS_PROPERTY_BORDER_LEFT: C2RustUnnamed_10 = 12;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM_COLOR: C2RustUnnamed_10 = 11;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM: C2RustUnnamed_10 = 10;
pub const LXB_CSS_PROPERTY_BORDER: C2RustUnnamed_10 = 9;
pub const LXB_CSS_PROPERTY_BASELINE_SOURCE: C2RustUnnamed_10 = 8;
pub const LXB_CSS_PROPERTY_BASELINE_SHIFT: C2RustUnnamed_10 = 7;
pub const LXB_CSS_PROPERTY_BACKGROUND_COLOR: C2RustUnnamed_10 = 6;
pub const LXB_CSS_PROPERTY_ALIGNMENT_BASELINE: C2RustUnnamed_10 = 5;
pub const LXB_CSS_PROPERTY_ALIGN_SELF: C2RustUnnamed_10 = 4;
pub const LXB_CSS_PROPERTY_ALIGN_ITEMS: C2RustUnnamed_10 = 3;
pub const LXB_CSS_PROPERTY_ALIGN_CONTENT: C2RustUnnamed_10 = 2;
pub const LXB_CSS_PROPERTY__CUSTOM: C2RustUnnamed_10 = 1;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIZE_MAX: usize = usize::MAX;
#[inline]
unsafe extern "C" fn lxb_css_rule_insert_next(
    mut root: *mut lxb_css_rule_t,
    mut rule: *mut lxb_css_rule_t,
) {
    if php_zend_type_core::ptr_is_present((*root).next.is_null()) {
        (*rule).next = (*root).next;
    }
    (*root).next = rule;
    (*rule).prev = root;
}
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
unsafe extern "C" fn lxb_css_rule_list_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_list_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_list_t>() as size_t,
        LXB_CSS_RULE_LIST,
    ) as *mut lxb_css_rule_list_t;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_ref_inc(
    mut rule: *mut lxb_css_rule_t,
) -> lxb_status_t {
    if (SIZE_MAX as size_t).wrapping_sub((*rule).ref_count) == 0 as size_t {
        return LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int as lxb_status_t;
    }
    (*rule).ref_count = (*rule).ref_count.wrapping_add(1);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_list_append(
    mut list: *mut lxb_css_rule_list_t,
    mut rule: *mut lxb_css_rule_t,
) {
    if php_zend_type_core::ptr_is_absent((*list).first.is_null()) {
        (*list).first = rule;
    } else {
        lxb_css_rule_insert_next((*list).last, rule);
    }
    (*list).last = rule;
    (*rule).parent = list as *mut lxb_css_rule_t;
    lxb_css_rule_ref_inc(rule);
}
#[inline]
unsafe extern "C" fn lxb_css_rule_style_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_style_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_style_t>() as size_t,
        LXB_CSS_RULE_STYLE,
    ) as *mut lxb_css_rule_style_t;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_bad_style_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_bad_style_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_bad_style_t>() as size_t,
        LXB_CSS_RULE_BAD_STYLE,
    ) as *mut lxb_css_rule_bad_style_t;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_declaration_list_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_declaration_list_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_declaration_list_t>() as size_t,
        LXB_CSS_RULE_DECLARATION_LIST,
    ) as *mut lxb_css_rule_declaration_list_t;
}
#[inline]
unsafe extern "C" fn lxb_css_rule_declaration_list_append(
    mut list: *mut lxb_css_rule_declaration_list_t,
    mut rule: *mut lxb_css_rule_t,
) {
    if php_zend_type_core::ptr_is_absent((*list).first.is_null()) {
        (*list).first = rule;
    } else {
        lxb_css_rule_insert_next((*list).last, rule);
    }
    (*list).last = rule;
    (*rule).parent = list as *mut lxb_css_rule_t;
    lxb_css_rule_ref_inc(rule);
    (*list).count = (*list).count.wrapping_add(1);
}
#[inline]
unsafe extern "C" fn lxb_css_rule_declaration_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut lxb_css_rule_declaration_t {
    return lxb_css_rule_create(
        memory,
        ::core::mem::size_of::<lxb_css_rule_declaration_t>() as size_t,
        LXB_CSS_RULE_DECLARATION,
    ) as *mut lxb_css_rule_declaration_t;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_state_set(
    mut parser: *mut lxb_css_parser_t,
    mut state: lxb_css_parser_state_f,
) {
    (*(*parser).rules).state = state;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_current_rule(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_syntax_rule_t {
    return (*parser).rules;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_set_context(
    mut parser: *mut lxb_css_parser_t,
    mut ctx: *mut ::core::ffi::c_void,
) {
    (*(*parser).rules).context = ctx;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_set_return(
    mut parser: *mut lxb_css_parser_t,
    mut value: *mut ::core::ffi::c_void,
) {
    let ref mut fresh0 = (*(*parser).rules.offset(-(1 as ::core::ffi::c_int) as isize))
        .returned;
    *fresh0 = value;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_returned(
    mut parser: *mut lxb_css_parser_t,
) -> *mut ::core::ffi::c_void {
    return (*(*parser).rules).returned;
}
static mut lxb_css_state_list_rules: lxb_css_syntax_cb_list_rules_t = unsafe {
    lxb_css_syntax_cb_list_rules {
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
                lxb_css_state_list_rules_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        next: Some(
            lxb_css_state_list_rules_next
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        at_rule: Some(
            lxb_css_state_at_rule_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_at_rule_t,
        ),
        qualified_rule: Some(
            lxb_css_state_qualified_rule_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_qualified_rule_t,
        ),
    }
};
static mut lxb_css_state_at_rule: lxb_css_syntax_cb_at_rule_t = unsafe {
    lxb_css_syntax_cb_at_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_state_at_rule_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_state_at_rule_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_state_at_rule_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_state_at_rule_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_state_at_rule_block_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_state_qualified_rule: lxb_css_syntax_cb_qualified_rule_t = unsafe {
    lxb_css_syntax_cb_qualified_rule {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_state_qualified_rule_prelude_failed
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_state_qualified_rule_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_state_qualified_rule_prelude
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        prelude_end: Some(
            lxb_css_state_qualified_rule_prelude_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        block: Some(
            lxb_css_state_qualified_rule_block_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_block_t,
        ),
    }
};
static mut lxb_css_state_block: lxb_css_syntax_cb_block_t = unsafe {
    lxb_css_syntax_cb_block {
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
                lxb_css_state_block_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        next: Some(
            lxb_css_state_block_next
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        at_rule: Some(
            lxb_css_state_at_rule_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_at_rule_t,
        ),
        declarations: Some(
            lxb_css_state_declarations_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_declarations_t,
        ),
        qualified_rule: Some(
            lxb_css_state_qualified_rule_begin
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> *const lxb_css_syntax_cb_qualified_rule_t,
        ),
    }
};
static mut lxb_css_state_declaration: lxb_css_syntax_cb_declarations_t = unsafe {
    lxb_css_syntax_cb_declarations {
        cb: lxb_css_syntax_cb_base {
            failed: Some(
                lxb_css_state_declarations_bad
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            end: Some(
                lxb_css_state_declarations_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        name: Some(
            lxb_css_state_declaration_name
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                    *mut *mut ::core::ffi::c_void,
                ) -> lxb_css_parser_state_f,
        ),
        end: Some(
            lxb_css_state_declaration_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    *const lxb_css_syntax_token_t,
                    *mut lxb_css_syntax_declaration_offset_t,
                    bool,
                    bool,
                ) -> lxb_status_t,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_success(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    match (*token).type_0 as ::core::ffi::c_uint {
        10 => {
            lxb_css_syntax_parser_consume(parser);
            return true_0 != 0;
        }
        28 => return true_0 != 0,
        _ => {}
    }
    return lxb_css_parser_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_success(parser);
    }
    lxb_css_syntax_token_consume((*parser).tkz);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_stop(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_stop(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_blank(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_cb_list_rules() -> *const lxb_css_syntax_cb_list_rules_t {
    return &raw const lxb_css_state_list_rules;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_cb_at_rule() -> *const lxb_css_syntax_cb_at_rule_t {
    return &raw const lxb_css_state_at_rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_cb_qualified_rule() -> *const lxb_css_syntax_cb_qualified_rule_t {
    return &raw const lxb_css_state_qualified_rule;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_cb_block() -> *const lxb_css_syntax_cb_block_t {
    return &raw const lxb_css_state_block;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_cb_declarations() -> *const lxb_css_syntax_cb_declarations_t {
    return &raw const lxb_css_state_declaration;
}
unsafe extern "C" fn lxb_css_state_list_rules_next(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut returned: *mut ::core::ffi::c_void = lxb_css_syntax_returned(parser);
    let mut list: *mut lxb_css_rule_list_t = ctx as *mut lxb_css_rule_list_t;
    if php_zend_type_core::ptr_is_present(returned.is_null()) {
        lxb_css_rule_list_append(list, returned as *mut lxb_css_rule_t);
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_state_list_rules_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut list: *mut lxb_css_rule_list_t = ctx as *mut lxb_css_rule_list_t;
    lxb_css_syntax_set_return(parser, list as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_at_rule_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_at_rule_t {
    let mut at: *mut lxb_css_rule_at_t = ::core::ptr::null_mut::<lxb_css_rule_at_t>();
    let mut entry: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    at = lxb_css_at_rule_create(
        parser,
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        &raw mut entry,
    );
    if php_zend_type_core::ptr_is_absent(at.is_null()) {
        return lxb_css_parser_memory_fail_null(parser)
            as *const lxb_css_syntax_cb_at_rule_t;
    }
    *out_rule = at as *mut ::core::ffi::c_void;
    return (*entry).cbs as *const lxb_css_syntax_cb_at_rule_t;
}
unsafe extern "C" fn lxb_css_state_at_rule_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_begin = (*token).offset as size_t;
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_state_at_rule_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    let mut custom: *mut lxb_css_at_rule__custom_t = ::core::ptr::null_mut::<
        lxb_css_at_rule__custom_t,
    >();
    (*at).prelude_end = (*token).offset as size_t;
    custom = (*at).u.custom;
    status = lxb_css_make_data(
        parser,
        &raw mut (*custom).prelude,
        (*at).prelude_begin,
        (*at).prelude_end,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_memory_fail_status(parser);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_state_at_rule_block_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    let mut list: *mut lxb_css_rule_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_list_t,
    >();
    list = lxb_css_rule_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return lxb_css_parser_memory_fail_null(parser)
            as *const lxb_css_syntax_cb_block_t;
    }
    *out_rule = list as *mut ::core::ffi::c_void;
    return &raw const lxb_css_state_block;
}
unsafe extern "C" fn lxb_css_state_at_rule_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_state_at_rule_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    let mut block: *mut lxb_css_rule_list_t = lxb_css_syntax_returned(parser)
        as *mut lxb_css_rule_list_t;
    (*(*at).u.custom).block = block;
    lxb_css_syntax_set_return(parser, at as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_qualified_rule_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_qualified_rule_t {
    let mut style: *mut lxb_css_rule_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_style_t,
    >();
    style = lxb_css_rule_style_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        return lxb_css_parser_memory_fail_null(parser)
            as *const lxb_css_syntax_cb_qualified_rule_t;
    }
    *out_rule = style as *mut ::core::ffi::c_void;
    return &raw const lxb_css_state_qualified_rule;
}
unsafe extern "C" fn lxb_css_state_qualified_rule_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut style: *mut lxb_css_rule_style_t = ctx as *mut lxb_css_rule_style_t;
    lxb_css_selectors_clean((*parser).selectors);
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
    (*style).prelude_begin = (*token).offset as size_t;
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_state_qualified_rule_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut begin: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut style: *mut lxb_css_rule_style_t = ctx as *mut lxb_css_rule_style_t;
    let mut bad: *mut lxb_css_rule_bad_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_bad_style_t,
    >();
    if !failed {
        (*style).selector = (*(*parser).selectors).list;
        (*style).prelude_end = (*token).offset as size_t;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    begin = (*style).prelude_begin;
    lxb_css_rule_style_destroy(style, true_0 != 0);
    bad = lxb_css_rule_bad_style_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(bad.is_null()) {
        return lxb_css_parser_memory_fail_status(parser);
    }
    (*bad).prelude_begin = begin;
    (*bad).prelude_end = (*token).offset as size_t;
    status = lxb_css_make_data(
        parser,
        &raw mut (*bad).selectors,
        (*bad).prelude_begin,
        (*bad).prelude_end,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_memory_fail_status(parser);
    }
    lxb_css_parser_set_context(parser, bad as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_qualified_rule_block_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    let mut list: *mut lxb_css_rule_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_list_t,
    >();
    list = lxb_css_rule_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return lxb_css_parser_memory_fail_null(parser)
            as *const lxb_css_syntax_cb_block_t;
    }
    *out_rule = list as *mut ::core::ffi::c_void;
    return &raw const lxb_css_state_block;
}
unsafe extern "C" fn lxb_css_state_qualified_rule_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_state_qualified_rule_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut declrs: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut list: *mut lxb_css_rule_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_list_t,
    >();
    let mut style: *mut lxb_css_rule_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_style_t,
    >();
    let mut bad: *mut lxb_css_rule_bad_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_bad_style_t,
    >();
    list = lxb_css_syntax_returned(parser) as *mut lxb_css_rule_list_t;
    if !failed {
        style = ctx as *mut lxb_css_rule_style_t;
        if php_zend_type_core::ptr_is_present(list.is_null()) && php_zend_type_core::ptr_is_present((*list).first.is_null())
            && (*(*list).first).type_0 as ::core::ffi::c_uint
                == LXB_CSS_RULE_DECLARATION_LIST as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            declrs = (*list).first;
            (*style).declarations = declrs as *mut lxb_css_rule_declaration_list_t;
            (*declrs).parent = style as *mut lxb_css_rule_t;
            if (*list).first == (*list).last {
                (*list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
            }
            if php_zend_type_core::ptr_is_present((*declrs).next.is_null()) {
                (*(*declrs).next).prev = ::core::ptr::null_mut::<lxb_css_rule_t>();
            }
            (*list).first = (*declrs).next;
            (*declrs).next = ::core::ptr::null_mut::<lxb_css_rule_t>();
        }
        (*style).child = list;
        lxb_css_syntax_set_return(parser, style as *mut ::core::ffi::c_void);
    } else {
        bad = ctx as *mut lxb_css_rule_bad_style_t;
        if php_zend_type_core::ptr_is_present(list.is_null()) && php_zend_type_core::ptr_is_present((*list).first.is_null())
            && (*(*list).first).type_0 as ::core::ffi::c_uint
                == LXB_CSS_RULE_DECLARATION_LIST as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            declrs = (*list).first;
            (*bad).declarations = declrs as *mut lxb_css_rule_declaration_list_t;
            (*declrs).parent = bad as *mut lxb_css_rule_t;
            if (*list).first == (*list).last {
                (*list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
            }
            if php_zend_type_core::ptr_is_present((*declrs).next.is_null()) {
                (*(*declrs).next).prev = ::core::ptr::null_mut::<lxb_css_rule_t>();
            }
            (*list).first = (*declrs).next;
            (*declrs).next = ::core::ptr::null_mut::<lxb_css_rule_t>();
        }
        (*bad).child = list;
        lxb_css_syntax_set_return(parser, bad as *mut ::core::ffi::c_void);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_block_next(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut rule: *mut lxb_css_rule_t = lxb_css_syntax_returned(parser)
        as *mut lxb_css_rule_t;
    let mut list: *mut lxb_css_rule_list_t = ctx as *mut lxb_css_rule_list_t;
    lxb_css_rule_list_append(list, rule);
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_state_block_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut list: *mut lxb_css_rule_list_t = ctx as *mut lxb_css_rule_list_t;
    lxb_css_syntax_set_return(parser, list as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_declarations_begin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_declarations_t {
    let mut list: *mut lxb_css_rule_declaration_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_declaration_list_t,
    >();
    list = lxb_css_rule_declaration_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return lxb_css_parser_memory_fail_null(parser)
            as *const lxb_css_syntax_cb_declarations_t;
    }
    *out_rule = list as *mut ::core::ffi::c_void;
    return &raw const lxb_css_state_declaration;
}
unsafe extern "C" fn lxb_css_state_declaration_name(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> lxb_css_parser_state_f {
    let mut entry: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    let mut declar: *mut lxb_css_rule_declaration_t = ::core::ptr::null_mut::<
        lxb_css_rule_declaration_t,
    >();
    declar = lxb_css_declaration_create(
        parser,
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        &raw mut entry,
    );
    if php_zend_type_core::ptr_is_absent(declar.is_null()) {
        lxb_css_parser_memory_fail_null(parser);
        return None;
    }
    (*declar).offset.name_begin = (*token).offset as size_t;
    (*declar).offset.name_end = (*token)
        .offset
        .wrapping_add((*(token as *mut lxb_css_syntax_token_base_t)).length as uintptr_t)
        as size_t;
    *out_rule = declar as *mut ::core::ffi::c_void;
    return (*entry).state;
}
unsafe extern "C" fn lxb_css_state_declaration_end(
    mut parser: *mut lxb_css_parser_t,
    mut declarations: *mut ::core::ffi::c_void,
    mut ctx: *mut ::core::ffi::c_void,
    mut token: *const lxb_css_syntax_token_t,
    mut offset: *mut lxb_css_syntax_declaration_offset_t,
    mut important: bool,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut undef: *mut lxb_css_property__undef_t = ::core::ptr::null_mut::<
        lxb_css_property__undef_t,
    >();
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut list: *mut lxb_css_rule_declaration_list_t = declarations
        as *mut lxb_css_rule_declaration_list_t;
    (*declar).offset.value_begin = (*offset).value_begin;
    (*declar).offset.value_end = (*offset).value_end;
    (*declar).offset.important_begin = (*offset).important_begin;
    (*declar).offset.important_end = (*offset).important_end;
    (*declar).important = important;
    if failed {
        lxb_css_rule_declaration_destroy(declar, false_0 != 0);
        undef = lxb_css_property__undef_create((*parser).memory)
            as *mut lxb_css_property__undef_t;
        if php_zend_type_core::ptr_is_absent(undef.is_null()) {
            return lxb_css_parser_memory_fail_status(parser);
        }
        (*undef).type_0 = (*declar).type_0 as lxb_css_property_type_t;
        status = lxb_css_make_data(
            parser,
            &raw mut (*undef).value,
            (*declar).offset.value_begin,
            (*declar).offset.value_end,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_css_parser_memory_fail_status(parser);
        }
        (*declar).u.undef = undef;
        (*declar).type_0 = LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as uintptr_t;
    }
    lxb_css_rule_declaration_list_append(list, declar as *mut lxb_css_rule_t);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_declarations_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut list: *mut lxb_css_rule_declaration_list_t = ctx
        as *mut lxb_css_rule_declaration_list_t;
    lxb_css_syntax_set_return(parser, list as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_state_declarations_bad(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut declar: *mut lxb_css_rule_declaration_t = ::core::ptr::null_mut::<
        lxb_css_rule_declaration_t,
    >();
    if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
        declar = lxb_css_rule_declaration_create((*parser).memory);
        if php_zend_type_core::ptr_is_absent(declar.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        let ref mut fresh1 = (*lxb_css_parser_current_rule(parser)).context;
        *fresh1 = declar as *mut ::core::ffi::c_void;
        (*declar).type_0 = LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as uintptr_t;
    }
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return lxb_css_parser_success(parser);
}
