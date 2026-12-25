#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lxb_css_state_failed(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_function_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_selectors_state_function_forgiving(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_selectors_state_function_forgiving_relative(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        failed: bool,
    ) -> lxb_status_t;
    fn lxb_css_selectors_state_pseudo_class_function__undef(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_current(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_dir(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_has(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_is(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_lang(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_not(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_child(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_col(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_last_child(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_last_col(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_last_of_type(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_nth_of_type(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_where(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_element_function__undef(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_selectors_state_pseudo_class_function_lexbor_contains(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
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
    pub cbx: C2RustUnnamed,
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
pub union C2RustUnnamed {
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
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__LAST_ENTRY: C2RustUnnamed_0 = 42;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_WARNING: C2RustUnnamed_0 = 41;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VISITED: C2RustUnnamed_0 = 40;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VALID: C2RustUnnamed_0 = 39;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_USER_INVALID: C2RustUnnamed_0 = 38;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET_WITHIN: C2RustUnnamed_0 = 37;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET: C2RustUnnamed_0 = 36;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_SCOPE: C2RustUnnamed_0 = 35;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ROOT: C2RustUnnamed_0 = 34;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_REQUIRED: C2RustUnnamed_0 = 33;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_WRITE: C2RustUnnamed_0 = 32;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_ONLY: C2RustUnnamed_0 = 31;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PLACEHOLDER_SHOWN: C2RustUnnamed_0 = 30;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PAST: C2RustUnnamed_0 = 29;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OUT_OF_RANGE: C2RustUnnamed_0 = 28;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OPTIONAL: C2RustUnnamed_0 = 27;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_OF_TYPE: C2RustUnnamed_0 = 26;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_CHILD: C2RustUnnamed_0 = 25;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LOCAL_LINK: C2RustUnnamed_0 = 24;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LINK: C2RustUnnamed_0 = 23;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_OF_TYPE: C2RustUnnamed_0 = 22;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_CHILD: C2RustUnnamed_0 = 21;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INVALID: C2RustUnnamed_0 = 20;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INDETERMINATE: C2RustUnnamed_0 = 19;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_IN_RANGE: C2RustUnnamed_0 = 18;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_HOVER: C2RustUnnamed_0 = 17;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUTURE: C2RustUnnamed_0 = 16;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FULLSCREEN: C2RustUnnamed_0 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_WITHIN: C2RustUnnamed_0 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_VISIBLE: C2RustUnnamed_0 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS: C2RustUnnamed_0 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_OF_TYPE: C2RustUnnamed_0 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_CHILD: C2RustUnnamed_0 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ENABLED: C2RustUnnamed_0 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_EMPTY: C2RustUnnamed_0 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DISABLED: C2RustUnnamed_0 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DEFAULT: C2RustUnnamed_0 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CURRENT: C2RustUnnamed_0 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CHECKED: C2RustUnnamed_0 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_BLANK: C2RustUnnamed_0 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ANY_LINK: C2RustUnnamed_0 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ACTIVE: C2RustUnnamed_0 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__UNDEF: C2RustUnnamed_0 = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__LAST_ENTRY: C2RustUnnamed_1 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE: C2RustUnnamed_1 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE: C2RustUnnamed_1 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE: C2RustUnnamed_1 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL: C2RustUnnamed_1 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD: C2RustUnnamed_1 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL: C2RustUnnamed_1 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD: C2RustUnnamed_1 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT: C2RustUnnamed_1 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS: C2RustUnnamed_1 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG: C2RustUnnamed_1 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS: C2RustUnnamed_1 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS: C2RustUnnamed_1 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR: C2RustUnnamed_1 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT: C2RustUnnamed_1 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__UNDEF: C2RustUnnamed_1 = 0;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__LAST_ENTRY: C2RustUnnamed_2 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_TARGET_TEXT: C2RustUnnamed_2 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SPELLING_ERROR: C2RustUnnamed_2 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SELECTION: C2RustUnnamed_2 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_PLACEHOLDER: C2RustUnnamed_2 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_MARKER: C2RustUnnamed_2 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_INACTIVE_SELECTION: C2RustUnnamed_2 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_GRAMMAR_ERROR: C2RustUnnamed_2 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LINE: C2RustUnnamed_2 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LETTER: C2RustUnnamed_2 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BEFORE: C2RustUnnamed_2 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BACKDROP: C2RustUnnamed_2 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_AFTER: C2RustUnnamed_2 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__UNDEF: C2RustUnnamed_2 = 0;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FUNCTION__LAST_ENTRY: C2RustUnnamed_3 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FUNCTION__UNDEF: C2RustUnnamed_3 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selectors_pseudo_data_func_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub id: ::core::ffi::c_uint,
    pub empty: bool,
    pub combinator: lxb_css_selector_combinator_t,
    pub cb: lxb_css_syntax_cb_function_t,
    pub forgiving: bool,
    pub comma: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selectors_pseudo_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub id: ::core::ffi::c_uint,
}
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
static mut lxb_css_selectors_pseudo_data_pseudo_class: [lxb_css_selectors_pseudo_data_t; 42] = [
    lxb_css_selectors_pseudo_data_t {
        name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS__UNDEF as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"active\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ACTIVE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"any-link\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ANY_LINK as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"blank\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_BLANK as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"checked\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_CHECKED as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"current\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_CURRENT as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"default\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_DEFAULT as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"disabled\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_DISABLED as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"empty\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_EMPTY as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"enabled\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ENABLED as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"first-child\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_CHILD as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"first-of-type\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_OF_TYPE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"focus\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"focus-visible\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_VISIBLE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"focus-within\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_WITHIN as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"fullscreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FULLSCREEN as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"future\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUTURE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"hover\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_HOVER as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"in-range\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_IN_RANGE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"indeterminate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_INDETERMINATE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"invalid\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_INVALID as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"last-child\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_CHILD as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"last-of-type\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_OF_TYPE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"link\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_LINK as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"local-link\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_LOCAL_LINK as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"only-child\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_CHILD as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"only-of-type\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_OF_TYPE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"optional\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_OPTIONAL as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"out-of-range\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_OUT_OF_RANGE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"past\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_PAST as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"placeholder-shown\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 17 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_PLACEHOLDER_SHOWN as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"read-only\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_ONLY as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"read-write\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_WRITE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"required\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_REQUIRED as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"root\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_ROOT as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"scope\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_SCOPE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"target\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"target-within\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET_WITHIN as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"user-invalid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_USER_INVALID as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"valid\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_VALID as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"visited\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_VISITED as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"warning\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_CLASS_WARNING as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
];
static mut lxb_css_selectors_pseudo_data_pseudo_class_function: [lxb_css_selectors_pseudo_data_func_t; 15] = unsafe {
    [
        lxb_css_selectors_pseudo_data_func_t {
            name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__UNDEF as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function__undef
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"current\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_current
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"dir\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: 3 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_dir
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"has\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: 3 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_forgiving_relative
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_has
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: true_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"is\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: 2 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_forgiving
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_is
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: true_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"lang\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 4 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_lang
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"lexbor-contains\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS
                as ::core::ffi::c_int as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_lexbor_contains
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"not\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: 3 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_not
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_child
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-col\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_col
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-last-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD
                as ::core::ffi::c_int as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_last_child
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: true_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-last-col\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_last_col
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-last-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 16 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE
                as ::core::ffi::c_int as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_last_of_type
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"nth-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_nth_of_type
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
        lxb_css_selectors_pseudo_data_func_t {
            name: b"where\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_forgiving
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_class_function_where
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: true_0 != 0,
            comma: true_0 != 0,
        },
    ]
};
static mut lxb_css_selectors_pseudo_data_pseudo_element: [lxb_css_selectors_pseudo_data_t; 13] = [
    lxb_css_selectors_pseudo_data_t {
        name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT__UNDEF as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"after\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_AFTER as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"backdrop\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BACKDROP as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"before\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BEFORE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"first-letter\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LETTER as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"first-line\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LINE as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"grammar-error\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_GRAMMAR_ERROR as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"inactive-selection\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 18 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_INACTIVE_SELECTION as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"marker\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_MARKER as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"placeholder\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_PLACEHOLDER as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"selection\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SELECTION as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"spelling-error\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SPELLING_ERROR as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
    lxb_css_selectors_pseudo_data_t {
        name: b"target-text\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_TARGET_TEXT as ::core::ffi::c_int
            as ::core::ffi::c_uint,
    },
];
static mut lxb_css_selectors_pseudo_data_pseudo_element_function: [lxb_css_selectors_pseudo_data_func_t; 1] = unsafe {
    [
        lxb_css_selectors_pseudo_data_func_t {
            name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            id: LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FUNCTION__UNDEF as ::core::ffi::c_int
                as ::core::ffi::c_uint,
            empty: false_0 != 0,
            combinator: LXB_CSS_SELECTOR_COMBINATOR_CLOSE,
            cb: lxb_css_syntax_cb_function {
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
                        lxb_css_selectors_state_function_end
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                                bool,
                            ) -> lxb_status_t,
                    ),
                },
                value: Some(
                    lxb_css_selectors_state_pseudo_element_function__undef
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            },
            forgiving: false_0 != 0,
            comma: false_0 != 0,
        },
    ]
};
static mut lxb_css_selectors_pseudo_class_shs: [lexbor_shs_entry_t; 79] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 79];
static mut lxb_css_selectors_pseudo_class_function_shs: [lexbor_shs_entry_t; 43] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 43];
static mut lxb_css_selectors_pseudo_element_shs: [lexbor_shs_entry_t; 24] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 24];
static mut lxb_css_selectors_pseudo_element_function_shs: [lexbor_shs_entry_t; 6] = [
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 5 as size_t,
        next: 0 as size_t,
    },
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 0 as size_t,
        next: 0 as size_t,
    },
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 0 as size_t,
        next: 0 as size_t,
    },
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 0 as size_t,
        next: 0 as size_t,
    },
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 0 as size_t,
        next: 0 as size_t,
    },
    lexbor_shs_entry_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        value: NULL,
        key_len: 0 as size_t,
        next: 0 as size_t,
    },
];
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_class_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_selectors_pseudo_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_selectors_pseudo_class_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_selectors_pseudo_data_t>();
    }
    return (*entry).value as *const lxb_css_selectors_pseudo_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_class_function_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_selectors_pseudo_data_func_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_selectors_pseudo_class_function_shs
            as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_selectors_pseudo_data_func_t>();
    }
    return (*entry).value as *const lxb_css_selectors_pseudo_data_func_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_class_function_by_id(
    mut id: ::core::ffi::c_uint,
) -> *const lxb_css_selectors_pseudo_data_func_t {
    return (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
        as *const lxb_css_selectors_pseudo_data_func_t)
        .offset(id as isize) as *const lxb_css_selectors_pseudo_data_func_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_element_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_selectors_pseudo_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_selectors_pseudo_element_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_selectors_pseudo_data_t>();
    }
    return (*entry).value as *const lxb_css_selectors_pseudo_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_element_function_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_selectors_pseudo_data_func_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_selectors_pseudo_element_function_shs
            as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_selectors_pseudo_data_func_t>();
    }
    return (*entry).value as *const lxb_css_selectors_pseudo_data_func_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_element_function_by_id(
    mut id: ::core::ffi::c_uint,
) -> *const lxb_css_selectors_pseudo_data_func_t {
    return (&raw const lxb_css_selectors_pseudo_data_pseudo_element_function
        as *const lxb_css_selectors_pseudo_data_func_t)
        .offset(id as isize) as *const lxb_css_selectors_pseudo_data_func_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_function_by_id(
    mut id: ::core::ffi::c_uint,
    mut is_class: bool,
) -> *const lxb_css_selectors_pseudo_data_func_t {
    if is_class {
        return (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
            as *const lxb_css_selectors_pseudo_data_func_t)
            .offset(id as isize) as *const lxb_css_selectors_pseudo_data_func_t;
    }
    return (&raw const lxb_css_selectors_pseudo_data_pseudo_element_function
        as *const lxb_css_selectors_pseudo_data_func_t)
        .offset(id as isize) as *const lxb_css_selectors_pseudo_data_func_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_pseudo_function_can_empty(
    mut id: ::core::ffi::c_uint,
    mut is_class: bool,
) -> bool {
    if is_class {
        return lxb_css_selectors_pseudo_data_pseudo_class_function[id as usize].empty;
    }
    return lxb_css_selectors_pseudo_data_pseudo_element_function[id as usize].empty;
}
unsafe extern "C" fn run_static_initializers() {
    lxb_css_selectors_pseudo_class_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 78 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"focus-visible\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_VISIBLE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"first-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_OF_TYPE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 1 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"in-range\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_IN_RANGE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"out-of-range\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_OUT_OF_RANGE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"read-write\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_WRITE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hover\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_HOVER as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 3 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"enabled\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ENABLED as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fullscreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FULLSCREEN as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"placeholder-shown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_PLACEHOLDER_SHOWN as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"target-within\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET_WITHIN as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"indeterminate\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_INDETERMINATE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"local-link\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_LOCAL_LINK as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"user-invalid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_USER_INVALID as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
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
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"past\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_PAST as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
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
            key: b"only-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_OF_TYPE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 4 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"only-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_CHILD as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 5 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"focus\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 7 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"any-link\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ANY_LINK as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"valid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_VALID as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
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
            key: b"visited\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_VISITED as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
            key: b"root\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ROOT as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 8 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"focus-within\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_WITHIN as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"checked\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_CHECKED as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 9 as size_t,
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
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"active\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_ACTIVE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"last-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_OF_TYPE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"target\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"read-only\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_ONLY as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 10 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"first-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_CHILD as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"disabled\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_DISABLED as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_REQUIRED as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"link\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_LINK as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"empty\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_EMPTY as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"invalid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_INVALID as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
            key: b"scope\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_SCOPE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 12 as size_t,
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
            key: b"blank\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_BLANK as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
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
            key: b"warning\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_WARNING as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"default\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_DEFAULT as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
            key: b"future\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUTURE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"current\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_CURRENT as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"optional\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_OPTIONAL as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"last-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_CHILD as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_selectors_pseudo_class_function_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 42 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nth-last-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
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
            key: b"not\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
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
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"has\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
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
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nth-col\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lexbor-contains\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"is\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nth-last-col\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"current\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
            key: b"lang\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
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
            key: b"nth-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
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
            key: b"nth-last-child\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nth-of-type\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dir\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"where\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
                as *const lxb_css_selectors_pseudo_data_func_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_func_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_selectors_pseudo_element_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 23 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inactive-selection\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_INACTIVE_SELECTION
                        as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"placeholder\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_PLACEHOLDER as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"after\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_AFTER as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"first-letter\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LETTER as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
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
            key: b"grammar-error\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_GRAMMAR_ERROR as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"before\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BEFORE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"selection\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SELECTION as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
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
            key: b"target-text\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_TARGET_TEXT as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"first-line\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LINE as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"spelling-error\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SPELLING_ERROR as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"backdrop\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BACKDROP as ::core::ffi::c_int
                        as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"marker\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_selectors_pseudo_data_pseudo_element
                as *const lxb_css_selectors_pseudo_data_t)
                .offset(
                    LXB_CSS_SELECTOR_PSEUDO_ELEMENT_MARKER as ::core::ffi::c_int as isize,
                ) as *const lxb_css_selectors_pseudo_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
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
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
