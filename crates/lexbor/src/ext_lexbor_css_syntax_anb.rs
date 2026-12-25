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
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_conv_float_to_data(
        num: ::core::ffi::c_double,
        buf: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
    fn lexbor_conv_data_to_long(
        data: *mut *const lxb_char_t,
        length: size_t,
    ) -> ::core::ffi::c_long;
    fn lexbor_serialize_length_cb(
        data: *const lxb_char_t,
        length: size_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_serialize_copy_cb(
        data: *const lxb_char_t,
        length: size_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lxb_css_syntax_token_error(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        module_name: *const ::core::ffi::c_char,
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_parser_run(parser: *mut lxb_css_parser_t) -> lxb_status_t;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_syntax_parser_pipe_push(
        parser: *mut lxb_css_parser_t,
        pipe: *const lxb_css_syntax_cb_pipe_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_parser_clean(parser: *mut lxb_css_parser_t);
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_state_failed(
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const LONG_MIN: ::core::ffi::c_long = -__LONG_MAX__ - 1 as ::core::ffi::c_long;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_conv_double_to_long(
    mut number: ::core::ffi::c_double,
) -> ::core::ffi::c_long {
    if number > LONG_MAX as ::core::ffi::c_double {
        return LONG_MAX;
    }
    if number < LONG_MIN as ::core::ffi::c_double {
        return -LONG_MAX;
    }
    return number as ::core::ffi::c_long;
}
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
unsafe extern "C" fn lxb_css_parser_buffer_set(
    mut parser: *mut lxb_css_parser_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) {
    lxb_css_syntax_tokenizer_buffer_set((*parser).tkz, data, length);
}
static mut lxb_css_syntax_anb_pipe: lxb_css_syntax_cb_pipe_t = unsafe {
    lxb_css_syntax_cb_pipe {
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
                lxb_css_syntax_anb_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> lxb_status_t,
            ),
        },
        prelude: Some(
            lxb_css_syntax_anb_state
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_anb_parse(
    mut parser: *mut lxb_css_parser_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> lxb_css_syntax_anb_t {
    let mut status: lxb_status_t = 0;
    let mut anb: lxb_css_syntax_anb_t = lxb_css_syntax_anb_t { a: 0, b: 0 };
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    memset(
        &raw mut anb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_css_syntax_anb_t>() as size_t,
    );
    if (*parser).stage as ::core::ffi::c_uint
        != LXB_CSS_PARSER_CLEAN as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*parser).stage as ::core::ffi::c_uint
            == LXB_CSS_PARSER_RUN as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*parser).status = LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int
                as lxb_status_t;
            return anb;
        }
        lxb_css_parser_clean(parser);
    }
    lxb_css_parser_buffer_set(parser, data, length);
    rule = lxb_css_syntax_parser_pipe_push(
        parser,
        &raw const lxb_css_syntax_anb_pipe,
        None,
        &raw mut anb as *mut ::core::ffi::c_void,
        LXB_CSS_SYNTAX_TOKEN_UNDEF,
    );
    if php_zend_type_core::ptr_is_absent(rule.is_null()) {
        return anb;
    }
    (*(*parser).tkz).with_comment = false_0 != 0;
    (*parser).stage = LXB_CSS_PARSER_RUN;
    status = lxb_css_syntax_parser_run(parser);
    status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*parser).stage = LXB_CSS_PARSER_END;
    return anb;
}
unsafe extern "C" fn lxb_css_syntax_anb_state(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    (*parser).status = lxb_css_syntax_anb_handler(
        parser,
        token,
        ctx as *mut lxb_css_syntax_anb_t,
    );
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
        || (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_anb_fail(parser, token);
    }
    return lxb_css_parser_success(parser);
}
unsafe extern "C" fn lxb_css_syntax_anb_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_syntax_anb_fail(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> *mut lxb_css_log_message_t {
    (*parser).status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
        as lxb_status_t;
    static mut anb: [::core::ffi::c_char; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"An+B\0")
    };
    return lxb_css_syntax_token_error(
        parser,
        token,
        &raw const anb as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_anb_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut anb: *mut lxb_css_syntax_anb_t,
) -> lxb_status_t {
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut ident: *mut lxb_css_syntax_token_ident_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_ident_t,
    >();
    loop {
        match (*token).type_0 as ::core::ffi::c_uint {
            11 => {
                if (*(token as *mut lxb_css_syntax_token_dimension_t)).num.is_float {
                    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                        as lxb_status_t;
                }
                (*anb).a = lexbor_conv_double_to_long(
                    (*(token as *mut lxb_css_syntax_token_dimension_t)).num.num,
                );
                ident = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t))
                    .str_0 as *mut lxb_css_syntax_token_ident_t;
                break;
            }
            1 => return lxb_css_syntax_anb_state_ident(parser, token, anb),
            14 => {
                if (*(token as *mut lxb_css_syntax_token_number_t)).is_float {
                    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                        as lxb_status_t;
                }
                (*anb).a = 0 as ::core::ffi::c_long;
                (*anb).b = lexbor_conv_double_to_long(
                    (*(token as *mut lxb_css_syntax_token_number_t)).num,
                );
                lxb_css_syntax_parser_consume(parser);
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            12 => {
                if (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    != '+' as i32 as lxb_codepoint_t
                {
                    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                        as lxb_status_t;
                }
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                        as lxb_status_t;
                }
                (*anb).a = 1 as ::core::ffi::c_long;
                ident = token as *mut lxb_css_syntax_token_ident_t;
                break;
            }
            10 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
            }
            _ => {
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
    }
    data = (*ident).data;
    end = (*ident).data.offset((*ident).length as isize);
    if *data as ::core::ffi::c_int != 'n' as i32
        && *data as ::core::ffi::c_int != 'N' as i32
    {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    data = data.offset(1);
    return lxb_css_syntax_anb_state_ident_data(parser, anb, token, data, end);
}
unsafe extern "C" fn lxb_css_syntax_anb_state_ident(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut anb: *mut lxb_css_syntax_anb_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut c: lxb_char_t = 0;
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut ident: *mut lxb_css_syntax_token_ident_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_ident_t,
    >();
    static mut odd: [lxb_char_t; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [lxb_char_t; 4]>(*b"odd\0")
    };
    static mut even: [lxb_char_t; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [lxb_char_t; 5]>(*b"even\0")
    };
    ident = token as *mut lxb_css_syntax_token_ident_t;
    length = (*ident).length;
    data = (*ident).data;
    end = data.offset(length as isize);
    let fresh1 = data;
    data = data.offset(1);
    c = *fresh1;
    if c as ::core::ffi::c_int == 'n' as i32 || c as ::core::ffi::c_int == 'N' as i32 {
        (*anb).a = 1 as ::core::ffi::c_long;
    } else if c as ::core::ffi::c_int == '-' as i32 {
        if data >= end {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        let fresh2 = data;
        data = data.offset(1);
        c = *fresh2;
        if c as ::core::ffi::c_int != 'n' as i32 && c as ::core::ffi::c_int != 'N' as i32
        {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*anb).a = -(1 as ::core::ffi::c_int) as ::core::ffi::c_long;
    } else if length
        == (::core::mem::size_of::<[lxb_char_t; 4]>() as usize).wrapping_sub(1 as usize)
        && lexbor_str_data_ncasecmp(
            (*ident).data,
            &raw const odd as *const lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        (*anb).a = 2 as ::core::ffi::c_long;
        (*anb).b = 1 as ::core::ffi::c_long;
        lxb_css_syntax_parser_consume(parser);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    } else if length
        == (::core::mem::size_of::<[lxb_char_t; 5]>() as usize).wrapping_sub(1 as usize)
        && lexbor_str_data_ncasecmp(
            (*ident).data,
            &raw const even as *const lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        (*anb).a = 2 as ::core::ffi::c_long;
        (*anb).b = 0 as ::core::ffi::c_long;
        lxb_css_syntax_parser_consume(parser);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    } else {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t
    }
    return lxb_css_syntax_anb_state_ident_data(parser, anb, token, data, end);
}
unsafe extern "C" fn lxb_css_syntax_anb_state_ident_data(
    mut parser: *mut lxb_css_parser_t,
    mut anb: *mut lxb_css_syntax_anb_t,
    mut token: *const lxb_css_syntax_token_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut sign: ::core::ffi::c_uint = 0;
    let mut c: lxb_char_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    sign = 0 as ::core::ffi::c_uint;
    if data >= end {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return (*(*parser).tkz).status;
        }
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return (*(*parser).tkz).status;
            }
        }
        match (*token).type_0 as ::core::ffi::c_uint {
            14 => {
                if !(*(token as *mut lxb_css_syntax_token_number_t)).have_sign {
                    (*anb).b = 0 as ::core::ffi::c_long;
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
            }
            12 => {
                c = (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    as lxb_char_t;
                match c as ::core::ffi::c_int {
                    45 => {
                        sign = 1 as ::core::ffi::c_uint;
                    }
                    43 => {
                        sign = 2 as ::core::ffi::c_uint;
                    }
                    _ => {
                        (*anb).b = 0 as ::core::ffi::c_long;
                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                    }
                }
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    lxb_css_syntax_parser_consume(parser);
                    token = lxb_css_syntax_parser_token(parser);
                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                        return (*(*parser).tkz).status;
                    }
                }
            }
            27 => {
                (*anb).b = 0 as ::core::ffi::c_long;
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            _ => {
                (*anb).b = 0 as ::core::ffi::c_long;
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        }
        current_block = 17517646728713700758;
    } else {
        let fresh0 = data;
        data = data.offset(1);
        c = *fresh0;
        if c as ::core::ffi::c_int != '-' as i32 {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        if data < end {
            p = data;
            (*anb).b = -lexbor_conv_data_to_long(
                &raw mut data,
                end.offset_from(data) as ::core::ffi::c_long as size_t,
            );
            if (*anb).b > 0 as ::core::ffi::c_long || data == p || data < end {
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
            current_block = 9009139319274321104;
        } else {
            sign = 1 as ::core::ffi::c_uint;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return (*(*parser).tkz).status;
            }
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
            }
            current_block = 17517646728713700758;
        }
    }
    match current_block {
        17517646728713700758 => {
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
            if (*(token as *mut lxb_css_syntax_token_number_t)).is_float
                as ::core::ffi::c_int != 0
                || sign > 0 as ::core::ffi::c_uint
                    && (*(token as *mut lxb_css_syntax_token_number_t)).have_sign
                        as ::core::ffi::c_int != 0
            {
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
            (*anb).b = lexbor_conv_double_to_long(
                (*(token as *mut lxb_css_syntax_token_number_t)).num,
            );
            if sign == 1 as ::core::ffi::c_uint {
                (*anb).b = -(*anb).b;
            }
        }
        _ => {}
    }
    lxb_css_syntax_parser_consume(parser);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_anb_serialize(
    mut anb: *mut lxb_css_syntax_anb_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if php_zend_type_core::ptr_is_absent(anb.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    static mut odd: [lxb_char_t; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [lxb_char_t; 4]>(*b"odd\0")
    };
    static mut even: [lxb_char_t; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [lxb_char_t; 5]>(*b"even\0")
    };
    if (*anb).a == 2 as ::core::ffi::c_long {
        if (*anb).b == 1 as ::core::ffi::c_long {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                &raw const odd as *const lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
                ctx,
            );
        }
        if (*anb).b == 0 as ::core::ffi::c_long {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                &raw const even as *const lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                ctx,
            );
        }
    }
    p = &raw mut buf as *mut lxb_char_t;
    end = p.offset(::core::mem::size_of::<[lxb_char_t; 128]>() as usize as isize);
    if (*anb).a == 1 as ::core::ffi::c_long {
        *p = '+' as i32 as lxb_char_t;
        p = p.offset(1);
    } else if (*anb).a == -(1 as ::core::ffi::c_int) as ::core::ffi::c_long {
        *p = '-' as i32 as lxb_char_t;
        p = p.offset(1);
    } else {
        p = p
            .offset(
                lexbor_conv_float_to_data(
                    (*anb).a as ::core::ffi::c_double,
                    p,
                    end.offset_from(p) as ::core::ffi::c_long as size_t,
                ) as isize,
            );
        if p >= end {
            return LXB_STATUS_ERROR_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
    }
    *p = 'n' as i32 as lxb_char_t;
    p = p.offset(1);
    if p >= end {
        return cb
            .expect(
                "non-null function pointer",
            )(
            &raw mut buf as *mut lxb_char_t,
            p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long
                as size_t,
            ctx,
        );
    }
    if (*anb).b == 0 as ::core::ffi::c_long {
        return cb
            .expect(
                "non-null function pointer",
            )(
            &raw mut buf as *mut lxb_char_t,
            p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long
                as size_t,
            ctx,
        );
    }
    if (*anb).b > 0 as ::core::ffi::c_long {
        *p = '+' as i32 as lxb_char_t;
        p = p.offset(1);
        if p >= end {
            return LXB_STATUS_ERROR_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
    }
    p = p
        .offset(
            lexbor_conv_float_to_data(
                (*anb).b as ::core::ffi::c_double,
                p,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as isize,
        );
    return cb
        .expect(
            "non-null function pointer",
        )(
        &raw mut buf as *mut lxb_char_t,
        p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long as size_t,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_anb_serialize_char(
    mut anb: *mut lxb_css_syntax_anb_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_syntax_anb_serialize(
        anb,
        Some(
            lexbor_serialize_length_cb
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        &raw mut length as *mut ::core::ffi::c_void,
    );
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        str.data = lexbor_malloc(length.wrapping_add(1 as size_t)) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_present(str.data.is_null()) {
            str.length = 0 as size_t;
            status = lxb_css_syntax_anb_serialize(
                anb,
                Some(
                    lexbor_serialize_copy_cb
                        as unsafe extern "C" fn(
                            *const lxb_char_t,
                            size_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
                &raw mut str as *mut ::core::ffi::c_void,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                lexbor_free(str.data as *mut ::core::ffi::c_void);
            } else {
                *str.data.offset(str.length as isize) = '\0' as i32 as lxb_char_t;
                if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                    *out_length = str.length;
                }
                return str.data;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(out_length.is_null()) {
        *out_length = 0 as size_t;
    }
    return ::core::ptr::null_mut::<lxb_char_t>();
}
pub const __LONG_MAX__: ::core::ffi::c_long = ::core::ffi::c_long::MAX;
