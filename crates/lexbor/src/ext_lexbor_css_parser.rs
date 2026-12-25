#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lxb_css_memory_clean(memory: *mut lxb_css_memory_t);
    fn lxb_css_log_create() -> *mut lxb_css_log_t;
    fn lxb_css_log_init(
        log: *mut lxb_css_log_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_css_log_clean(log: *mut lxb_css_log_t);
    fn lxb_css_log_destroy(
        log: *mut lxb_css_log_t,
        self_destroy: bool,
    ) -> *mut lxb_css_log_t;
    fn lxb_css_syntax_token_error(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        module_name: *const ::core::ffi::c_char,
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_tokenizer_create() -> *mut lxb_css_syntax_tokenizer_t;
    fn lxb_css_syntax_tokenizer_init(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_tokenizer_clean(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_tokenizer_destroy(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> *mut lxb_css_syntax_tokenizer_t;
    fn lxb_css_selectors_create() -> *mut lxb_css_selectors_t;
    fn lxb_css_selectors_init(selectors: *mut lxb_css_selectors_t) -> lxb_status_t;
    fn lxb_css_selectors_destroy(
        selectors: *mut lxb_css_selectors_t,
        self_destroy: bool,
    ) -> *mut lxb_css_selectors_t;
    fn lxb_css_state_success(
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
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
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
pub const SIZE_MAX: usize = usize::MAX;
#[inline]
unsafe extern "C" fn lxb_css_syntax_tokenizer_buffer_set(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut data: *const lxb_char_t,
    mut size: size_t,
) {
    (*tkz).in_begin = data;
    (*tkz).in_p = data;
    (*tkz).in_end = data.offset(size as isize);
}
#[inline]
unsafe extern "C" fn lxb_css_parser_status(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    return (*parser).status;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_memory(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_memory_t {
    return (*parser).memory;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_memory_set(
    mut parser: *mut lxb_css_parser_t,
    mut memory: *mut lxb_css_memory_t,
) {
    (*parser).memory = memory;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_selectors(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_selectors_t {
    return (*parser).selectors;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_selectors_set(
    mut parser: *mut lxb_css_parser_t,
    mut selectors: *mut lxb_css_selectors_t,
) {
    (*parser).selectors = selectors;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_is_running(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return (*parser).stage as ::core::ffi::c_uint
        == LXB_CSS_PARSER_RUN as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_status_is_unexpected_data(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return (*parser).status
        == LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_failed_set(
    mut parser: *mut lxb_css_parser_t,
    mut is: bool,
) {
    (*(*parser).rules).failed = is;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_failed_set_by_id(
    mut parser: *mut lxb_css_parser_t,
    mut idx: ::core::ffi::c_int,
    mut is: bool,
) {
    let mut rules: *mut lxb_css_syntax_rule_t = (*parser).rules.offset(idx as isize);
    if rules > (*parser).rules_begin && rules < (*parser).rules_end {
        (*rules).failed = is;
    }
}
#[inline]
unsafe extern "C" fn lxb_css_parser_is_failed(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return (*(*parser).rules).failed;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_set_ok(mut parser: *mut lxb_css_parser_t) {
    (*(*parser).rules).failed = false_0 != 0;
    (*parser).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_buffer(
    mut parser: *mut lxb_css_parser_t,
    mut length: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(length.is_null()) {
        *length = (*(*parser).tkz).in_end.offset_from((*(*parser).tkz).in_begin)
            as ::core::ffi::c_long as size_t;
    }
    return (*(*parser).tkz).in_begin;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_buffer_set(
    mut parser: *mut lxb_css_parser_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) {
    lxb_css_syntax_tokenizer_buffer_set((*parser).tkz, data, length);
}
#[inline]
unsafe extern "C" fn lxb_css_parser_state(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_css_parser_state_f {
    return (*(*parser).rules).state;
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
unsafe extern "C" fn lxb_css_parser_rule_deep(
    mut parser: *mut lxb_css_parser_t,
) -> size_t {
    return (*(*parser).rules).deep;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_pop(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    let fresh1 = (*parser).states;
    (*parser).states = (*parser).states.offset(-1);
    return fresh1;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_to_root(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    let mut entry: *mut lxb_css_parser_state_t = (*parser).states;
    while !(*entry).root {
        entry = entry.offset(-1);
    }
    (*parser).states = entry;
    return entry;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_set_back(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    let mut entry: *const lxb_css_parser_state_t = (*parser).states;
    let mut rules: *mut lxb_css_syntax_rule_t = (*parser).rules;
    (*rules).state = (*entry).state;
    (*rules).context = (*entry).context;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_clean(mut parser: *mut lxb_css_parser_t) {
    (*parser).states = (*parser).states_begin;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_current(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    return (*parser).states;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_set(
    mut states: *mut lxb_css_parser_state_t,
    mut state: lxb_css_parser_state_f,
    mut context: *mut ::core::ffi::c_void,
) {
    (*states).state = state;
    (*states).context = context;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_up(mut parser: *mut lxb_css_parser_t) {
    (*parser).states = (*parser).states.offset(1);
}
#[inline]
unsafe extern "C" fn lxb_css_parser_states_down(mut parser: *mut lxb_css_parser_t) {
    (*parser).states = (*parser).states.offset(-1);
}
#[inline]
unsafe extern "C" fn lxb_css_parser_log(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_log_t {
    return (*parser).log;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_token_end(
    mut parser: *mut lxb_css_parser_t,
    mut offset: size_t,
) -> *const lxb_css_syntax_token_t {
    (*parser).token_end.offset = offset as uintptr_t;
    return &raw mut (*parser).token_end;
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
    let ref mut fresh2 = (*(*parser).rules.offset(-(1 as ::core::ffi::c_int) as isize))
        .returned;
    *fresh2 = value;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_returned(
    mut parser: *mut lxb_css_parser_t,
) -> *mut ::core::ffi::c_void {
    return (*(*parser).rules).returned;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_create() -> *mut lxb_css_parser_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_css_parser_t>() as size_t,
    ) as *mut lxb_css_parser_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_init(
    mut parser: *mut lxb_css_parser_t,
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut lxb_rules_length: size_t = 128 as size_t;
    static mut lxb_states_length: size_t = 1024 as size_t;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    (*parser).states_begin = lexbor_malloc(
        (::core::mem::size_of::<lxb_css_parser_state_t>() as size_t)
            .wrapping_mul(lxb_states_length),
    ) as *mut lxb_css_parser_state_t;
    if php_zend_type_core::ptr_is_absent((*parser).states_begin.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*parser).states = (*parser).states_begin;
    (*parser).states_end = (*parser).states_begin.offset(lxb_states_length as isize);
    memset(
        (*parser).states as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_css_parser_state_t>() as size_t,
    );
    (*(*parser).states).root = true_0 != 0;
    (*parser).my_tkz = false_0 != 0;
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        tkz = lxb_css_syntax_tokenizer_create();
        status = lxb_css_syntax_tokenizer_init(tkz);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*parser).my_tkz = true_0 != 0;
    }
    (*parser).rules_begin = lexbor_malloc(
        (::core::mem::size_of::<lxb_css_syntax_rule_t>() as size_t)
            .wrapping_mul(lxb_rules_length),
    ) as *mut lxb_css_syntax_rule_t;
    if php_zend_type_core::ptr_is_absent((*parser).rules_begin.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*parser).rules_end = (*parser).rules_begin.offset(lxb_rules_length as isize);
    (*parser).rules = (*parser).rules_begin;
    (*(*parser).rules).context = NULL;
    (*parser).str_0.length = 0 as size_t;
    (*parser).str_size = 4096 as size_t;
    (*parser).str_0.data = lexbor_malloc(
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul((*parser).str_size),
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*parser).str_0.data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*parser).log = lxb_css_log_create();
    status = lxb_css_log_init((*parser).log, ::core::ptr::null_mut::<lexbor_mraw_t>());
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*parser).tkz = tkz;
    (*parser).types_begin = ::core::ptr::null_mut::<lxb_css_syntax_token_type_t>();
    (*parser).types_pos = ::core::ptr::null_mut::<lxb_css_syntax_token_type_t>();
    (*parser).types_end = ::core::ptr::null_mut::<lxb_css_syntax_token_type_t>();
    (*parser).stage = LXB_CSS_PARSER_CLEAN;
    (*parser).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*parser).fake_null = false_0 != 0;
    (*parser).token_end.type_0 = LXB_CSS_SYNTAX_TOKEN__END;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_selectors_init(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    (*parser).selectors = lxb_css_selectors_create();
    status = lxb_css_selectors_init((*parser).selectors);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*parser).selectors = lxb_css_selectors_destroy(
            (*parser).selectors,
            true_0 != 0,
        );
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_selectors_destroy(
    mut parser: *mut lxb_css_parser_t,
) {
    if php_zend_type_core::ptr_is_present((*parser).selectors.is_null()) {
        (*parser).selectors = lxb_css_selectors_destroy(
            (*parser).selectors,
            true_0 != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_clean(mut parser: *mut lxb_css_parser_t) {
    lxb_css_syntax_tokenizer_clean((*parser).tkz);
    lxb_css_log_clean((*parser).log);
    (*parser).rules = (*parser).rules_begin;
    (*parser).states = (*parser).states_begin;
    (*parser).types_pos = (*parser).types_begin;
    (*parser).stage = LXB_CSS_PARSER_CLEAN;
    (*parser).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*parser).str_0.length = 0 as size_t;
    (*parser).fake_null = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_erase(mut parser: *mut lxb_css_parser_t) {
    lxb_css_parser_clean(parser);
    if php_zend_type_core::ptr_is_present((*parser).memory.is_null()) {
        lxb_css_memory_clean((*parser).memory);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_destroy(
    mut parser: *mut lxb_css_parser_t,
    mut self_destroy: bool,
) -> *mut lxb_css_parser_t {
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_parser_t>();
    }
    if (*parser).my_tkz {
        (*parser).tkz = lxb_css_syntax_tokenizer_destroy((*parser).tkz);
    }
    (*parser).log = lxb_css_log_destroy((*parser).log, true_0 != 0);
    if php_zend_type_core::ptr_is_present((*parser).rules_begin.is_null()) {
        (*parser).rules_begin = lexbor_free(
            (*parser).rules_begin as *mut ::core::ffi::c_void,
        ) as *mut lxb_css_syntax_rule_t;
    }
    if php_zend_type_core::ptr_is_present((*parser).states_begin.is_null()) {
        (*parser).states_begin = lexbor_free(
            (*parser).states_begin as *mut ::core::ffi::c_void,
        ) as *mut lxb_css_parser_state_t;
    }
    if php_zend_type_core::ptr_is_present((*parser).types_begin.is_null()) {
        (*parser).types_begin = lexbor_free(
            (*parser).types_begin as *mut ::core::ffi::c_void,
        ) as *mut lxb_css_syntax_token_type_t;
    }
    if php_zend_type_core::ptr_is_present((*parser).str_0.data.is_null()) {
        (*parser).str_0.data = lexbor_free(
            (*parser).str_0.data as *mut ::core::ffi::c_void,
        ) as *mut lxb_char_t;
    }
    if self_destroy {
        return lexbor_free(parser as *mut ::core::ffi::c_void) as *mut lxb_css_parser_t;
    }
    return parser;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_push(
    mut parser: *mut lxb_css_parser_t,
    mut state: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut root: bool,
) -> *mut lxb_css_parser_state_t {
    let mut current_block: u64;
    let mut length: size_t = 0;
    let mut cur_length: size_t = 0;
    (*parser).states = (*parser).states.offset(1);
    let mut states: *mut lxb_css_parser_state_t = (*parser).states;
    if states >= (*parser).states_end {
        cur_length = states.offset_from((*parser).states_begin) as ::core::ffi::c_long
            as size_t;
        if (SIZE_MAX as size_t).wrapping_sub(cur_length) < 1024 as size_t {
            current_block = 14007524093928443816;
        } else {
            length = cur_length.wrapping_add(1024 as size_t);
            states = lexbor_realloc(
                (*parser).states_begin as *mut ::core::ffi::c_void,
                length
                    .wrapping_mul(
                        ::core::mem::size_of::<lxb_css_parser_state_t>() as size_t,
                    ),
            ) as *mut lxb_css_parser_state_t;
            if php_zend_type_core::ptr_is_absent(states.is_null()) {
                current_block = 14007524093928443816;
            } else {
                (*parser).states_begin = states;
                (*parser).states_end = states.offset(length as isize);
                (*parser).states = states.offset(cur_length as isize);
                states = (*parser).states;
                current_block = 5720623009719927633;
            }
        }
        match current_block {
            5720623009719927633 => {}
            _ => {
                (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                    as ::core::ffi::c_int as lxb_status_t;
                return ::core::ptr::null_mut::<lxb_css_parser_state_t>();
            }
        }
    }
    (*states).state = state;
    (*states).context = ctx;
    (*states).root = root;
    return states;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_next(
    mut parser: *mut lxb_css_parser_t,
    mut next: lxb_css_parser_state_f,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut root: bool,
) -> *mut lxb_css_parser_state_t {
    let mut state: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    state = lxb_css_parser_states_push(parser, back, ctx, root);
    if php_zend_type_core::ptr_is_absent(state.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_parser_state_t>();
    }
    (*(*parser).rules).state = next;
    return state;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_types_push(
    mut parser: *mut lxb_css_parser_t,
    mut type_0: lxb_css_syntax_token_type_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut new_length: size_t = 0;
    let mut tmp: *mut lxb_css_syntax_token_type_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_type_t,
    >();
    if (*parser).types_pos >= (*parser).types_end {
        length = (*parser).types_end.offset_from((*parser).types_begin)
            as ::core::ffi::c_long as size_t;
        if (SIZE_MAX as size_t).wrapping_sub(length) < 1024 as size_t {
            return LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int as lxb_status_t;
        }
        new_length = length.wrapping_add(1024 as size_t);
        tmp = lexbor_realloc(
            (*parser).types_begin as *mut ::core::ffi::c_void,
            new_length
                .wrapping_mul(
                    ::core::mem::size_of::<lxb_css_syntax_token_type_t>() as size_t,
                ),
        ) as *mut lxb_css_syntax_token_type_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*parser).types_begin = tmp;
        (*parser).types_end = tmp.offset(new_length as isize);
        (*parser).types_pos = (*parser).types_begin.offset(length as isize);
    }
    let fresh0 = (*parser).types_pos;
    (*parser).types_pos = (*parser).types_pos.offset(1);
    *fresh0 = type_0;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_stop(mut parser: *mut lxb_css_parser_t) -> bool {
    (*parser).loop_0 = false_0 != 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_fail(
    mut parser: *mut lxb_css_parser_t,
    mut status: lxb_status_t,
) -> bool {
    (*parser).status = status;
    (*parser).loop_0 = false_0 != 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_unexpected(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    lxb_css_parser_unexpected_status(parser);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_success(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    (*(*parser).rules).state = Some(
        lxb_css_state_success
            as unsafe extern "C" fn(
                *mut lxb_css_parser_t,
                *const lxb_css_syntax_token_t,
                *mut ::core::ffi::c_void,
            ) -> bool,
    ) as lxb_css_parser_state_f;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_failed(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    let mut rule: *mut lxb_css_syntax_rule_t = (*parser).rules;
    (*rule).state = (*(*rule).cbx.cb).failed;
    (*rule).failed = true_0 != 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_unexpected_status(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    (*parser).status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
        as lxb_status_t;
    (*(*parser).rules).failed = true_0 != 0;
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_unexpected_data(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> bool {
    static mut selectors: [::core::ffi::c_char; 10] = unsafe {
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"Selectors\0")
    };
    (*parser).status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
        as lxb_status_t;
    if lxb_css_syntax_token_error(
            parser,
            token,
            &raw const selectors as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        return lxb_css_parser_memory_fail(parser);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_unexpected_data_status(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    static mut selectors: [::core::ffi::c_char; 10] = unsafe {
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"Selectors\0")
    };
    (*parser).status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
        as lxb_status_t;
    if lxb_css_syntax_token_error(
            parser,
            token,
            &raw const selectors as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_memory_fail_null(
    mut parser: *mut lxb_css_parser_t,
) -> *mut ::core::ffi::c_void {
    (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
        as lxb_status_t;
    (*parser).loop_0 = false_0 != 0;
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_memory_fail(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
        as lxb_status_t;
    (*parser).loop_0 = false_0 != 0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_memory_fail_status(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
        as lxb_status_t;
    (*parser).loop_0 = false_0 != 0;
    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_status_noi(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    return lxb_css_parser_status(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_memory_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_memory_t {
    return lxb_css_parser_memory(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_memory_set_noi(
    mut parser: *mut lxb_css_parser_t,
    mut memory: *mut lxb_css_memory_t,
) {
    lxb_css_parser_memory_set(parser, memory);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_selectors_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_selectors_t {
    return lxb_css_parser_selectors(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_selectors_set_noi(
    mut parser: *mut lxb_css_parser_t,
    mut selectors: *mut lxb_css_selectors_t,
) {
    lxb_css_parser_selectors_set(parser, selectors);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_is_running_noi(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return lxb_css_parser_is_running(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_status_is_unexpected_data_noi(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return lxb_css_parser_status_is_unexpected_data(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_failed_set_noi(
    mut parser: *mut lxb_css_parser_t,
    mut is: bool,
) {
    lxb_css_parser_failed_set(parser, is);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_failed_set_by_id_noi(
    mut parser: *mut lxb_css_parser_t,
    mut idx: ::core::ffi::c_int,
    mut is: bool,
) {
    lxb_css_parser_failed_set_by_id(parser, idx, is);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_is_failed_noi(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return lxb_css_parser_is_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_set_ok_noi(mut parser: *mut lxb_css_parser_t) {
    lxb_css_parser_set_ok(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_buffer_noi(
    mut parser: *mut lxb_css_parser_t,
    mut length: *mut size_t,
) -> *const lxb_char_t {
    return lxb_css_parser_buffer(parser, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_buffer_set_noi(
    mut parser: *mut lxb_css_parser_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) {
    lxb_css_parser_buffer_set(parser, data, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_state_noi(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_css_parser_state_f {
    return lxb_css_parser_state(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_state_set_noi(
    mut parser: *mut lxb_css_parser_t,
    mut state: lxb_css_parser_state_f,
) {
    lxb_css_parser_state_set(parser, state);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_current_rule_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_syntax_rule_t {
    return lxb_css_parser_current_rule(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_rule_deep_noi(
    mut parser: *mut lxb_css_parser_t,
) -> size_t {
    return lxb_css_parser_rule_deep(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_pop_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    return lxb_css_parser_states_pop(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_to_root_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    return lxb_css_parser_states_to_root(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_set_back_noi(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return lxb_css_parser_states_set_back(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_clean_noi(
    mut parser: *mut lxb_css_parser_t,
) {
    lxb_css_parser_states_clean(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_current_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    return lxb_css_parser_states_current(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_set_noi(
    mut states: *mut lxb_css_parser_state_t,
    mut state: lxb_css_parser_state_f,
    mut context: *mut ::core::ffi::c_void,
) {
    lxb_css_parser_states_set(states, state, context);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_up_noi(
    mut parser: *mut lxb_css_parser_t,
) {
    lxb_css_parser_states_up(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_states_down_noi(
    mut parser: *mut lxb_css_parser_t,
) {
    lxb_css_parser_states_down(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_log_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_log_t {
    return lxb_css_parser_log(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_token_end_noi(
    mut parser: *mut lxb_css_parser_t,
    mut offset: size_t,
) -> *const lxb_css_syntax_token_t {
    return lxb_css_parser_token_end(parser, offset);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_parser_set_context_noi(
    mut parser: *mut lxb_css_parser_t,
    mut ctx: *mut ::core::ffi::c_void,
) {
    lxb_css_parser_set_context(parser, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_set_return_noi(
    mut parser: *mut lxb_css_parser_t,
    mut value: *mut ::core::ffi::c_void,
) {
    lxb_css_syntax_set_return(parser, value);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_returned_noi(
    mut parser: *mut lxb_css_parser_t,
) -> *mut ::core::ffi::c_void {
    return lxb_css_syntax_returned(parser);
}
