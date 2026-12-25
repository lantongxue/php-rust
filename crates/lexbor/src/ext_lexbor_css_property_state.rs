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
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_css_value_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> lxb_css_value_type_t;
    fn lxb_css_syntax_token_serialize_str(
        token: *const lxb_css_syntax_token_t,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_token_wo_ws(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_failed(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_unit_absolute_relative_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_data_t;
    fn lxb_css_unit_angle_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_data_t;
    static lexbor_str_res_map_hex: [lxb_char_t; 256];
    static lexbor_str_res_map_lowercase: [lxb_char_t; 256];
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
pub struct lxb_css_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
}
pub type C2RustUnnamed_9 = ::core::ffi::c_uint;
pub const LXB_CSS_VALUE__LAST_ENTRY: C2RustUnnamed_9 = 373;
pub const LXB_CSS_VALUE_SIDEWAYS_LR: C2RustUnnamed_9 = 372;
pub const LXB_CSS_VALUE_SIDEWAYS_RL: C2RustUnnamed_9 = 371;
pub const LXB_CSS_VALUE_VERTICAL_LR: C2RustUnnamed_9 = 370;
pub const LXB_CSS_VALUE_VERTICAL_RL: C2RustUnnamed_9 = 369;
pub const LXB_CSS_VALUE_HORIZONTAL_TB: C2RustUnnamed_9 = 368;
pub const LXB_CSS_VALUE_CLEAR: C2RustUnnamed_9 = 367;
pub const LXB_CSS_VALUE_MAXIMUM: C2RustUnnamed_9 = 366;
pub const LXB_CSS_VALUE_MINIMUM: C2RustUnnamed_9 = 365;
pub const LXB_CSS_VALUE_BOTH: C2RustUnnamed_9 = 364;
pub const LXB_CSS_VALUE_BREAK_ALL: C2RustUnnamed_9 = 363;
pub const LXB_CSS_VALUE_KEEP_ALL: C2RustUnnamed_9 = 362;
pub const LXB_CSS_VALUE_PRE_LINE: C2RustUnnamed_9 = 361;
pub const LXB_CSS_VALUE_BREAK_SPACES: C2RustUnnamed_9 = 360;
pub const LXB_CSS_VALUE_PRE_WRAP: C2RustUnnamed_9 = 359;
pub const LXB_CSS_VALUE_PRE: C2RustUnnamed_9 = 358;
pub const LXB_CSS_VALUE_COLLAPSE: C2RustUnnamed_9 = 357;
pub const LXB_CSS_VALUE_PLAINTEXT: C2RustUnnamed_9 = 356;
pub const LXB_CSS_VALUE_ISOLATE_OVERRIDE: C2RustUnnamed_9 = 355;
pub const LXB_CSS_VALUE_BIDI_OVERRIDE: C2RustUnnamed_9 = 354;
pub const LXB_CSS_VALUE_ISOLATE: C2RustUnnamed_9 = 353;
pub const LXB_CSS_VALUE_EMBED: C2RustUnnamed_9 = 352;
pub const LXB_CSS_VALUE_FULL_SIZE_KANA: C2RustUnnamed_9 = 351;
pub const LXB_CSS_VALUE_FULL_WIDTH: C2RustUnnamed_9 = 350;
pub const LXB_CSS_VALUE_LOWERCASE: C2RustUnnamed_9 = 349;
pub const LXB_CSS_VALUE_UPPERCASE: C2RustUnnamed_9 = 348;
pub const LXB_CSS_VALUE_CAPITALIZE: C2RustUnnamed_9 = 347;
pub const LXB_CSS_VALUE_ELLIPSIS: C2RustUnnamed_9 = 346;
pub const LXB_CSS_VALUE_SIDEWAYS: C2RustUnnamed_9 = 345;
pub const LXB_CSS_VALUE_UPRIGHT: C2RustUnnamed_9 = 344;
pub const LXB_CSS_VALUE_MIXED: C2RustUnnamed_9 = 343;
pub const LXB_CSS_VALUE_INTER_CHARACTER: C2RustUnnamed_9 = 342;
pub const LXB_CSS_VALUE_INTER_WORD: C2RustUnnamed_9 = 341;
pub const LXB_CSS_VALUE_EACH_LINE: C2RustUnnamed_9 = 340;
pub const LXB_CSS_VALUE_WAVY: C2RustUnnamed_9 = 339;
pub const LXB_CSS_VALUE_BLINK: C2RustUnnamed_9 = 338;
pub const LXB_CSS_VALUE_LINE_THROUGH: C2RustUnnamed_9 = 337;
pub const LXB_CSS_VALUE_OVERLINE: C2RustUnnamed_9 = 336;
pub const LXB_CSS_VALUE_UNDERLINE: C2RustUnnamed_9 = 335;
pub const LXB_CSS_VALUE_DIGITS: C2RustUnnamed_9 = 334;
pub const LXB_CSS_VALUE_ALL: C2RustUnnamed_9 = 333;
pub const LXB_CSS_VALUE_JUSTIFY_ALL: C2RustUnnamed_9 = 332;
pub const LXB_CSS_VALUE_MATCH_PARENT: C2RustUnnamed_9 = 331;
pub const LXB_CSS_VALUE_JUSTIFY: C2RustUnnamed_9 = 330;
pub const LXB_CSS_VALUE_FIXED: C2RustUnnamed_9 = 329;
pub const LXB_CSS_VALUE_STICKY: C2RustUnnamed_9 = 328;
pub const LXB_CSS_VALUE_ABSOLUTE: C2RustUnnamed_9 = 327;
pub const LXB_CSS_VALUE_RELATIVE: C2RustUnnamed_9 = 326;
pub const LXB_CSS_VALUE_STATIC: C2RustUnnamed_9 = 325;
pub const LXB_CSS_VALUE_BREAK_WORD: C2RustUnnamed_9 = 324;
pub const LXB_CSS_VALUE_SCROLL: C2RustUnnamed_9 = 323;
pub const LXB_CSS_VALUE_CLIP: C2RustUnnamed_9 = 322;
pub const LXB_CSS_VALUE_VISIBLE: C2RustUnnamed_9 = 321;
pub const LXB_CSS_VALUE_ANYWHERE: C2RustUnnamed_9 = 320;
pub const LXB_CSS_VALUE_STRICT: C2RustUnnamed_9 = 319;
pub const LXB_CSS_VALUE_LOOSE: C2RustUnnamed_9 = 318;
pub const LXB_CSS_VALUE_MANUAL: C2RustUnnamed_9 = 317;
pub const LXB_CSS_VALUE__ANGLE: C2RustUnnamed_9 = 316;
pub const LXB_CSS_VALUE_MAX_CONTENT: C2RustUnnamed_9 = 315;
pub const LXB_CSS_VALUE_MIN_CONTENT: C2RustUnnamed_9 = 314;
pub const LXB_CSS_VALUE_ALLOW_END: C2RustUnnamed_9 = 313;
pub const LXB_CSS_VALUE_FORCE_END: C2RustUnnamed_9 = 312;
pub const LXB_CSS_VALUE_LIGHTER: C2RustUnnamed_9 = 311;
pub const LXB_CSS_VALUE_BOLDER: C2RustUnnamed_9 = 310;
pub const LXB_CSS_VALUE_BOLD: C2RustUnnamed_9 = 309;
pub const LXB_CSS_VALUE_OBLIQUE: C2RustUnnamed_9 = 308;
pub const LXB_CSS_VALUE_ITALIC: C2RustUnnamed_9 = 307;
pub const LXB_CSS_VALUE_ULTRA_EXPANDED: C2RustUnnamed_9 = 306;
pub const LXB_CSS_VALUE_EXTRA_EXPANDED: C2RustUnnamed_9 = 305;
pub const LXB_CSS_VALUE_EXPANDED: C2RustUnnamed_9 = 304;
pub const LXB_CSS_VALUE_SEMI_EXPANDED: C2RustUnnamed_9 = 303;
pub const LXB_CSS_VALUE_SEMI_CONDENSED: C2RustUnnamed_9 = 302;
pub const LXB_CSS_VALUE_CONDENSED: C2RustUnnamed_9 = 301;
pub const LXB_CSS_VALUE_EXTRA_CONDENSED: C2RustUnnamed_9 = 300;
pub const LXB_CSS_VALUE_ULTRA_CONDENSED: C2RustUnnamed_9 = 299;
pub const LXB_CSS_VALUE_NORMAL: C2RustUnnamed_9 = 298;
pub const LXB_CSS_VALUE_SMALLER: C2RustUnnamed_9 = 297;
pub const LXB_CSS_VALUE_LARGER: C2RustUnnamed_9 = 296;
pub const LXB_CSS_VALUE_XXX_LARGE: C2RustUnnamed_9 = 295;
pub const LXB_CSS_VALUE_XX_LARGE: C2RustUnnamed_9 = 294;
pub const LXB_CSS_VALUE_X_LARGE: C2RustUnnamed_9 = 293;
pub const LXB_CSS_VALUE_LARGE: C2RustUnnamed_9 = 292;
pub const LXB_CSS_VALUE_SMALL: C2RustUnnamed_9 = 291;
pub const LXB_CSS_VALUE_X_SMALL: C2RustUnnamed_9 = 290;
pub const LXB_CSS_VALUE_XX_SMALL: C2RustUnnamed_9 = 289;
pub const LXB_CSS_VALUE_UI_ROUNDED: C2RustUnnamed_9 = 288;
pub const LXB_CSS_VALUE_UI_MONOSPACE: C2RustUnnamed_9 = 287;
pub const LXB_CSS_VALUE_UI_SANS_SERIF: C2RustUnnamed_9 = 286;
pub const LXB_CSS_VALUE_UI_SERIF: C2RustUnnamed_9 = 285;
pub const LXB_CSS_VALUE_FANGSONG: C2RustUnnamed_9 = 284;
pub const LXB_CSS_VALUE_MATH: C2RustUnnamed_9 = 283;
pub const LXB_CSS_VALUE_EMOJI: C2RustUnnamed_9 = 282;
pub const LXB_CSS_VALUE_SYSTEM_UI: C2RustUnnamed_9 = 281;
pub const LXB_CSS_VALUE_MONOSPACE: C2RustUnnamed_9 = 280;
pub const LXB_CSS_VALUE_FANTASY: C2RustUnnamed_9 = 279;
pub const LXB_CSS_VALUE_CURSIVE: C2RustUnnamed_9 = 278;
pub const LXB_CSS_VALUE_SANS_SERIF: C2RustUnnamed_9 = 277;
pub const LXB_CSS_VALUE_SERIF: C2RustUnnamed_9 = 276;
pub const LXB_CSS_VALUE_PAGE: C2RustUnnamed_9 = 275;
pub const LXB_CSS_VALUE_REGION: C2RustUnnamed_9 = 274;
pub const LXB_CSS_VALUE__INTEGER: C2RustUnnamed_9 = 273;
pub const LXB_CSS_VALUE_SNAP_INLINE: C2RustUnnamed_9 = 272;
pub const LXB_CSS_VALUE_NEAR: C2RustUnnamed_9 = 271;
pub const LXB_CSS_VALUE_END: C2RustUnnamed_9 = 270;
pub const LXB_CSS_VALUE_START: C2RustUnnamed_9 = 269;
pub const LXB_CSS_VALUE_SNAP_BLOCK: C2RustUnnamed_9 = 268;
pub const LXB_CSS_VALUE_WRAP_REVERSE: C2RustUnnamed_9 = 267;
pub const LXB_CSS_VALUE_WRAP: C2RustUnnamed_9 = 266;
pub const LXB_CSS_VALUE_NOWRAP: C2RustUnnamed_9 = 265;
pub const LXB_CSS_VALUE__NUMBER: C2RustUnnamed_9 = 264;
pub const LXB_CSS_VALUE_COLUMN_REVERSE: C2RustUnnamed_9 = 263;
pub const LXB_CSS_VALUE_COLUMN: C2RustUnnamed_9 = 262;
pub const LXB_CSS_VALUE_ROW_REVERSE: C2RustUnnamed_9 = 261;
pub const LXB_CSS_VALUE_ROW: C2RustUnnamed_9 = 260;
pub const LXB_CSS_VALUE_CONTENT: C2RustUnnamed_9 = 259;
pub const LXB_CSS_VALUE_HANGING: C2RustUnnamed_9 = 258;
pub const LXB_CSS_VALUE_INLINE_GRID: C2RustUnnamed_9 = 257;
pub const LXB_CSS_VALUE_INLINE_FLEX: C2RustUnnamed_9 = 256;
pub const LXB_CSS_VALUE_INLINE_TABLE: C2RustUnnamed_9 = 255;
pub const LXB_CSS_VALUE_INLINE_BLOCK: C2RustUnnamed_9 = 254;
pub const LXB_CSS_VALUE_CONTENTS: C2RustUnnamed_9 = 253;
pub const LXB_CSS_VALUE_RUBY_TEXT_CONTAINER: C2RustUnnamed_9 = 252;
pub const LXB_CSS_VALUE_RUBY_BASE_CONTAINER: C2RustUnnamed_9 = 251;
pub const LXB_CSS_VALUE_RUBY_TEXT: C2RustUnnamed_9 = 250;
pub const LXB_CSS_VALUE_RUBY_BASE: C2RustUnnamed_9 = 249;
pub const LXB_CSS_VALUE_TABLE_CAPTION: C2RustUnnamed_9 = 248;
pub const LXB_CSS_VALUE_TABLE_COLUMN: C2RustUnnamed_9 = 247;
pub const LXB_CSS_VALUE_TABLE_COLUMN_GROUP: C2RustUnnamed_9 = 246;
pub const LXB_CSS_VALUE_TABLE_CELL: C2RustUnnamed_9 = 245;
pub const LXB_CSS_VALUE_TABLE_ROW: C2RustUnnamed_9 = 244;
pub const LXB_CSS_VALUE_TABLE_FOOTER_GROUP: C2RustUnnamed_9 = 243;
pub const LXB_CSS_VALUE_TABLE_HEADER_GROUP: C2RustUnnamed_9 = 242;
pub const LXB_CSS_VALUE_TABLE_ROW_GROUP: C2RustUnnamed_9 = 241;
pub const LXB_CSS_VALUE_LIST_ITEM: C2RustUnnamed_9 = 240;
pub const LXB_CSS_VALUE_RUBY: C2RustUnnamed_9 = 239;
pub const LXB_CSS_VALUE_GRID: C2RustUnnamed_9 = 238;
pub const LXB_CSS_VALUE_FLEX: C2RustUnnamed_9 = 237;
pub const LXB_CSS_VALUE_TABLE: C2RustUnnamed_9 = 236;
pub const LXB_CSS_VALUE_FLOW_ROOT: C2RustUnnamed_9 = 235;
pub const LXB_CSS_VALUE_FLOW: C2RustUnnamed_9 = 234;
pub const LXB_CSS_VALUE_RUN_IN: C2RustUnnamed_9 = 233;
pub const LXB_CSS_VALUE_INLINE: C2RustUnnamed_9 = 232;
pub const LXB_CSS_VALUE_BLOCK: C2RustUnnamed_9 = 231;
pub const LXB_CSS_VALUE_RTL: C2RustUnnamed_9 = 230;
pub const LXB_CSS_VALUE_LTR: C2RustUnnamed_9 = 229;
pub const LXB_CSS_VALUE_COLOR: C2RustUnnamed_9 = 228;
pub const LXB_CSS_VALUE_OKLCH: C2RustUnnamed_9 = 227;
pub const LXB_CSS_VALUE_OKLAB: C2RustUnnamed_9 = 226;
pub const LXB_CSS_VALUE_LCH: C2RustUnnamed_9 = 225;
pub const LXB_CSS_VALUE_LAB: C2RustUnnamed_9 = 224;
pub const LXB_CSS_VALUE_HWB: C2RustUnnamed_9 = 223;
pub const LXB_CSS_VALUE_HSLA: C2RustUnnamed_9 = 222;
pub const LXB_CSS_VALUE_HSL: C2RustUnnamed_9 = 221;
pub const LXB_CSS_VALUE_RGBA: C2RustUnnamed_9 = 220;
pub const LXB_CSS_VALUE_RGB: C2RustUnnamed_9 = 219;
pub const LXB_CSS_VALUE_ACCENTCOLORTEXT: C2RustUnnamed_9 = 218;
pub const LXB_CSS_VALUE_ACCENTCOLOR: C2RustUnnamed_9 = 217;
pub const LXB_CSS_VALUE_GRAYTEXT: C2RustUnnamed_9 = 216;
pub const LXB_CSS_VALUE_MARKTEXT: C2RustUnnamed_9 = 215;
pub const LXB_CSS_VALUE_MARK: C2RustUnnamed_9 = 214;
pub const LXB_CSS_VALUE_SELECTEDITEMTEXT: C2RustUnnamed_9 = 213;
pub const LXB_CSS_VALUE_SELECTEDITEM: C2RustUnnamed_9 = 212;
pub const LXB_CSS_VALUE_HIGHLIGHTTEXT: C2RustUnnamed_9 = 211;
pub const LXB_CSS_VALUE_HIGHLIGHT: C2RustUnnamed_9 = 210;
pub const LXB_CSS_VALUE_FIELDTEXT: C2RustUnnamed_9 = 209;
pub const LXB_CSS_VALUE_FIELD: C2RustUnnamed_9 = 208;
pub const LXB_CSS_VALUE_BUTTONBORDER: C2RustUnnamed_9 = 207;
pub const LXB_CSS_VALUE_BUTTONTEXT: C2RustUnnamed_9 = 206;
pub const LXB_CSS_VALUE_BUTTONFACE: C2RustUnnamed_9 = 205;
pub const LXB_CSS_VALUE_ACTIVETEXT: C2RustUnnamed_9 = 204;
pub const LXB_CSS_VALUE_VISITEDTEXT: C2RustUnnamed_9 = 203;
pub const LXB_CSS_VALUE_LINKTEXT: C2RustUnnamed_9 = 202;
pub const LXB_CSS_VALUE_CANVASTEXT: C2RustUnnamed_9 = 201;
pub const LXB_CSS_VALUE_CANVAS: C2RustUnnamed_9 = 200;
pub const LXB_CSS_VALUE_YELLOWGREEN: C2RustUnnamed_9 = 199;
pub const LXB_CSS_VALUE_YELLOW: C2RustUnnamed_9 = 198;
pub const LXB_CSS_VALUE_WHITESMOKE: C2RustUnnamed_9 = 197;
pub const LXB_CSS_VALUE_WHITE: C2RustUnnamed_9 = 196;
pub const LXB_CSS_VALUE_WHEAT: C2RustUnnamed_9 = 195;
pub const LXB_CSS_VALUE_VIOLET: C2RustUnnamed_9 = 194;
pub const LXB_CSS_VALUE_TURQUOISE: C2RustUnnamed_9 = 193;
pub const LXB_CSS_VALUE_TOMATO: C2RustUnnamed_9 = 192;
pub const LXB_CSS_VALUE_THISTLE: C2RustUnnamed_9 = 191;
pub const LXB_CSS_VALUE_TEAL: C2RustUnnamed_9 = 190;
pub const LXB_CSS_VALUE_TAN: C2RustUnnamed_9 = 189;
pub const LXB_CSS_VALUE_STEELBLUE: C2RustUnnamed_9 = 188;
pub const LXB_CSS_VALUE_SPRINGGREEN: C2RustUnnamed_9 = 187;
pub const LXB_CSS_VALUE_SNOW: C2RustUnnamed_9 = 186;
pub const LXB_CSS_VALUE_SLATEGREY: C2RustUnnamed_9 = 185;
pub const LXB_CSS_VALUE_SLATEGRAY: C2RustUnnamed_9 = 184;
pub const LXB_CSS_VALUE_SLATEBLUE: C2RustUnnamed_9 = 183;
pub const LXB_CSS_VALUE_SKYBLUE: C2RustUnnamed_9 = 182;
pub const LXB_CSS_VALUE_SILVER: C2RustUnnamed_9 = 181;
pub const LXB_CSS_VALUE_SIENNA: C2RustUnnamed_9 = 180;
pub const LXB_CSS_VALUE_SEASHELL: C2RustUnnamed_9 = 179;
pub const LXB_CSS_VALUE_SEAGREEN: C2RustUnnamed_9 = 178;
pub const LXB_CSS_VALUE_SANDYBROWN: C2RustUnnamed_9 = 177;
pub const LXB_CSS_VALUE_SALMON: C2RustUnnamed_9 = 176;
pub const LXB_CSS_VALUE_SADDLEBROWN: C2RustUnnamed_9 = 175;
pub const LXB_CSS_VALUE_ROYALBLUE: C2RustUnnamed_9 = 174;
pub const LXB_CSS_VALUE_ROSYBROWN: C2RustUnnamed_9 = 173;
pub const LXB_CSS_VALUE_RED: C2RustUnnamed_9 = 172;
pub const LXB_CSS_VALUE_REBECCAPURPLE: C2RustUnnamed_9 = 171;
pub const LXB_CSS_VALUE_PURPLE: C2RustUnnamed_9 = 170;
pub const LXB_CSS_VALUE_POWDERBLUE: C2RustUnnamed_9 = 169;
pub const LXB_CSS_VALUE_PLUM: C2RustUnnamed_9 = 168;
pub const LXB_CSS_VALUE_PINK: C2RustUnnamed_9 = 167;
pub const LXB_CSS_VALUE_PERU: C2RustUnnamed_9 = 166;
pub const LXB_CSS_VALUE_PEACHPUFF: C2RustUnnamed_9 = 165;
pub const LXB_CSS_VALUE_PAPAYAWHIP: C2RustUnnamed_9 = 164;
pub const LXB_CSS_VALUE_PALEVIOLETRED: C2RustUnnamed_9 = 163;
pub const LXB_CSS_VALUE_PALETURQUOISE: C2RustUnnamed_9 = 162;
pub const LXB_CSS_VALUE_PALEGREEN: C2RustUnnamed_9 = 161;
pub const LXB_CSS_VALUE_PALEGOLDENROD: C2RustUnnamed_9 = 160;
pub const LXB_CSS_VALUE_ORCHID: C2RustUnnamed_9 = 159;
pub const LXB_CSS_VALUE_ORANGERED: C2RustUnnamed_9 = 158;
pub const LXB_CSS_VALUE_ORANGE: C2RustUnnamed_9 = 157;
pub const LXB_CSS_VALUE_OLIVEDRAB: C2RustUnnamed_9 = 156;
pub const LXB_CSS_VALUE_OLIVE: C2RustUnnamed_9 = 155;
pub const LXB_CSS_VALUE_OLDLACE: C2RustUnnamed_9 = 154;
pub const LXB_CSS_VALUE_NAVY: C2RustUnnamed_9 = 153;
pub const LXB_CSS_VALUE_NAVAJOWHITE: C2RustUnnamed_9 = 152;
pub const LXB_CSS_VALUE_MOCCASIN: C2RustUnnamed_9 = 151;
pub const LXB_CSS_VALUE_MISTYROSE: C2RustUnnamed_9 = 150;
pub const LXB_CSS_VALUE_MINTCREAM: C2RustUnnamed_9 = 149;
pub const LXB_CSS_VALUE_MIDNIGHTBLUE: C2RustUnnamed_9 = 148;
pub const LXB_CSS_VALUE_MEDIUMVIOLETRED: C2RustUnnamed_9 = 147;
pub const LXB_CSS_VALUE_MEDIUMTURQUOISE: C2RustUnnamed_9 = 146;
pub const LXB_CSS_VALUE_MEDIUMSPRINGGREEN: C2RustUnnamed_9 = 145;
pub const LXB_CSS_VALUE_MEDIUMSLATEBLUE: C2RustUnnamed_9 = 144;
pub const LXB_CSS_VALUE_MEDIUMSEAGREEN: C2RustUnnamed_9 = 143;
pub const LXB_CSS_VALUE_MEDIUMPURPLE: C2RustUnnamed_9 = 142;
pub const LXB_CSS_VALUE_MEDIUMORCHID: C2RustUnnamed_9 = 141;
pub const LXB_CSS_VALUE_MEDIUMBLUE: C2RustUnnamed_9 = 140;
pub const LXB_CSS_VALUE_MEDIUMAQUAMARINE: C2RustUnnamed_9 = 139;
pub const LXB_CSS_VALUE_MAROON: C2RustUnnamed_9 = 138;
pub const LXB_CSS_VALUE_MAGENTA: C2RustUnnamed_9 = 137;
pub const LXB_CSS_VALUE_LINEN: C2RustUnnamed_9 = 136;
pub const LXB_CSS_VALUE_LIMEGREEN: C2RustUnnamed_9 = 135;
pub const LXB_CSS_VALUE_LIME: C2RustUnnamed_9 = 134;
pub const LXB_CSS_VALUE_LIGHTYELLOW: C2RustUnnamed_9 = 133;
pub const LXB_CSS_VALUE_LIGHTSTEELBLUE: C2RustUnnamed_9 = 132;
pub const LXB_CSS_VALUE_LIGHTSLATEGREY: C2RustUnnamed_9 = 131;
pub const LXB_CSS_VALUE_LIGHTSLATEGRAY: C2RustUnnamed_9 = 130;
pub const LXB_CSS_VALUE_LIGHTSKYBLUE: C2RustUnnamed_9 = 129;
pub const LXB_CSS_VALUE_LIGHTSEAGREEN: C2RustUnnamed_9 = 128;
pub const LXB_CSS_VALUE_LIGHTSALMON: C2RustUnnamed_9 = 127;
pub const LXB_CSS_VALUE_LIGHTPINK: C2RustUnnamed_9 = 126;
pub const LXB_CSS_VALUE_LIGHTGREY: C2RustUnnamed_9 = 125;
pub const LXB_CSS_VALUE_LIGHTGREEN: C2RustUnnamed_9 = 124;
pub const LXB_CSS_VALUE_LIGHTGRAY: C2RustUnnamed_9 = 123;
pub const LXB_CSS_VALUE_LIGHTGOLDENRODYELLOW: C2RustUnnamed_9 = 122;
pub const LXB_CSS_VALUE_LIGHTCYAN: C2RustUnnamed_9 = 121;
pub const LXB_CSS_VALUE_LIGHTCORAL: C2RustUnnamed_9 = 120;
pub const LXB_CSS_VALUE_LIGHTBLUE: C2RustUnnamed_9 = 119;
pub const LXB_CSS_VALUE_LEMONCHIFFON: C2RustUnnamed_9 = 118;
pub const LXB_CSS_VALUE_LAWNGREEN: C2RustUnnamed_9 = 117;
pub const LXB_CSS_VALUE_LAVENDERBLUSH: C2RustUnnamed_9 = 116;
pub const LXB_CSS_VALUE_LAVENDER: C2RustUnnamed_9 = 115;
pub const LXB_CSS_VALUE_KHAKI: C2RustUnnamed_9 = 114;
pub const LXB_CSS_VALUE_IVORY: C2RustUnnamed_9 = 113;
pub const LXB_CSS_VALUE_INDIGO: C2RustUnnamed_9 = 112;
pub const LXB_CSS_VALUE_INDIANRED: C2RustUnnamed_9 = 111;
pub const LXB_CSS_VALUE_HOTPINK: C2RustUnnamed_9 = 110;
pub const LXB_CSS_VALUE_HONEYDEW: C2RustUnnamed_9 = 109;
pub const LXB_CSS_VALUE_GREY: C2RustUnnamed_9 = 108;
pub const LXB_CSS_VALUE_GREENYELLOW: C2RustUnnamed_9 = 107;
pub const LXB_CSS_VALUE_GREEN: C2RustUnnamed_9 = 106;
pub const LXB_CSS_VALUE_GRAY: C2RustUnnamed_9 = 105;
pub const LXB_CSS_VALUE_GOLDENROD: C2RustUnnamed_9 = 104;
pub const LXB_CSS_VALUE_GOLD: C2RustUnnamed_9 = 103;
pub const LXB_CSS_VALUE_GHOSTWHITE: C2RustUnnamed_9 = 102;
pub const LXB_CSS_VALUE_GAINSBORO: C2RustUnnamed_9 = 101;
pub const LXB_CSS_VALUE_FUCHSIA: C2RustUnnamed_9 = 100;
pub const LXB_CSS_VALUE_FORESTGREEN: C2RustUnnamed_9 = 99;
pub const LXB_CSS_VALUE_FLORALWHITE: C2RustUnnamed_9 = 98;
pub const LXB_CSS_VALUE_FIREBRICK: C2RustUnnamed_9 = 97;
pub const LXB_CSS_VALUE_DODGERBLUE: C2RustUnnamed_9 = 96;
pub const LXB_CSS_VALUE_DIMGREY: C2RustUnnamed_9 = 95;
pub const LXB_CSS_VALUE_DIMGRAY: C2RustUnnamed_9 = 94;
pub const LXB_CSS_VALUE_DEEPSKYBLUE: C2RustUnnamed_9 = 93;
pub const LXB_CSS_VALUE_DEEPPINK: C2RustUnnamed_9 = 92;
pub const LXB_CSS_VALUE_DARKVIOLET: C2RustUnnamed_9 = 91;
pub const LXB_CSS_VALUE_DARKTURQUOISE: C2RustUnnamed_9 = 90;
pub const LXB_CSS_VALUE_DARKSLATEGREY: C2RustUnnamed_9 = 89;
pub const LXB_CSS_VALUE_DARKSLATEGRAY: C2RustUnnamed_9 = 88;
pub const LXB_CSS_VALUE_DARKSLATEBLUE: C2RustUnnamed_9 = 87;
pub const LXB_CSS_VALUE_DARKSEAGREEN: C2RustUnnamed_9 = 86;
pub const LXB_CSS_VALUE_DARKSALMON: C2RustUnnamed_9 = 85;
pub const LXB_CSS_VALUE_DARKRED: C2RustUnnamed_9 = 84;
pub const LXB_CSS_VALUE_DARKORCHID: C2RustUnnamed_9 = 83;
pub const LXB_CSS_VALUE_DARKORANGE: C2RustUnnamed_9 = 82;
pub const LXB_CSS_VALUE_DARKOLIVEGREEN: C2RustUnnamed_9 = 81;
pub const LXB_CSS_VALUE_DARKMAGENTA: C2RustUnnamed_9 = 80;
pub const LXB_CSS_VALUE_DARKKHAKI: C2RustUnnamed_9 = 79;
pub const LXB_CSS_VALUE_DARKGREY: C2RustUnnamed_9 = 78;
pub const LXB_CSS_VALUE_DARKGREEN: C2RustUnnamed_9 = 77;
pub const LXB_CSS_VALUE_DARKGRAY: C2RustUnnamed_9 = 76;
pub const LXB_CSS_VALUE_DARKGOLDENROD: C2RustUnnamed_9 = 75;
pub const LXB_CSS_VALUE_DARKCYAN: C2RustUnnamed_9 = 74;
pub const LXB_CSS_VALUE_DARKBLUE: C2RustUnnamed_9 = 73;
pub const LXB_CSS_VALUE_CYAN: C2RustUnnamed_9 = 72;
pub const LXB_CSS_VALUE_CRIMSON: C2RustUnnamed_9 = 71;
pub const LXB_CSS_VALUE_CORNSILK: C2RustUnnamed_9 = 70;
pub const LXB_CSS_VALUE_CORNFLOWERBLUE: C2RustUnnamed_9 = 69;
pub const LXB_CSS_VALUE_CORAL: C2RustUnnamed_9 = 68;
pub const LXB_CSS_VALUE_CHOCOLATE: C2RustUnnamed_9 = 67;
pub const LXB_CSS_VALUE_CHARTREUSE: C2RustUnnamed_9 = 66;
pub const LXB_CSS_VALUE_CADETBLUE: C2RustUnnamed_9 = 65;
pub const LXB_CSS_VALUE_BURLYWOOD: C2RustUnnamed_9 = 64;
pub const LXB_CSS_VALUE_BROWN: C2RustUnnamed_9 = 63;
pub const LXB_CSS_VALUE_BLUEVIOLET: C2RustUnnamed_9 = 62;
pub const LXB_CSS_VALUE_BLUE: C2RustUnnamed_9 = 61;
pub const LXB_CSS_VALUE_BLANCHEDALMOND: C2RustUnnamed_9 = 60;
pub const LXB_CSS_VALUE_BLACK: C2RustUnnamed_9 = 59;
pub const LXB_CSS_VALUE_BISQUE: C2RustUnnamed_9 = 58;
pub const LXB_CSS_VALUE_BEIGE: C2RustUnnamed_9 = 57;
pub const LXB_CSS_VALUE_AZURE: C2RustUnnamed_9 = 56;
pub const LXB_CSS_VALUE_AQUAMARINE: C2RustUnnamed_9 = 55;
pub const LXB_CSS_VALUE_AQUA: C2RustUnnamed_9 = 54;
pub const LXB_CSS_VALUE_ANTIQUEWHITE: C2RustUnnamed_9 = 53;
pub const LXB_CSS_VALUE_ALICEBLUE: C2RustUnnamed_9 = 52;
pub const LXB_CSS_VALUE_HEX: C2RustUnnamed_9 = 51;
pub const LXB_CSS_VALUE_TRANSPARENT: C2RustUnnamed_9 = 50;
pub const LXB_CSS_VALUE_CURRENTCOLOR: C2RustUnnamed_9 = 49;
pub const LXB_CSS_VALUE_RIGHT: C2RustUnnamed_9 = 48;
pub const LXB_CSS_VALUE_LEFT: C2RustUnnamed_9 = 47;
pub const LXB_CSS_VALUE_BLOCK_END: C2RustUnnamed_9 = 46;
pub const LXB_CSS_VALUE_BLOCK_START: C2RustUnnamed_9 = 45;
pub const LXB_CSS_VALUE_INLINE_END: C2RustUnnamed_9 = 44;
pub const LXB_CSS_VALUE_INLINE_START: C2RustUnnamed_9 = 43;
pub const LXB_CSS_VALUE_BORDER_BOX: C2RustUnnamed_9 = 42;
pub const LXB_CSS_VALUE_CONTENT_BOX: C2RustUnnamed_9 = 41;
pub const LXB_CSS_VALUE_OUTSET: C2RustUnnamed_9 = 40;
pub const LXB_CSS_VALUE_INSET: C2RustUnnamed_9 = 39;
pub const LXB_CSS_VALUE_RIDGE: C2RustUnnamed_9 = 38;
pub const LXB_CSS_VALUE_GROOVE: C2RustUnnamed_9 = 37;
pub const LXB_CSS_VALUE_DOUBLE: C2RustUnnamed_9 = 36;
pub const LXB_CSS_VALUE_SOLID: C2RustUnnamed_9 = 35;
pub const LXB_CSS_VALUE_DASHED: C2RustUnnamed_9 = 34;
pub const LXB_CSS_VALUE_DOTTED: C2RustUnnamed_9 = 33;
pub const LXB_CSS_VALUE_HIDDEN: C2RustUnnamed_9 = 32;
pub const LXB_CSS_VALUE_NONE: C2RustUnnamed_9 = 31;
pub const LXB_CSS_VALUE_THICK: C2RustUnnamed_9 = 30;
pub const LXB_CSS_VALUE_MEDIUM: C2RustUnnamed_9 = 29;
pub const LXB_CSS_VALUE_THIN: C2RustUnnamed_9 = 28;
pub const LXB_CSS_VALUE_LAST: C2RustUnnamed_9 = 27;
pub const LXB_CSS_VALUE_FIRST: C2RustUnnamed_9 = 26;
pub const LXB_CSS_VALUE_BOTTOM: C2RustUnnamed_9 = 25;
pub const LXB_CSS_VALUE_TOP: C2RustUnnamed_9 = 24;
pub const LXB_CSS_VALUE_SUPER: C2RustUnnamed_9 = 23;
pub const LXB_CSS_VALUE_SUB: C2RustUnnamed_9 = 22;
pub const LXB_CSS_VALUE__PERCENTAGE: C2RustUnnamed_9 = 21;
pub const LXB_CSS_VALUE__LENGTH: C2RustUnnamed_9 = 20;
pub const LXB_CSS_VALUE_TEXT_TOP: C2RustUnnamed_9 = 19;
pub const LXB_CSS_VALUE_MATHEMATICAL: C2RustUnnamed_9 = 18;
pub const LXB_CSS_VALUE_CENTRAL: C2RustUnnamed_9 = 17;
pub const LXB_CSS_VALUE_MIDDLE: C2RustUnnamed_9 = 16;
pub const LXB_CSS_VALUE_IDEOGRAPHIC: C2RustUnnamed_9 = 15;
pub const LXB_CSS_VALUE_ALPHABETIC: C2RustUnnamed_9 = 14;
pub const LXB_CSS_VALUE_TEXT_BOTTOM: C2RustUnnamed_9 = 13;
pub const LXB_CSS_VALUE_AUTO: C2RustUnnamed_9 = 12;
pub const LXB_CSS_VALUE_BASELINE: C2RustUnnamed_9 = 11;
pub const LXB_CSS_VALUE_STRETCH: C2RustUnnamed_9 = 10;
pub const LXB_CSS_VALUE_SPACE_AROUND: C2RustUnnamed_9 = 9;
pub const LXB_CSS_VALUE_SPACE_BETWEEN: C2RustUnnamed_9 = 8;
pub const LXB_CSS_VALUE_CENTER: C2RustUnnamed_9 = 7;
pub const LXB_CSS_VALUE_FLEX_END: C2RustUnnamed_9 = 6;
pub const LXB_CSS_VALUE_FLEX_START: C2RustUnnamed_9 = 5;
pub const LXB_CSS_VALUE_REVERT: C2RustUnnamed_9 = 4;
pub const LXB_CSS_VALUE_UNSET: C2RustUnnamed_9 = 3;
pub const LXB_CSS_VALUE_INHERIT: C2RustUnnamed_9 = 2;
pub const LXB_CSS_VALUE_INITIAL: C2RustUnnamed_9 = 1;
pub const LXB_CSS_VALUE__UNDEF: C2RustUnnamed_9 = 0;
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
pub const LXB_CSS_PROPERTY__UNDEF: C2RustUnnamed_10 = 0;
pub type C2RustUnnamed_11 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_CONTENT_STRETCH: C2RustUnnamed_11 = 10;
pub const LXB_CSS_ALIGN_CONTENT_SPACE_AROUND: C2RustUnnamed_11 = 9;
pub const LXB_CSS_ALIGN_CONTENT_SPACE_BETWEEN: C2RustUnnamed_11 = 8;
pub const LXB_CSS_ALIGN_CONTENT_CENTER: C2RustUnnamed_11 = 7;
pub const LXB_CSS_ALIGN_CONTENT_FLEX_END: C2RustUnnamed_11 = 6;
pub const LXB_CSS_ALIGN_CONTENT_FLEX_START: C2RustUnnamed_11 = 5;
pub type C2RustUnnamed_12 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_ITEMS_STRETCH: C2RustUnnamed_12 = 10;
pub const LXB_CSS_ALIGN_ITEMS_BASELINE: C2RustUnnamed_12 = 11;
pub const LXB_CSS_ALIGN_ITEMS_CENTER: C2RustUnnamed_12 = 7;
pub const LXB_CSS_ALIGN_ITEMS_FLEX_END: C2RustUnnamed_12 = 6;
pub const LXB_CSS_ALIGN_ITEMS_FLEX_START: C2RustUnnamed_12 = 5;
pub type C2RustUnnamed_13 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_SELF_STRETCH: C2RustUnnamed_13 = 10;
pub const LXB_CSS_ALIGN_SELF_BASELINE: C2RustUnnamed_13 = 11;
pub const LXB_CSS_ALIGN_SELF_CENTER: C2RustUnnamed_13 = 7;
pub const LXB_CSS_ALIGN_SELF_FLEX_END: C2RustUnnamed_13 = 6;
pub const LXB_CSS_ALIGN_SELF_FLEX_START: C2RustUnnamed_13 = 5;
pub const LXB_CSS_ALIGN_SELF_AUTO: C2RustUnnamed_13 = 12;
pub type C2RustUnnamed_14 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGNMENT_BASELINE_TEXT_TOP: C2RustUnnamed_14 = 19;
pub const LXB_CSS_ALIGNMENT_BASELINE_MATHEMATICAL: C2RustUnnamed_14 = 18;
pub const LXB_CSS_ALIGNMENT_BASELINE_CENTRAL: C2RustUnnamed_14 = 17;
pub const LXB_CSS_ALIGNMENT_BASELINE_MIDDLE: C2RustUnnamed_14 = 16;
pub const LXB_CSS_ALIGNMENT_BASELINE_IDEOGRAPHIC: C2RustUnnamed_14 = 15;
pub const LXB_CSS_ALIGNMENT_BASELINE_ALPHABETIC: C2RustUnnamed_14 = 14;
pub const LXB_CSS_ALIGNMENT_BASELINE_TEXT_BOTTOM: C2RustUnnamed_14 = 13;
pub const LXB_CSS_ALIGNMENT_BASELINE_BASELINE: C2RustUnnamed_14 = 11;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const LXB_CSS_BASELINE_SHIFT_BOTTOM: C2RustUnnamed_15 = 25;
pub const LXB_CSS_BASELINE_SHIFT_CENTER: C2RustUnnamed_15 = 7;
pub const LXB_CSS_BASELINE_SHIFT_TOP: C2RustUnnamed_15 = 24;
pub const LXB_CSS_BASELINE_SHIFT_SUPER: C2RustUnnamed_15 = 23;
pub const LXB_CSS_BASELINE_SHIFT_SUB: C2RustUnnamed_15 = 22;
pub const LXB_CSS_BASELINE_SHIFT__PERCENTAGE: C2RustUnnamed_15 = 21;
pub const LXB_CSS_BASELINE_SHIFT__LENGTH: C2RustUnnamed_15 = 20;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const LXB_CSS_BASELINE_SOURCE_LAST: C2RustUnnamed_16 = 27;
pub const LXB_CSS_BASELINE_SOURCE_FIRST: C2RustUnnamed_16 = 26;
pub const LXB_CSS_BASELINE_SOURCE_AUTO: C2RustUnnamed_16 = 12;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const LXB_CSS_CLEAR_NONE: C2RustUnnamed_17 = 31;
pub const LXB_CSS_CLEAR_BOTTOM: C2RustUnnamed_17 = 25;
pub const LXB_CSS_CLEAR_TOP: C2RustUnnamed_17 = 24;
pub const LXB_CSS_CLEAR_RIGHT: C2RustUnnamed_17 = 48;
pub const LXB_CSS_CLEAR_LEFT: C2RustUnnamed_17 = 47;
pub const LXB_CSS_CLEAR_BLOCK_END: C2RustUnnamed_17 = 46;
pub const LXB_CSS_CLEAR_BLOCK_START: C2RustUnnamed_17 = 45;
pub const LXB_CSS_CLEAR_INLINE_END: C2RustUnnamed_17 = 44;
pub const LXB_CSS_CLEAR_INLINE_START: C2RustUnnamed_17 = 43;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const LXB_CSS_COLOR_COLOR: C2RustUnnamed_18 = 228;
pub const LXB_CSS_COLOR_OKLCH: C2RustUnnamed_18 = 227;
pub const LXB_CSS_COLOR_OKLAB: C2RustUnnamed_18 = 226;
pub const LXB_CSS_COLOR_LCH: C2RustUnnamed_18 = 225;
pub const LXB_CSS_COLOR_LAB: C2RustUnnamed_18 = 224;
pub const LXB_CSS_COLOR_HWB: C2RustUnnamed_18 = 223;
pub const LXB_CSS_COLOR_HSLA: C2RustUnnamed_18 = 222;
pub const LXB_CSS_COLOR_HSL: C2RustUnnamed_18 = 221;
pub const LXB_CSS_COLOR_RGBA: C2RustUnnamed_18 = 220;
pub const LXB_CSS_COLOR_RGB: C2RustUnnamed_18 = 219;
pub const LXB_CSS_COLOR_ACCENTCOLORTEXT: C2RustUnnamed_18 = 218;
pub const LXB_CSS_COLOR_ACCENTCOLOR: C2RustUnnamed_18 = 217;
pub const LXB_CSS_COLOR_GRAYTEXT: C2RustUnnamed_18 = 216;
pub const LXB_CSS_COLOR_MARKTEXT: C2RustUnnamed_18 = 215;
pub const LXB_CSS_COLOR_MARK: C2RustUnnamed_18 = 214;
pub const LXB_CSS_COLOR_SELECTEDITEMTEXT: C2RustUnnamed_18 = 213;
pub const LXB_CSS_COLOR_SELECTEDITEM: C2RustUnnamed_18 = 212;
pub const LXB_CSS_COLOR_HIGHLIGHTTEXT: C2RustUnnamed_18 = 211;
pub const LXB_CSS_COLOR_HIGHLIGHT: C2RustUnnamed_18 = 210;
pub const LXB_CSS_COLOR_FIELDTEXT: C2RustUnnamed_18 = 209;
pub const LXB_CSS_COLOR_FIELD: C2RustUnnamed_18 = 208;
pub const LXB_CSS_COLOR_BUTTONBORDER: C2RustUnnamed_18 = 207;
pub const LXB_CSS_COLOR_BUTTONTEXT: C2RustUnnamed_18 = 206;
pub const LXB_CSS_COLOR_BUTTONFACE: C2RustUnnamed_18 = 205;
pub const LXB_CSS_COLOR_ACTIVETEXT: C2RustUnnamed_18 = 204;
pub const LXB_CSS_COLOR_VISITEDTEXT: C2RustUnnamed_18 = 203;
pub const LXB_CSS_COLOR_LINKTEXT: C2RustUnnamed_18 = 202;
pub const LXB_CSS_COLOR_CANVASTEXT: C2RustUnnamed_18 = 201;
pub const LXB_CSS_COLOR_CANVAS: C2RustUnnamed_18 = 200;
pub const LXB_CSS_COLOR_YELLOWGREEN: C2RustUnnamed_18 = 199;
pub const LXB_CSS_COLOR_YELLOW: C2RustUnnamed_18 = 198;
pub const LXB_CSS_COLOR_WHITESMOKE: C2RustUnnamed_18 = 197;
pub const LXB_CSS_COLOR_WHITE: C2RustUnnamed_18 = 196;
pub const LXB_CSS_COLOR_WHEAT: C2RustUnnamed_18 = 195;
pub const LXB_CSS_COLOR_VIOLET: C2RustUnnamed_18 = 194;
pub const LXB_CSS_COLOR_TURQUOISE: C2RustUnnamed_18 = 193;
pub const LXB_CSS_COLOR_TOMATO: C2RustUnnamed_18 = 192;
pub const LXB_CSS_COLOR_THISTLE: C2RustUnnamed_18 = 191;
pub const LXB_CSS_COLOR_TEAL: C2RustUnnamed_18 = 190;
pub const LXB_CSS_COLOR_TAN: C2RustUnnamed_18 = 189;
pub const LXB_CSS_COLOR_STEELBLUE: C2RustUnnamed_18 = 188;
pub const LXB_CSS_COLOR_SPRINGGREEN: C2RustUnnamed_18 = 187;
pub const LXB_CSS_COLOR_SNOW: C2RustUnnamed_18 = 186;
pub const LXB_CSS_COLOR_SLATEGREY: C2RustUnnamed_18 = 185;
pub const LXB_CSS_COLOR_SLATEGRAY: C2RustUnnamed_18 = 184;
pub const LXB_CSS_COLOR_SLATEBLUE: C2RustUnnamed_18 = 183;
pub const LXB_CSS_COLOR_SKYBLUE: C2RustUnnamed_18 = 182;
pub const LXB_CSS_COLOR_SILVER: C2RustUnnamed_18 = 181;
pub const LXB_CSS_COLOR_SIENNA: C2RustUnnamed_18 = 180;
pub const LXB_CSS_COLOR_SEASHELL: C2RustUnnamed_18 = 179;
pub const LXB_CSS_COLOR_SEAGREEN: C2RustUnnamed_18 = 178;
pub const LXB_CSS_COLOR_SANDYBROWN: C2RustUnnamed_18 = 177;
pub const LXB_CSS_COLOR_SALMON: C2RustUnnamed_18 = 176;
pub const LXB_CSS_COLOR_SADDLEBROWN: C2RustUnnamed_18 = 175;
pub const LXB_CSS_COLOR_ROYALBLUE: C2RustUnnamed_18 = 174;
pub const LXB_CSS_COLOR_ROSYBROWN: C2RustUnnamed_18 = 173;
pub const LXB_CSS_COLOR_RED: C2RustUnnamed_18 = 172;
pub const LXB_CSS_COLOR_REBECCAPURPLE: C2RustUnnamed_18 = 171;
pub const LXB_CSS_COLOR_PURPLE: C2RustUnnamed_18 = 170;
pub const LXB_CSS_COLOR_POWDERBLUE: C2RustUnnamed_18 = 169;
pub const LXB_CSS_COLOR_PLUM: C2RustUnnamed_18 = 168;
pub const LXB_CSS_COLOR_PINK: C2RustUnnamed_18 = 167;
pub const LXB_CSS_COLOR_PERU: C2RustUnnamed_18 = 166;
pub const LXB_CSS_COLOR_PEACHPUFF: C2RustUnnamed_18 = 165;
pub const LXB_CSS_COLOR_PAPAYAWHIP: C2RustUnnamed_18 = 164;
pub const LXB_CSS_COLOR_PALEVIOLETRED: C2RustUnnamed_18 = 163;
pub const LXB_CSS_COLOR_PALETURQUOISE: C2RustUnnamed_18 = 162;
pub const LXB_CSS_COLOR_PALEGREEN: C2RustUnnamed_18 = 161;
pub const LXB_CSS_COLOR_PALEGOLDENROD: C2RustUnnamed_18 = 160;
pub const LXB_CSS_COLOR_ORCHID: C2RustUnnamed_18 = 159;
pub const LXB_CSS_COLOR_ORANGERED: C2RustUnnamed_18 = 158;
pub const LXB_CSS_COLOR_ORANGE: C2RustUnnamed_18 = 157;
pub const LXB_CSS_COLOR_OLIVEDRAB: C2RustUnnamed_18 = 156;
pub const LXB_CSS_COLOR_OLIVE: C2RustUnnamed_18 = 155;
pub const LXB_CSS_COLOR_OLDLACE: C2RustUnnamed_18 = 154;
pub const LXB_CSS_COLOR_NAVY: C2RustUnnamed_18 = 153;
pub const LXB_CSS_COLOR_NAVAJOWHITE: C2RustUnnamed_18 = 152;
pub const LXB_CSS_COLOR_MOCCASIN: C2RustUnnamed_18 = 151;
pub const LXB_CSS_COLOR_MISTYROSE: C2RustUnnamed_18 = 150;
pub const LXB_CSS_COLOR_MINTCREAM: C2RustUnnamed_18 = 149;
pub const LXB_CSS_COLOR_MIDNIGHTBLUE: C2RustUnnamed_18 = 148;
pub const LXB_CSS_COLOR_MEDIUMVIOLETRED: C2RustUnnamed_18 = 147;
pub const LXB_CSS_COLOR_MEDIUMTURQUOISE: C2RustUnnamed_18 = 146;
pub const LXB_CSS_COLOR_MEDIUMSPRINGGREEN: C2RustUnnamed_18 = 145;
pub const LXB_CSS_COLOR_MEDIUMSLATEBLUE: C2RustUnnamed_18 = 144;
pub const LXB_CSS_COLOR_MEDIUMSEAGREEN: C2RustUnnamed_18 = 143;
pub const LXB_CSS_COLOR_MEDIUMPURPLE: C2RustUnnamed_18 = 142;
pub const LXB_CSS_COLOR_MEDIUMORCHID: C2RustUnnamed_18 = 141;
pub const LXB_CSS_COLOR_MEDIUMBLUE: C2RustUnnamed_18 = 140;
pub const LXB_CSS_COLOR_MEDIUMAQUAMARINE: C2RustUnnamed_18 = 139;
pub const LXB_CSS_COLOR_MAROON: C2RustUnnamed_18 = 138;
pub const LXB_CSS_COLOR_MAGENTA: C2RustUnnamed_18 = 137;
pub const LXB_CSS_COLOR_LINEN: C2RustUnnamed_18 = 136;
pub const LXB_CSS_COLOR_LIMEGREEN: C2RustUnnamed_18 = 135;
pub const LXB_CSS_COLOR_LIME: C2RustUnnamed_18 = 134;
pub const LXB_CSS_COLOR_LIGHTYELLOW: C2RustUnnamed_18 = 133;
pub const LXB_CSS_COLOR_LIGHTSTEELBLUE: C2RustUnnamed_18 = 132;
pub const LXB_CSS_COLOR_LIGHTSLATEGREY: C2RustUnnamed_18 = 131;
pub const LXB_CSS_COLOR_LIGHTSLATEGRAY: C2RustUnnamed_18 = 130;
pub const LXB_CSS_COLOR_LIGHTSKYBLUE: C2RustUnnamed_18 = 129;
pub const LXB_CSS_COLOR_LIGHTSEAGREEN: C2RustUnnamed_18 = 128;
pub const LXB_CSS_COLOR_LIGHTSALMON: C2RustUnnamed_18 = 127;
pub const LXB_CSS_COLOR_LIGHTPINK: C2RustUnnamed_18 = 126;
pub const LXB_CSS_COLOR_LIGHTGREY: C2RustUnnamed_18 = 125;
pub const LXB_CSS_COLOR_LIGHTGREEN: C2RustUnnamed_18 = 124;
pub const LXB_CSS_COLOR_LIGHTGRAY: C2RustUnnamed_18 = 123;
pub const LXB_CSS_COLOR_LIGHTGOLDENRODYELLOW: C2RustUnnamed_18 = 122;
pub const LXB_CSS_COLOR_LIGHTCYAN: C2RustUnnamed_18 = 121;
pub const LXB_CSS_COLOR_LIGHTCORAL: C2RustUnnamed_18 = 120;
pub const LXB_CSS_COLOR_LIGHTBLUE: C2RustUnnamed_18 = 119;
pub const LXB_CSS_COLOR_LEMONCHIFFON: C2RustUnnamed_18 = 118;
pub const LXB_CSS_COLOR_LAWNGREEN: C2RustUnnamed_18 = 117;
pub const LXB_CSS_COLOR_LAVENDERBLUSH: C2RustUnnamed_18 = 116;
pub const LXB_CSS_COLOR_LAVENDER: C2RustUnnamed_18 = 115;
pub const LXB_CSS_COLOR_KHAKI: C2RustUnnamed_18 = 114;
pub const LXB_CSS_COLOR_IVORY: C2RustUnnamed_18 = 113;
pub const LXB_CSS_COLOR_INDIGO: C2RustUnnamed_18 = 112;
pub const LXB_CSS_COLOR_INDIANRED: C2RustUnnamed_18 = 111;
pub const LXB_CSS_COLOR_HOTPINK: C2RustUnnamed_18 = 110;
pub const LXB_CSS_COLOR_HONEYDEW: C2RustUnnamed_18 = 109;
pub const LXB_CSS_COLOR_GREY: C2RustUnnamed_18 = 108;
pub const LXB_CSS_COLOR_GREENYELLOW: C2RustUnnamed_18 = 107;
pub const LXB_CSS_COLOR_GREEN: C2RustUnnamed_18 = 106;
pub const LXB_CSS_COLOR_GRAY: C2RustUnnamed_18 = 105;
pub const LXB_CSS_COLOR_GOLDENROD: C2RustUnnamed_18 = 104;
pub const LXB_CSS_COLOR_GOLD: C2RustUnnamed_18 = 103;
pub const LXB_CSS_COLOR_GHOSTWHITE: C2RustUnnamed_18 = 102;
pub const LXB_CSS_COLOR_GAINSBORO: C2RustUnnamed_18 = 101;
pub const LXB_CSS_COLOR_FUCHSIA: C2RustUnnamed_18 = 100;
pub const LXB_CSS_COLOR_FORESTGREEN: C2RustUnnamed_18 = 99;
pub const LXB_CSS_COLOR_FLORALWHITE: C2RustUnnamed_18 = 98;
pub const LXB_CSS_COLOR_FIREBRICK: C2RustUnnamed_18 = 97;
pub const LXB_CSS_COLOR_DODGERBLUE: C2RustUnnamed_18 = 96;
pub const LXB_CSS_COLOR_DIMGREY: C2RustUnnamed_18 = 95;
pub const LXB_CSS_COLOR_DIMGRAY: C2RustUnnamed_18 = 94;
pub const LXB_CSS_COLOR_DEEPSKYBLUE: C2RustUnnamed_18 = 93;
pub const LXB_CSS_COLOR_DEEPPINK: C2RustUnnamed_18 = 92;
pub const LXB_CSS_COLOR_DARKVIOLET: C2RustUnnamed_18 = 91;
pub const LXB_CSS_COLOR_DARKTURQUOISE: C2RustUnnamed_18 = 90;
pub const LXB_CSS_COLOR_DARKSLATEGREY: C2RustUnnamed_18 = 89;
pub const LXB_CSS_COLOR_DARKSLATEGRAY: C2RustUnnamed_18 = 88;
pub const LXB_CSS_COLOR_DARKSLATEBLUE: C2RustUnnamed_18 = 87;
pub const LXB_CSS_COLOR_DARKSEAGREEN: C2RustUnnamed_18 = 86;
pub const LXB_CSS_COLOR_DARKSALMON: C2RustUnnamed_18 = 85;
pub const LXB_CSS_COLOR_DARKRED: C2RustUnnamed_18 = 84;
pub const LXB_CSS_COLOR_DARKORCHID: C2RustUnnamed_18 = 83;
pub const LXB_CSS_COLOR_DARKORANGE: C2RustUnnamed_18 = 82;
pub const LXB_CSS_COLOR_DARKOLIVEGREEN: C2RustUnnamed_18 = 81;
pub const LXB_CSS_COLOR_DARKMAGENTA: C2RustUnnamed_18 = 80;
pub const LXB_CSS_COLOR_DARKKHAKI: C2RustUnnamed_18 = 79;
pub const LXB_CSS_COLOR_DARKGREY: C2RustUnnamed_18 = 78;
pub const LXB_CSS_COLOR_DARKGREEN: C2RustUnnamed_18 = 77;
pub const LXB_CSS_COLOR_DARKGRAY: C2RustUnnamed_18 = 76;
pub const LXB_CSS_COLOR_DARKGOLDENROD: C2RustUnnamed_18 = 75;
pub const LXB_CSS_COLOR_DARKCYAN: C2RustUnnamed_18 = 74;
pub const LXB_CSS_COLOR_DARKBLUE: C2RustUnnamed_18 = 73;
pub const LXB_CSS_COLOR_CYAN: C2RustUnnamed_18 = 72;
pub const LXB_CSS_COLOR_CRIMSON: C2RustUnnamed_18 = 71;
pub const LXB_CSS_COLOR_CORNSILK: C2RustUnnamed_18 = 70;
pub const LXB_CSS_COLOR_CORNFLOWERBLUE: C2RustUnnamed_18 = 69;
pub const LXB_CSS_COLOR_CORAL: C2RustUnnamed_18 = 68;
pub const LXB_CSS_COLOR_CHOCOLATE: C2RustUnnamed_18 = 67;
pub const LXB_CSS_COLOR_CHARTREUSE: C2RustUnnamed_18 = 66;
pub const LXB_CSS_COLOR_CADETBLUE: C2RustUnnamed_18 = 65;
pub const LXB_CSS_COLOR_BURLYWOOD: C2RustUnnamed_18 = 64;
pub const LXB_CSS_COLOR_BROWN: C2RustUnnamed_18 = 63;
pub const LXB_CSS_COLOR_BLUEVIOLET: C2RustUnnamed_18 = 62;
pub const LXB_CSS_COLOR_BLUE: C2RustUnnamed_18 = 61;
pub const LXB_CSS_COLOR_BLANCHEDALMOND: C2RustUnnamed_18 = 60;
pub const LXB_CSS_COLOR_BLACK: C2RustUnnamed_18 = 59;
pub const LXB_CSS_COLOR_BISQUE: C2RustUnnamed_18 = 58;
pub const LXB_CSS_COLOR_BEIGE: C2RustUnnamed_18 = 57;
pub const LXB_CSS_COLOR_AZURE: C2RustUnnamed_18 = 56;
pub const LXB_CSS_COLOR_AQUAMARINE: C2RustUnnamed_18 = 55;
pub const LXB_CSS_COLOR_AQUA: C2RustUnnamed_18 = 54;
pub const LXB_CSS_COLOR_ANTIQUEWHITE: C2RustUnnamed_18 = 53;
pub const LXB_CSS_COLOR_ALICEBLUE: C2RustUnnamed_18 = 52;
pub const LXB_CSS_COLOR_HEX: C2RustUnnamed_18 = 51;
pub const LXB_CSS_COLOR_TRANSPARENT: C2RustUnnamed_18 = 50;
pub const LXB_CSS_COLOR_CURRENTCOLOR: C2RustUnnamed_18 = 49;
pub type lxb_css_color_type_t = ::core::ffi::c_uint;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const LXB_CSS_DIRECTION_RTL: C2RustUnnamed_19 = 230;
pub const LXB_CSS_DIRECTION_LTR: C2RustUnnamed_19 = 229;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const LXB_CSS_DISPLAY_INLINE_GRID: C2RustUnnamed_20 = 257;
pub const LXB_CSS_DISPLAY_INLINE_FLEX: C2RustUnnamed_20 = 256;
pub const LXB_CSS_DISPLAY_INLINE_TABLE: C2RustUnnamed_20 = 255;
pub const LXB_CSS_DISPLAY_INLINE_BLOCK: C2RustUnnamed_20 = 254;
pub const LXB_CSS_DISPLAY_NONE: C2RustUnnamed_20 = 31;
pub const LXB_CSS_DISPLAY_CONTENTS: C2RustUnnamed_20 = 253;
pub const LXB_CSS_DISPLAY_RUBY_TEXT_CONTAINER: C2RustUnnamed_20 = 252;
pub const LXB_CSS_DISPLAY_RUBY_BASE_CONTAINER: C2RustUnnamed_20 = 251;
pub const LXB_CSS_DISPLAY_RUBY_TEXT: C2RustUnnamed_20 = 250;
pub const LXB_CSS_DISPLAY_RUBY_BASE: C2RustUnnamed_20 = 249;
pub const LXB_CSS_DISPLAY_TABLE_CAPTION: C2RustUnnamed_20 = 248;
pub const LXB_CSS_DISPLAY_TABLE_COLUMN: C2RustUnnamed_20 = 247;
pub const LXB_CSS_DISPLAY_TABLE_COLUMN_GROUP: C2RustUnnamed_20 = 246;
pub const LXB_CSS_DISPLAY_TABLE_CELL: C2RustUnnamed_20 = 245;
pub const LXB_CSS_DISPLAY_TABLE_ROW: C2RustUnnamed_20 = 244;
pub const LXB_CSS_DISPLAY_TABLE_FOOTER_GROUP: C2RustUnnamed_20 = 243;
pub const LXB_CSS_DISPLAY_TABLE_HEADER_GROUP: C2RustUnnamed_20 = 242;
pub const LXB_CSS_DISPLAY_TABLE_ROW_GROUP: C2RustUnnamed_20 = 241;
pub const LXB_CSS_DISPLAY_LIST_ITEM: C2RustUnnamed_20 = 240;
pub const LXB_CSS_DISPLAY_RUBY: C2RustUnnamed_20 = 239;
pub const LXB_CSS_DISPLAY_GRID: C2RustUnnamed_20 = 238;
pub const LXB_CSS_DISPLAY_FLEX: C2RustUnnamed_20 = 237;
pub const LXB_CSS_DISPLAY_TABLE: C2RustUnnamed_20 = 236;
pub const LXB_CSS_DISPLAY_FLOW_ROOT: C2RustUnnamed_20 = 235;
pub const LXB_CSS_DISPLAY_FLOW: C2RustUnnamed_20 = 234;
pub const LXB_CSS_DISPLAY_RUN_IN: C2RustUnnamed_20 = 233;
pub const LXB_CSS_DISPLAY_INLINE: C2RustUnnamed_20 = 232;
pub const LXB_CSS_DISPLAY_BLOCK: C2RustUnnamed_20 = 231;
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const LXB_CSS_DOMINANT_BASELINE_TEXT_TOP: C2RustUnnamed_21 = 19;
pub const LXB_CSS_DOMINANT_BASELINE_HANGING: C2RustUnnamed_21 = 258;
pub const LXB_CSS_DOMINANT_BASELINE_MATHEMATICAL: C2RustUnnamed_21 = 18;
pub const LXB_CSS_DOMINANT_BASELINE_CENTRAL: C2RustUnnamed_21 = 17;
pub const LXB_CSS_DOMINANT_BASELINE_MIDDLE: C2RustUnnamed_21 = 16;
pub const LXB_CSS_DOMINANT_BASELINE_IDEOGRAPHIC: C2RustUnnamed_21 = 15;
pub const LXB_CSS_DOMINANT_BASELINE_ALPHABETIC: C2RustUnnamed_21 = 14;
pub const LXB_CSS_DOMINANT_BASELINE_TEXT_BOTTOM: C2RustUnnamed_21 = 13;
pub const LXB_CSS_DOMINANT_BASELINE_AUTO: C2RustUnnamed_21 = 12;
pub type C2RustUnnamed_22 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_NONE: C2RustUnnamed_22 = 31;
pub type C2RustUnnamed_23 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_BASIS_CONTENT: C2RustUnnamed_23 = 259;
pub type C2RustUnnamed_24 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_DIRECTION_COLUMN_REVERSE: C2RustUnnamed_24 = 263;
pub const LXB_CSS_FLEX_DIRECTION_COLUMN: C2RustUnnamed_24 = 262;
pub const LXB_CSS_FLEX_DIRECTION_ROW_REVERSE: C2RustUnnamed_24 = 261;
pub const LXB_CSS_FLEX_DIRECTION_ROW: C2RustUnnamed_24 = 260;
pub type C2RustUnnamed_25 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_GROW__NUMBER: C2RustUnnamed_25 = 264;
pub type C2RustUnnamed_26 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_SHRINK__NUMBER: C2RustUnnamed_26 = 264;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_WRAP_WRAP_REVERSE: C2RustUnnamed_27 = 267;
pub const LXB_CSS_FLEX_WRAP_WRAP: C2RustUnnamed_27 = 266;
pub const LXB_CSS_FLEX_WRAP_NOWRAP: C2RustUnnamed_27 = 265;
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_NONE: C2RustUnnamed_28 = 31;
pub const LXB_CSS_FLOAT_BOTTOM: C2RustUnnamed_28 = 25;
pub const LXB_CSS_FLOAT_TOP: C2RustUnnamed_28 = 24;
pub const LXB_CSS_FLOAT_RIGHT: C2RustUnnamed_28 = 48;
pub const LXB_CSS_FLOAT_LEFT: C2RustUnnamed_28 = 47;
pub const LXB_CSS_FLOAT_SNAP_INLINE: C2RustUnnamed_28 = 272;
pub const LXB_CSS_FLOAT_NEAR: C2RustUnnamed_28 = 271;
pub const LXB_CSS_FLOAT_END: C2RustUnnamed_28 = 270;
pub const LXB_CSS_FLOAT_START: C2RustUnnamed_28 = 269;
pub const LXB_CSS_FLOAT_SNAP_BLOCK: C2RustUnnamed_28 = 268;
pub const LXB_CSS_FLOAT_INLINE_END: C2RustUnnamed_28 = 44;
pub const LXB_CSS_FLOAT_INLINE_START: C2RustUnnamed_28 = 43;
pub const LXB_CSS_FLOAT_BLOCK_END: C2RustUnnamed_28 = 46;
pub const LXB_CSS_FLOAT_BLOCK_START: C2RustUnnamed_28 = 45;
pub type C2RustUnnamed_29 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_DEFER_NONE: C2RustUnnamed_29 = 31;
pub const LXB_CSS_FLOAT_DEFER_LAST: C2RustUnnamed_29 = 27;
pub const LXB_CSS_FLOAT_DEFER__INTEGER: C2RustUnnamed_29 = 273;
pub type C2RustUnnamed_30 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_REFERENCE_PAGE: C2RustUnnamed_30 = 275;
pub const LXB_CSS_FLOAT_REFERENCE_REGION: C2RustUnnamed_30 = 274;
pub const LXB_CSS_FLOAT_REFERENCE_COLUMN: C2RustUnnamed_30 = 262;
pub const LXB_CSS_FLOAT_REFERENCE_INLINE: C2RustUnnamed_30 = 232;
pub type C2RustUnnamed_31 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_SIZE__LENGTH: C2RustUnnamed_31 = 20;
pub const LXB_CSS_FONT_SIZE_MATH: C2RustUnnamed_31 = 283;
pub const LXB_CSS_FONT_SIZE_SMALLER: C2RustUnnamed_31 = 297;
pub const LXB_CSS_FONT_SIZE_LARGER: C2RustUnnamed_31 = 296;
pub const LXB_CSS_FONT_SIZE_XXX_LARGE: C2RustUnnamed_31 = 295;
pub const LXB_CSS_FONT_SIZE_XX_LARGE: C2RustUnnamed_31 = 294;
pub const LXB_CSS_FONT_SIZE_X_LARGE: C2RustUnnamed_31 = 293;
pub const LXB_CSS_FONT_SIZE_LARGE: C2RustUnnamed_31 = 292;
pub const LXB_CSS_FONT_SIZE_MEDIUM: C2RustUnnamed_31 = 29;
pub const LXB_CSS_FONT_SIZE_SMALL: C2RustUnnamed_31 = 291;
pub const LXB_CSS_FONT_SIZE_X_SMALL: C2RustUnnamed_31 = 290;
pub const LXB_CSS_FONT_SIZE_XX_SMALL: C2RustUnnamed_31 = 289;
pub type C2RustUnnamed_32 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_STRETCH_ULTRA_EXPANDED: C2RustUnnamed_32 = 306;
pub const LXB_CSS_FONT_STRETCH_EXTRA_EXPANDED: C2RustUnnamed_32 = 305;
pub const LXB_CSS_FONT_STRETCH_EXPANDED: C2RustUnnamed_32 = 304;
pub const LXB_CSS_FONT_STRETCH_SEMI_EXPANDED: C2RustUnnamed_32 = 303;
pub const LXB_CSS_FONT_STRETCH_SEMI_CONDENSED: C2RustUnnamed_32 = 302;
pub const LXB_CSS_FONT_STRETCH_CONDENSED: C2RustUnnamed_32 = 301;
pub const LXB_CSS_FONT_STRETCH_EXTRA_CONDENSED: C2RustUnnamed_32 = 300;
pub const LXB_CSS_FONT_STRETCH_ULTRA_CONDENSED: C2RustUnnamed_32 = 299;
pub const LXB_CSS_FONT_STRETCH__PERCENTAGE: C2RustUnnamed_32 = 21;
pub const LXB_CSS_FONT_STRETCH_NORMAL: C2RustUnnamed_32 = 298;
pub type C2RustUnnamed_33 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_STYLE_OBLIQUE: C2RustUnnamed_33 = 308;
pub const LXB_CSS_FONT_STYLE_ITALIC: C2RustUnnamed_33 = 307;
pub const LXB_CSS_FONT_STYLE_NORMAL: C2RustUnnamed_33 = 298;
pub type C2RustUnnamed_34 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_WEIGHT_LIGHTER: C2RustUnnamed_34 = 311;
pub const LXB_CSS_FONT_WEIGHT_BOLDER: C2RustUnnamed_34 = 310;
pub const LXB_CSS_FONT_WEIGHT__NUMBER: C2RustUnnamed_34 = 264;
pub const LXB_CSS_FONT_WEIGHT_BOLD: C2RustUnnamed_34 = 309;
pub const LXB_CSS_FONT_WEIGHT_NORMAL: C2RustUnnamed_34 = 298;
pub type C2RustUnnamed_35 = ::core::ffi::c_uint;
pub const LXB_CSS_HANGING_PUNCTUATION_LAST: C2RustUnnamed_35 = 27;
pub const LXB_CSS_HANGING_PUNCTUATION_ALLOW_END: C2RustUnnamed_35 = 313;
pub const LXB_CSS_HANGING_PUNCTUATION_FORCE_END: C2RustUnnamed_35 = 312;
pub const LXB_CSS_HANGING_PUNCTUATION_FIRST: C2RustUnnamed_35 = 26;
pub const LXB_CSS_HANGING_PUNCTUATION_NONE: C2RustUnnamed_35 = 31;
pub type C2RustUnnamed_36 = ::core::ffi::c_uint;
pub const LXB_CSS_HYPHENS_AUTO: C2RustUnnamed_36 = 12;
pub const LXB_CSS_HYPHENS_MANUAL: C2RustUnnamed_36 = 317;
pub const LXB_CSS_HYPHENS_NONE: C2RustUnnamed_36 = 31;
pub type C2RustUnnamed_37 = ::core::ffi::c_uint;
pub const LXB_CSS_JUSTIFY_CONTENT_SPACE_AROUND: C2RustUnnamed_37 = 9;
pub const LXB_CSS_JUSTIFY_CONTENT_SPACE_BETWEEN: C2RustUnnamed_37 = 8;
pub const LXB_CSS_JUSTIFY_CONTENT_CENTER: C2RustUnnamed_37 = 7;
pub const LXB_CSS_JUSTIFY_CONTENT_FLEX_END: C2RustUnnamed_37 = 6;
pub const LXB_CSS_JUSTIFY_CONTENT_FLEX_START: C2RustUnnamed_37 = 5;
pub type C2RustUnnamed_38 = ::core::ffi::c_uint;
pub const LXB_CSS_LINE_BREAK_ANYWHERE: C2RustUnnamed_38 = 320;
pub const LXB_CSS_LINE_BREAK_STRICT: C2RustUnnamed_38 = 319;
pub const LXB_CSS_LINE_BREAK_NORMAL: C2RustUnnamed_38 = 298;
pub const LXB_CSS_LINE_BREAK_LOOSE: C2RustUnnamed_38 = 318;
pub const LXB_CSS_LINE_BREAK_AUTO: C2RustUnnamed_38 = 12;
pub type C2RustUnnamed_39 = ::core::ffi::c_uint;
pub const LXB_CSS_LINE_HEIGHT__PERCENTAGE: C2RustUnnamed_39 = 21;
pub const LXB_CSS_LINE_HEIGHT__LENGTH: C2RustUnnamed_39 = 20;
pub const LXB_CSS_LINE_HEIGHT__NUMBER: C2RustUnnamed_39 = 264;
pub const LXB_CSS_LINE_HEIGHT_NORMAL: C2RustUnnamed_39 = 298;
pub type C2RustUnnamed_40 = ::core::ffi::c_uint;
pub const LXB_CSS_ORDER__INTEGER: C2RustUnnamed_40 = 273;
pub type C2RustUnnamed_41 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_WRAP_ANYWHERE: C2RustUnnamed_41 = 320;
pub const LXB_CSS_OVERFLOW_WRAP_BREAK_WORD: C2RustUnnamed_41 = 324;
pub const LXB_CSS_OVERFLOW_WRAP_NORMAL: C2RustUnnamed_41 = 298;
pub type C2RustUnnamed_42 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_X_AUTO: C2RustUnnamed_42 = 12;
pub const LXB_CSS_OVERFLOW_X_SCROLL: C2RustUnnamed_42 = 323;
pub const LXB_CSS_OVERFLOW_X_CLIP: C2RustUnnamed_42 = 322;
pub const LXB_CSS_OVERFLOW_X_HIDDEN: C2RustUnnamed_42 = 32;
pub const LXB_CSS_OVERFLOW_X_VISIBLE: C2RustUnnamed_42 = 321;
pub type C2RustUnnamed_43 = ::core::ffi::c_uint;
pub const LXB_CSS_POSITION_FIXED: C2RustUnnamed_43 = 329;
pub const LXB_CSS_POSITION_STICKY: C2RustUnnamed_43 = 328;
pub const LXB_CSS_POSITION_ABSOLUTE: C2RustUnnamed_43 = 327;
pub const LXB_CSS_POSITION_RELATIVE: C2RustUnnamed_43 = 326;
pub const LXB_CSS_POSITION_STATIC: C2RustUnnamed_43 = 325;
pub type C2RustUnnamed_44 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_JUSTIFY_ALL: C2RustUnnamed_44 = 332;
pub const LXB_CSS_TEXT_ALIGN_MATCH_PARENT: C2RustUnnamed_44 = 331;
pub const LXB_CSS_TEXT_ALIGN_JUSTIFY: C2RustUnnamed_44 = 330;
pub const LXB_CSS_TEXT_ALIGN_CENTER: C2RustUnnamed_44 = 7;
pub const LXB_CSS_TEXT_ALIGN_RIGHT: C2RustUnnamed_44 = 48;
pub const LXB_CSS_TEXT_ALIGN_LEFT: C2RustUnnamed_44 = 47;
pub const LXB_CSS_TEXT_ALIGN_END: C2RustUnnamed_44 = 270;
pub const LXB_CSS_TEXT_ALIGN_START: C2RustUnnamed_44 = 269;
pub type C2RustUnnamed_45 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_ALL_MATCH_PARENT: C2RustUnnamed_45 = 331;
pub const LXB_CSS_TEXT_ALIGN_ALL_JUSTIFY: C2RustUnnamed_45 = 330;
pub const LXB_CSS_TEXT_ALIGN_ALL_CENTER: C2RustUnnamed_45 = 7;
pub const LXB_CSS_TEXT_ALIGN_ALL_RIGHT: C2RustUnnamed_45 = 48;
pub const LXB_CSS_TEXT_ALIGN_ALL_LEFT: C2RustUnnamed_45 = 47;
pub const LXB_CSS_TEXT_ALIGN_ALL_END: C2RustUnnamed_45 = 270;
pub const LXB_CSS_TEXT_ALIGN_ALL_START: C2RustUnnamed_45 = 269;
pub type C2RustUnnamed_46 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_LAST_MATCH_PARENT: C2RustUnnamed_46 = 331;
pub const LXB_CSS_TEXT_ALIGN_LAST_JUSTIFY: C2RustUnnamed_46 = 330;
pub const LXB_CSS_TEXT_ALIGN_LAST_CENTER: C2RustUnnamed_46 = 7;
pub const LXB_CSS_TEXT_ALIGN_LAST_RIGHT: C2RustUnnamed_46 = 48;
pub const LXB_CSS_TEXT_ALIGN_LAST_LEFT: C2RustUnnamed_46 = 47;
pub const LXB_CSS_TEXT_ALIGN_LAST_END: C2RustUnnamed_46 = 270;
pub const LXB_CSS_TEXT_ALIGN_LAST_START: C2RustUnnamed_46 = 269;
pub const LXB_CSS_TEXT_ALIGN_LAST_AUTO: C2RustUnnamed_46 = 12;
pub type C2RustUnnamed_47 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_DIGITS: C2RustUnnamed_47 = 334;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_ALL: C2RustUnnamed_47 = 333;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_NONE: C2RustUnnamed_47 = 31;
pub type C2RustUnnamed_48 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_DECORATION_LINE_BLINK: C2RustUnnamed_48 = 338;
pub const LXB_CSS_TEXT_DECORATION_LINE_LINE_THROUGH: C2RustUnnamed_48 = 337;
pub const LXB_CSS_TEXT_DECORATION_LINE_OVERLINE: C2RustUnnamed_48 = 336;
pub const LXB_CSS_TEXT_DECORATION_LINE_UNDERLINE: C2RustUnnamed_48 = 335;
pub const LXB_CSS_TEXT_DECORATION_LINE_NONE: C2RustUnnamed_48 = 31;
pub type C2RustUnnamed_49 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_DECORATION_STYLE_WAVY: C2RustUnnamed_49 = 339;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DASHED: C2RustUnnamed_49 = 34;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DOTTED: C2RustUnnamed_49 = 33;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DOUBLE: C2RustUnnamed_49 = 36;
pub const LXB_CSS_TEXT_DECORATION_STYLE_SOLID: C2RustUnnamed_49 = 35;
pub type C2RustUnnamed_50 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_INDENT_EACH_LINE: C2RustUnnamed_50 = 340;
pub const LXB_CSS_TEXT_INDENT_HANGING: C2RustUnnamed_50 = 258;
pub const LXB_CSS_TEXT_INDENT__PERCENTAGE: C2RustUnnamed_50 = 21;
pub const LXB_CSS_TEXT_INDENT__LENGTH: C2RustUnnamed_50 = 20;
pub type C2RustUnnamed_51 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_JUSTIFY_INTER_CHARACTER: C2RustUnnamed_51 = 342;
pub const LXB_CSS_TEXT_JUSTIFY_INTER_WORD: C2RustUnnamed_51 = 341;
pub const LXB_CSS_TEXT_JUSTIFY_NONE: C2RustUnnamed_51 = 31;
pub const LXB_CSS_TEXT_JUSTIFY_AUTO: C2RustUnnamed_51 = 12;
pub type C2RustUnnamed_52 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ORIENTATION_SIDEWAYS: C2RustUnnamed_52 = 345;
pub const LXB_CSS_TEXT_ORIENTATION_UPRIGHT: C2RustUnnamed_52 = 344;
pub const LXB_CSS_TEXT_ORIENTATION_MIXED: C2RustUnnamed_52 = 343;
pub type C2RustUnnamed_53 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_OVERFLOW_ELLIPSIS: C2RustUnnamed_53 = 346;
pub const LXB_CSS_TEXT_OVERFLOW_CLIP: C2RustUnnamed_53 = 322;
pub type C2RustUnnamed_54 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_TRANSFORM_FULL_SIZE_KANA: C2RustUnnamed_54 = 351;
pub const LXB_CSS_TEXT_TRANSFORM_FULL_WIDTH: C2RustUnnamed_54 = 350;
pub const LXB_CSS_TEXT_TRANSFORM_LOWERCASE: C2RustUnnamed_54 = 349;
pub const LXB_CSS_TEXT_TRANSFORM_UPPERCASE: C2RustUnnamed_54 = 348;
pub const LXB_CSS_TEXT_TRANSFORM_CAPITALIZE: C2RustUnnamed_54 = 347;
pub const LXB_CSS_TEXT_TRANSFORM_NONE: C2RustUnnamed_54 = 31;
pub type C2RustUnnamed_55 = ::core::ffi::c_uint;
pub const LXB_CSS_UNICODE_BIDI_PLAINTEXT: C2RustUnnamed_55 = 356;
pub const LXB_CSS_UNICODE_BIDI_ISOLATE_OVERRIDE: C2RustUnnamed_55 = 355;
pub const LXB_CSS_UNICODE_BIDI_BIDI_OVERRIDE: C2RustUnnamed_55 = 354;
pub const LXB_CSS_UNICODE_BIDI_ISOLATE: C2RustUnnamed_55 = 353;
pub const LXB_CSS_UNICODE_BIDI_EMBED: C2RustUnnamed_55 = 352;
pub const LXB_CSS_UNICODE_BIDI_NORMAL: C2RustUnnamed_55 = 298;
pub type C2RustUnnamed_56 = ::core::ffi::c_uint;
pub const LXB_CSS_VERTICAL_ALIGN_LAST: C2RustUnnamed_56 = 27;
pub const LXB_CSS_VERTICAL_ALIGN_FIRST: C2RustUnnamed_56 = 26;
pub type C2RustUnnamed_57 = ::core::ffi::c_uint;
pub const LXB_CSS_VISIBILITY_COLLAPSE: C2RustUnnamed_57 = 357;
pub const LXB_CSS_VISIBILITY_HIDDEN: C2RustUnnamed_57 = 32;
pub const LXB_CSS_VISIBILITY_VISIBLE: C2RustUnnamed_57 = 321;
pub type C2RustUnnamed_58 = ::core::ffi::c_uint;
pub const LXB_CSS_WHITE_SPACE_PRE_LINE: C2RustUnnamed_58 = 361;
pub const LXB_CSS_WHITE_SPACE_BREAK_SPACES: C2RustUnnamed_58 = 360;
pub const LXB_CSS_WHITE_SPACE_PRE_WRAP: C2RustUnnamed_58 = 359;
pub const LXB_CSS_WHITE_SPACE_NOWRAP: C2RustUnnamed_58 = 265;
pub const LXB_CSS_WHITE_SPACE_PRE: C2RustUnnamed_58 = 358;
pub const LXB_CSS_WHITE_SPACE_NORMAL: C2RustUnnamed_58 = 298;
pub type C2RustUnnamed_59 = ::core::ffi::c_uint;
pub const LXB_CSS_WORD_BREAK_BREAK_WORD: C2RustUnnamed_59 = 324;
pub const LXB_CSS_WORD_BREAK_BREAK_ALL: C2RustUnnamed_59 = 363;
pub const LXB_CSS_WORD_BREAK_KEEP_ALL: C2RustUnnamed_59 = 362;
pub const LXB_CSS_WORD_BREAK_NORMAL: C2RustUnnamed_59 = 298;
pub type C2RustUnnamed_60 = ::core::ffi::c_uint;
pub const LXB_CSS_WORD_SPACING__LENGTH: C2RustUnnamed_60 = 20;
pub const LXB_CSS_WORD_SPACING_NORMAL: C2RustUnnamed_60 = 298;
pub type C2RustUnnamed_61 = ::core::ffi::c_uint;
pub const LXB_CSS_WRAP_FLOW_CLEAR: C2RustUnnamed_61 = 367;
pub const LXB_CSS_WRAP_FLOW_MAXIMUM: C2RustUnnamed_61 = 366;
pub const LXB_CSS_WRAP_FLOW_MINIMUM: C2RustUnnamed_61 = 365;
pub const LXB_CSS_WRAP_FLOW_END: C2RustUnnamed_61 = 270;
pub const LXB_CSS_WRAP_FLOW_START: C2RustUnnamed_61 = 269;
pub const LXB_CSS_WRAP_FLOW_BOTH: C2RustUnnamed_61 = 364;
pub const LXB_CSS_WRAP_FLOW_AUTO: C2RustUnnamed_61 = 12;
pub type C2RustUnnamed_62 = ::core::ffi::c_uint;
pub const LXB_CSS_WRAP_THROUGH_NONE: C2RustUnnamed_62 = 31;
pub const LXB_CSS_WRAP_THROUGH_WRAP: C2RustUnnamed_62 = 266;
pub type C2RustUnnamed_63 = ::core::ffi::c_uint;
pub const LXB_CSS_WRITING_MODE_SIDEWAYS_LR: C2RustUnnamed_63 = 372;
pub const LXB_CSS_WRITING_MODE_SIDEWAYS_RL: C2RustUnnamed_63 = 371;
pub const LXB_CSS_WRITING_MODE_VERTICAL_LR: C2RustUnnamed_63 = 370;
pub const LXB_CSS_WRITING_MODE_VERTICAL_RL: C2RustUnnamed_63 = 369;
pub const LXB_CSS_WRITING_MODE_HORIZONTAL_TB: C2RustUnnamed_63 = 368;
pub type C2RustUnnamed_64 = ::core::ffi::c_uint;
pub const LXB_CSS_Z_INDEX__INTEGER: C2RustUnnamed_64 = 273;
pub const LXB_CSS_Z_INDEX_AUTO: C2RustUnnamed_64 = 12;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const LONG_MIN: ::core::ffi::c_long = -__LONG_MAX__ - 1 as ::core::ffi::c_long;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn lxb_css_property_state_length(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut length: *mut lxb_css_value_length_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            unit = lxb_css_unit_absolute_relative_by_name(
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
            );
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            (*length).num = (*(token as *mut lxb_css_syntax_token_dimension_t)).num.num;
            (*length).is_float = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*length).unit = (*unit).unique as lxb_css_unit_t;
        }
        14 => {
            if (*(token as *mut lxb_css_syntax_token_number_t)).num
                != 0 as ::core::ffi::c_int as ::core::ffi::c_double
            {
                return false_0 != 0;
            }
            (*length).num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*length).is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
            (*length).unit = LXB_CSS_UNIT__UNDEF;
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_length_percentage(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut lp: *mut lxb_css_value_length_percentage_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            unit = lxb_css_unit_absolute_relative_by_name(
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
            );
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            (*lp).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*lp).u.length.num = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .num;
            (*lp).u.length.is_float = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*lp).u.length.unit = (*unit).unique as lxb_css_unit_t;
        }
        14 => {
            if (*(token as *mut lxb_css_syntax_token_number_t)).num
                != 0 as ::core::ffi::c_int as ::core::ffi::c_double
            {
                return false_0 != 0;
            }
            (*lp).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*lp).u.length.num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*lp).u.length.is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
            (*lp).u.length.unit = LXB_CSS_UNIT__UNDEF;
        }
        15 => {
            (*lp).type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*lp).u.percentage.num = (*(token as *mut lxb_css_syntax_token_percentage_t))
                .num;
            (*lp).u.percentage.is_float = (*(token
                as *mut lxb_css_syntax_token_percentage_t))
                .is_float;
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_number_length_percentage(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut nlp: *mut lxb_css_value_number_length_percentage_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            unit = lxb_css_unit_absolute_relative_by_name(
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
            );
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            (*nlp).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*nlp).u.length.num = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .num;
            (*nlp).u.length.is_float = (*(token
                as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*nlp).u.length.unit = (*unit).unique as lxb_css_unit_t;
        }
        14 => {
            (*nlp).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*nlp).u.number.num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*nlp).u.number.is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
        }
        15 => {
            (*nlp).type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*nlp).u.percentage.num = (*(token
                as *mut lxb_css_syntax_token_percentage_t))
                .num;
            (*nlp).u.percentage.is_float = (*(token
                as *mut lxb_css_syntax_token_percentage_t))
                .is_float;
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_number_length(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut nl: *mut lxb_css_value_number_length_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            unit = lxb_css_unit_absolute_relative_by_name(
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
            );
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            (*nl).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*nl).u.length.num = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .num;
            (*nl).u.length.is_float = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*nl).u.length.unit = (*unit).unique as lxb_css_unit_t;
        }
        14 => {
            (*nl).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*nl).u.number.num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*nl).u.number.is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_number(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut number: *mut lxb_css_value_number_t,
) -> bool {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    (*number).num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
    (*number).is_float = (*(token as *mut lxb_css_syntax_token_number_t)).is_float;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_integer(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut intg: *mut lxb_css_value_integer_t,
) -> bool {
    let mut ln: ::core::ffi::c_long = 0;
    let mut num: ::core::ffi::c_double = 0.;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
    ln = lexbor_conv_double_to_long(num);
    num = num - ln as ::core::ffi::c_double;
    if num < 0.0f64 || num > 0.0f64 {
        return false_0 != 0;
    }
    (*intg).num = ln;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_percentage(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut perc: *mut lxb_css_value_percentage_t,
) -> bool {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_PERCENTAGE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    (*perc).num = (*(token as *mut lxb_css_syntax_token_percentage_t)).num;
    (*perc).is_float = (*(token as *mut lxb_css_syntax_token_percentage_t)).is_float;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_number_percentage_none(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut np: *mut lxb_css_value_number_percentage_t,
) -> bool {
    let mut num: ::core::ffi::c_double = 0.;
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*np).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_PERCENTAGE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*np).type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
            as lxb_css_value_type_t;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        if type_0 != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t {
            return false_0 != 0;
        }
        (*np).type_0 = LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t;
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else {
        return false_0 != 0
    }
    num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
    (*np).u.number.num = num;
    (*np).u.number.is_float = (*(token as *mut lxb_css_syntax_token_number_t)).is_float;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_percentage_none(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut np: *mut lxb_css_value_percentage_type_t,
) -> bool {
    let mut num: ::core::ffi::c_double = 0.;
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_PERCENTAGE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*np).type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
            as lxb_css_value_type_t;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        if type_0 != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t {
            return false_0 != 0;
        }
        (*np).type_0 = LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t;
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else {
        return false_0 != 0
    }
    num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
    (*np).percentage.num = num;
    (*np).percentage.is_float = (*(token as *mut lxb_css_syntax_token_number_t))
        .is_float;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_number_percentage(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut np: *mut lxb_css_value_number_percentage_t,
) -> bool {
    let mut num: ::core::ffi::c_double = 0.;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*np).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_PERCENTAGE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*np).type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
            as lxb_css_value_type_t;
    } else {
        return false_0 != 0
    }
    num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
    (*np).u.number.num = num;
    (*np).u.number.is_float = (*(token as *mut lxb_css_syntax_token_number_t)).is_float;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_angle(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut angle: *mut lxb_css_value_angle_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_DIMENSION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    unit = lxb_css_unit_angle_by_name(
        (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
        (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
    );
    if php_zend_type_core::ptr_is_absent(unit.is_null()) {
        return false_0 != 0;
    }
    (*angle).num = (*(token as *mut lxb_css_syntax_token_dimension_t)).num.num;
    (*angle).is_float = (*(token as *mut lxb_css_syntax_token_dimension_t)).num.is_float;
    (*angle).unit = (*unit).unique as lxb_css_unit_angle_t;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_width_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut width: *mut lxb_css_property_width_t,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            12 | 314 | 315 => {
                (*width).type_0 = type_0;
            }
            _ => return false_0 != 0,
        }
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    }
    return lxb_css_property_state_length_percentage(
        parser,
        token,
        width as *mut lxb_css_value_length_percentage_t,
    );
}
unsafe extern "C" fn lxb_css_property_state_hue(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut hue: *mut lxb_css_value_hue_t,
) -> bool {
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            unit = lxb_css_unit_angle_by_name(
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.data,
                (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0.length,
            );
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            (*hue).type_0 = LXB_CSS_VALUE__ANGLE as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*hue).u.angle.num = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .num;
            (*hue).u.angle.is_float = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*hue).u.angle.unit = (*unit).unique as lxb_css_unit_angle_t;
        }
        14 => {
            (*hue).type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*hue).u.number.num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*hue).u.number.is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_css_property_state_hue_none(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut hue: *mut lxb_css_value_hue_t,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_property_state_hue(parser, token, hue);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    if type_0 != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t {
        return false_0 != 0;
    }
    (*hue).type_0 = LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_hex(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut length: size_t = 0;
    let mut chex: uint32_t = 0;
    let mut ch: lxb_char_t = 0;
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut rgba: *mut lxb_css_value_color_hex_rgba_t = ::core::ptr::null_mut::<
        lxb_css_value_color_hex_rgba_t,
    >();
    length = (*token).types.hash.length;
    if length > 8 as size_t {
        return false_0 != 0;
    }
    p = (*token).types.hash.data;
    end = p.offset(length as isize);
    chex = 0 as uint32_t;
    while p < end {
        ch = lexbor_str_res_map_lowercase[lexbor_str_res_map_hex[*p as usize] as usize];
        if ch as ::core::ffi::c_int == 0xff as ::core::ffi::c_int {
            return false_0 != 0;
        }
        chex = chex << 4 as ::core::ffi::c_int | ch as uint32_t;
        p = p.offset(1);
    }
    rgba = &raw mut (*color).u.hex.rgba;
    match length {
        3 => {
            (*rgba).r = (chex >> 8 as ::core::ffi::c_int) as uint8_t;
            (*rgba).g = (chex >> 4 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 4 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).b = (chex
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 4 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).a = 0xff as uint8_t;
            (*color).u.hex.type_0 = LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3;
        }
        4 => {
            (*rgba).r = (chex >> 12 as ::core::ffi::c_int) as uint8_t;
            (*rgba).g = (chex >> 8 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 4 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).b = (chex >> 4 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 4 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).a = (chex
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 4 as ::core::ffi::c_int)) as uint8_t;
            (*color).u.hex.type_0 = LXB_CSS_PROPERTY_COLOR_HEX_TYPE_4;
        }
        6 => {
            (*rgba).r = (chex >> 16 as ::core::ffi::c_int) as uint8_t;
            (*rgba).g = (chex >> 8 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 8 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).b = (chex
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 8 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).a = 0xff as uint8_t;
            (*color).u.hex.type_0 = LXB_CSS_PROPERTY_COLOR_HEX_TYPE_6;
        }
        8 => {
            (*rgba).r = (chex >> 24 as ::core::ffi::c_int) as uint8_t;
            (*rgba).g = (chex >> 16 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 8 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).b = (chex >> 8 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 8 as ::core::ffi::c_int)) as uint8_t;
            (*rgba).a = (chex
                & !(((1 as ::core::ffi::c_int as uint32_t)
                    << 32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 8 as ::core::ffi::c_int)) as uint8_t;
            (*color).u.hex.type_0 = LXB_CSS_PROPERTY_COLOR_HEX_TYPE_8;
        }
        _ => return false_0 != 0,
    }
    (*color).type_0 = LXB_CSS_COLOR_HEX as ::core::ffi::c_int as lxb_css_value_type_t;
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_rgba(
    mut parser: *mut lxb_css_parser_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_color_type_t = 0;
    let mut rgb: *mut lxb_css_value_color_rgba_t = ::core::ptr::null_mut::<
        lxb_css_value_color_rgba_t,
    >();
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    rgb = &raw mut (*color).u.rgb;
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*rgb).r,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    type_0 = (*rgb).r.type_0 as lxb_css_color_type_t;
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if type_0 == LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_color_type_t {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        (*rgb).old = true_0 != 0;
        return lxb_css_property_state_color_rgba_old(parser, token, color);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*rgb).g,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    if type_0 != (*rgb).g.type_0 {
        if type_0 == LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_color_type_t {
            type_0 = (*rgb).g.type_0 as lxb_css_color_type_t;
        } else if (*rgb).g.type_0
            != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t
        {
            return false_0 != 0
        }
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*rgb).b,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    if type_0 != (*rgb).b.type_0
        && type_0 != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_color_type_t
        && (*rgb).b.type_0
            != LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(token as *mut lxb_css_syntax_token_delim_t)).character
            != '/' as i32 as lxb_codepoint_t
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else {
        return false_0 != 0
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*rgb).a,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_rgba_old(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut res: bool = false;
    let mut rgb: *mut lxb_css_value_color_rgba_t = ::core::ptr::null_mut::<
        lxb_css_value_color_rgba_t,
    >();
    rgb = &raw mut (*color).u.rgb;
    res = lxb_css_property_state_number_percentage(parser, token, &raw mut (*rgb).g);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    if (*rgb).r.type_0 != (*rgb).g.type_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage(parser, token, &raw mut (*rgb).b);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    if (*rgb).r.type_0 != (*rgb).b.type_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0
    }
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage(parser, token, &raw mut (*rgb).a);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_hsla(
    mut parser: *mut lxb_css_parser_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut res: bool = false;
    let mut hsl: *mut lxb_css_value_color_hsla_t = ::core::ptr::null_mut::<
        lxb_css_value_color_hsla_t,
    >();
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    hsl = &raw mut (*color).u.hsl;
    res = lxb_css_property_state_hue_none(parser, token, &raw mut (*hsl).h);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*hsl).h.type_0
            == LXB_CSS_VALUE_NONE as ::core::ffi::c_int as lxb_css_value_type_t
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        (*hsl).old = true_0 != 0;
        return lxb_css_property_state_color_hsla_old(parser, token, hsl);
    }
    res = lxb_css_property_state_percentage_none(parser, token, &raw mut (*hsl).s);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_percentage_none(parser, token, &raw mut (*hsl).l);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(token as *mut lxb_css_syntax_token_delim_t)).character
            != '/' as i32 as lxb_codepoint_t
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*hsl).a,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_hsla_old(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut hsl: *mut lxb_css_value_color_hsla_t,
) -> bool {
    let mut res: bool = false;
    res = lxb_css_property_state_percentage(parser, token, &raw mut (*hsl).s.percentage);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_percentage(parser, token, &raw mut (*hsl).l.percentage);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if !((*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint)
    {
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        res = lxb_css_property_state_number_percentage(parser, token, &raw mut (*hsl).a);
        if res as ::core::ffi::c_int == false_0 {
            return false_0 != 0;
        }
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            return false_0 != 0;
        }
    }
    lxb_css_syntax_parser_consume(parser);
    (*hsl).s.type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
        as lxb_css_value_type_t;
    (*hsl).l.type_0 = LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
        as lxb_css_value_type_t;
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_lab(
    mut parser: *mut lxb_css_parser_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut res: bool = false;
    let mut lab: *mut lxb_css_value_color_lab_t = ::core::ptr::null_mut::<
        lxb_css_value_color_lab_t,
    >();
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    lab = &raw mut (*color).u.lab;
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lab).l,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lab).a,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lab).b,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(token as *mut lxb_css_syntax_token_delim_t)).character
            != '/' as i32 as lxb_codepoint_t
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else {
        return false_0 != 0
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lab).alpha,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_lch(
    mut parser: *mut lxb_css_parser_t,
    mut color: *mut lxb_css_value_color_t,
) -> bool {
    let mut res: bool = false;
    let mut lch: *mut lxb_css_value_color_lch_t = ::core::ptr::null_mut::<
        lxb_css_value_color_lch_t,
    >();
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    lch = &raw mut (*color).u.lch;
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lch).l,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lch).c,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_hue_none(parser, token, &raw mut (*lch).h);
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(token as *mut lxb_css_syntax_token_delim_t)).character
            != '/' as i32 as lxb_codepoint_t
        {
            return false_0 != 0;
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    } else {
        return false_0 != 0
    }
    res = lxb_css_property_state_number_percentage_none(
        parser,
        token,
        &raw mut (*lch).a,
    );
    if res as ::core::ffi::c_int == false_0 {
        return false_0 != 0;
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_property_state_color_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut color: *mut lxb_css_value_color_t,
    mut status: *mut lxb_status_t,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    *status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    match (*token).type_0 as ::core::ffi::c_uint {
        4 => {
            (*color).type_0 = LXB_CSS_VALUE_HEX as ::core::ffi::c_int
                as lxb_css_value_type_t;
            return lxb_css_property_state_color_hex(parser, token, color);
        }
        2 => {
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_function_t)).data,
                (*(token as *mut lxb_css_syntax_token_function_t)).length,
            );
            (*color).type_0 = type_0;
            match type_0 {
                219 | 220 => {
                    res = lxb_css_property_state_color_rgba(parser, color);
                }
                221 | 222 | 223 => {
                    res = lxb_css_property_state_color_hsla(parser, color);
                }
                224 | 226 => {
                    res = lxb_css_property_state_color_lab(parser, color);
                }
                225 | 227 => {
                    res = lxb_css_property_state_color_lch(parser, color);
                }
                228 | _ => {
                    *status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                    return false_0 != 0;
                }
            }
            if !res {
                *status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
            return res;
        }
        1 => {
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                49 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210
                | 211 | 212 | 213 | 214 | 215 | 216 | 217 | 218 | 50 | 52 | 53 | 54 | 55
                | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 | 64 | 65 | 66 | 67 | 68 | 69
                | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83
                | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 | 96 | 97
                | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109
                | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121
                | 122 | 123 | 124 | 125 | 126 | 127 | 128 | 129 | 130 | 131 | 132 | 133
                | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145
                | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157
                | 158 | 159 | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169
                | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181
                | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193
                | 194 | 195 | 196 | 197 | 198 | 199 => {
                    (*color).type_0 = type_0;
                }
                _ => return false_0 != 0,
            }
        }
        _ => return false_0 != 0,
    }
    lxb_css_syntax_parser_consume(parser);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state__undef(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state__custom(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut status: lxb_status_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut custom: *mut lxb_css_property__custom_t = (*declar).u.custom;
    lexbor_str_init(&raw mut (*custom).value, (*(*parser).memory).mraw, 0 as size_t);
    if php_zend_type_core::ptr_is_absent((*custom).value.data.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        status = lxb_css_syntax_token_serialize_str(
            token,
            &raw mut (*custom).value,
            (*(*parser).memory).mraw,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_css_parser_memory_fail(parser);
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_display(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut current_block: u64;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut display: *mut lxb_css_property_display_t = ::core::ptr::null_mut::<
        lxb_css_property_display_t,
    >();
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    display = (*declar).u.display;
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        231 | 232 | 233 => {
            (*display).a = type_0 as lxb_css_display_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                234 | 235 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 16290274112728621803;
                }
                236 | 237 | 238 | 239 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 8348558641504421401;
                }
                240 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 9065227275178954961;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        234 | 235 => {
            (*display).a = type_0 as lxb_css_display_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                231 | 232 | 233 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 16290274112728621803;
                }
                240 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 10667046195014412290;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        236 | 237 | 238 | 239 => {
            (*display).a = type_0 as lxb_css_display_type_t;
            current_block = 10667046195014412290;
        }
        240 => {
            (*display).a = type_0 as lxb_css_display_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                231 | 232 | 233 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 9065227275178954961;
                }
                234 | 235 => {
                    (*display).b = type_0 as lxb_css_display_type_t;
                    current_block = 10667046195014412290;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        241 | 242 | 243 | 244 | 245 | 246 | 247 | 248 | 249 | 250 | 251 | 252 => {
            current_block = 12308335150209797882;
        }
        253 | 31 | 254 | 255 | 256 | 257 => {
            current_block = 12308335150209797882;
        }
        1 | 2 | 3 | 4 => {
            (*display).a = type_0 as lxb_css_display_type_t;
            current_block = 8348558641504421401;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    match current_block {
        10667046195014412290 => {
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                231 | 232 | 233 => {
                    if (*display).b
                        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int
                            as lxb_css_display_type_t
                    {
                        (*display).b = type_0 as lxb_css_display_type_t;
                    } else {
                        (*display).c = type_0 as lxb_css_display_type_t;
                    }
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        16290274112728621803 => {
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            if type_0
                == LXB_CSS_DISPLAY_LIST_ITEM as ::core::ffi::c_int
                    as lxb_css_value_type_t
            {
                (*display).c = type_0 as lxb_css_display_type_t;
            } else {
                return lxb_css_parser_failed(parser)
            }
        }
        9065227275178954961 => {
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                234 | 235 => {
                    (*display).c = type_0 as lxb_css_display_type_t;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        12308335150209797882 => {
            (*display).a = type_0 as lxb_css_display_type_t;
        }
        _ => {}
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_order(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_integer(
        parser,
        token,
        &raw mut (*(*declar).u.order).integer,
    );
    if res {
        (*(*declar).u.order).type_0 = LXB_CSS_ORDER__INTEGER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*(*declar).u.order).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_visibility(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 321 | 32 | 357 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.visibility).type_0 = type_0 as lxb_css_visibility_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_width(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 | 12 | 314 | 315 => {
                (*(*declar).u.width).type_0 = type_0;
            }
            _ => return lxb_css_parser_failed(parser),
        }
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_parser_success(parser);
    }
    if !lxb_css_property_state_length_percentage(
        parser,
        token,
        (*declar).u.user as *mut lxb_css_value_length_percentage_t,
    ) {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_height(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_width(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_box_sizing(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 41 | 42 => {
            (*(*declar).u.box_sizing).type_0 = type_0 as lxb_css_box_sizing_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_min_width(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_width(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_min_height(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_width(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_max_width(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 | 31 | 314 | 315 => {
                (*(*declar).u.width).type_0 = type_0;
            }
            _ => return lxb_css_parser_failed(parser),
        }
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_parser_success(parser);
    }
    if !lxb_css_property_state_length_percentage(
        parser,
        token,
        (*declar).u.user as *mut lxb_css_value_length_percentage_t,
    ) {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_max_height(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_max_width(parser, token, ctx);
}
unsafe extern "C" fn lxb_css_property_state_mp(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut declar: *mut lxb_css_rule_declaration_t,
    mut with_auto: bool,
) -> bool {
    let mut state: ::core::ffi::c_uint = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut top: *mut lxb_css_property_margin_top_t = ::core::ptr::null_mut::<
        lxb_css_property_margin_top_t,
    >();
    state = 1 as ::core::ffi::c_uint;
    loop {
        match state {
            1 => {
                top = &raw mut (*(*declar).u.margin).top;
            }
            2 => {
                top = &raw mut (*(*declar).u.margin).right
                    as *mut lxb_css_property_margin_top_t;
            }
            3 => {
                top = &raw mut (*(*declar).u.margin).bottom
                    as *mut lxb_css_property_margin_top_t;
            }
            4 => {
                top = &raw mut (*(*declar).u.margin).left
                    as *mut lxb_css_property_margin_top_t;
            }
            _ => return lxb_css_parser_failed(parser),
        }
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            let mut current_block_10: u64;
            match type_0 {
                1 | 2 | 3 | 4 => {
                    (*top).type_0 = type_0;
                    current_block_10 = 17833034027772472439;
                }
                12 => {
                    if with_auto {
                        (*top).type_0 = type_0;
                        current_block_10 = 17833034027772472439;
                    } else {
                        current_block_10 = 18371869056436634848;
                    }
                }
                _ => {
                    current_block_10 = 18371869056436634848;
                }
            }
            match current_block_10 {
                17833034027772472439 => {}
                _ => return lxb_css_parser_failed(parser),
            }
            lxb_css_syntax_parser_consume(parser);
        } else if !lxb_css_property_state_length_percentage(
            parser,
            token,
            top as *mut lxb_css_value_length_percentage_t,
        ) {
            return lxb_css_parser_failed(parser)
        }
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return lxb_css_parser_success(parser);
        }
        state = state.wrapping_add(1);
    };
}
unsafe extern "C" fn lxb_css_property_state_mp_top(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut declar: *mut lxb_css_rule_declaration_t,
    mut with_auto: bool,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        let mut current_block_3: u64;
        match type_0 {
            1 | 2 | 3 | 4 => {
                (*(*declar).u.margin_top).type_0 = type_0;
                current_block_3 = 10886091980245723256;
            }
            12 => {
                if with_auto {
                    (*(*declar).u.margin_top).type_0 = type_0;
                    current_block_3 = 10886091980245723256;
                } else {
                    current_block_3 = 6553128872938813082;
                }
            }
            _ => {
                current_block_3 = 6553128872938813082;
            }
        }
        match current_block_3 {
            10886091980245723256 => {}
            _ => return lxb_css_parser_failed(parser),
        }
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_parser_success(parser);
    }
    if !lxb_css_property_state_length_percentage(
        parser,
        token,
        (*declar).u.user as *mut lxb_css_value_length_percentage_t,
    ) {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_margin(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_margin_top(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_margin_right(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_margin_bottom(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_margin_left(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_padding(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_padding_top(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_padding_right(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_padding_bottom(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_padding_left(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_property_state_line_width_style_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut border: *mut lxb_css_property_border_t,
) -> bool {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    let mut length: *mut lxb_css_value_length_t = ::core::ptr::null_mut::<
        lxb_css_value_length_t,
    >();
    let mut str: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    match (*token).type_0 as ::core::ffi::c_uint {
        11 => {
            if (*border).width.type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
            {
                return false_0 != 0;
            }
            str = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t)).str_0;
            unit = lxb_css_unit_absolute_relative_by_name((*str).data, (*str).length);
            if php_zend_type_core::ptr_is_absent(unit.is_null()) {
                return false_0 != 0;
            }
            length = &raw mut (*border).width.length;
            (*border).width.type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*length).num = (*(token as *mut lxb_css_syntax_token_dimension_t)).num.num;
            (*length).is_float = (*(token as *mut lxb_css_syntax_token_dimension_t))
                .num
                .is_float;
            (*length).unit = (*unit).unique as lxb_css_unit_t;
            current_block = 5494826135382683477;
        }
        14 => {
            if (*border).width.type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
            {
                return false_0 != 0;
            }
            length = &raw mut (*border).width.length;
            (*border).width.type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*length).num = (*(token as *mut lxb_css_syntax_token_number_t)).num;
            (*length).is_float = (*(token as *mut lxb_css_syntax_token_number_t))
                .is_float;
            current_block = 5494826135382683477;
        }
        1 => {
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                28 | 29 | 30 => {
                    current_block = 7396770124051855153;
                    match current_block {
                        15400903890393794514 => {
                            if (*border).style
                                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                    as lxb_css_value_type_t
                            {
                                return false_0 != 0;
                            }
                            (*border).style = type_0;
                        }
                        _ => {
                            if (*border).width.type_0
                                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                    as lxb_css_value_type_t
                            {
                                return false_0 != 0;
                            }
                            (*border).width.type_0 = type_0;
                        }
                    }
                    current_block = 5494826135382683477;
                }
                31 | 32 | 33 | 34 | 35 | 36 | 37 | 38 | 39 | 40 => {
                    current_block = 15400903890393794514;
                    match current_block {
                        15400903890393794514 => {
                            if (*border).style
                                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                    as lxb_css_value_type_t
                            {
                                return false_0 != 0;
                            }
                            (*border).style = type_0;
                        }
                        _ => {
                            if (*border).width.type_0
                                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                    as lxb_css_value_type_t
                            {
                                return false_0 != 0;
                            }
                            (*border).width.type_0 = type_0;
                        }
                    }
                    current_block = 5494826135382683477;
                }
                _ => {
                    current_block = 11541657191341434380;
                }
            }
        }
        _ => {
            current_block = 11541657191341434380;
        }
    }
    match current_block {
        11541657191341434380 => {
            if (*border).color.type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
            {
                return false_0 != 0;
            }
            return lxb_css_property_state_color_handler(
                parser,
                token,
                &raw mut (*border).color,
                &raw mut status,
            );
        }
        _ => {
            lxb_css_syntax_parser_consume(parser);
            return true_0 != 0;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 => {
                (*(*declar).u.border).style = type_0;
                lxb_css_syntax_parser_consume(parser);
                return lxb_css_parser_success(parser);
            }
            _ => {}
        }
    }
    res = lxb_css_property_state_line_width_style_color(
        parser,
        token,
        (*declar).u.border,
    );
    if !res {
        return lxb_css_parser_failed(parser);
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_success(parser);
    }
    res = lxb_css_property_state_line_width_style_color(
        parser,
        token,
        (*declar).u.border,
    );
    if !res {
        return lxb_css_parser_failed(parser);
    }
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_success(parser);
    }
    res = lxb_css_property_state_line_width_style_color(
        parser,
        token,
        (*declar).u.border,
    );
    if !res {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_top(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_border(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_right(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_border(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_bottom(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_border(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_left(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_border(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_top_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_right_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_bottom_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_border_left_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_background_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut status: lxb_status_t = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 => {
                (*(*declar).u.color).type_0 = type_0;
                lxb_css_syntax_parser_consume(parser);
                return lxb_css_parser_success(parser);
            }
            _ => {}
        }
    }
    res = lxb_css_property_state_color_handler(
        parser,
        token,
        (*declar).u.color as *mut lxb_css_value_color_t,
        &raw mut status,
    );
    if !res {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_opacity(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut opacity: *mut lxb_css_property_opacity_t = (*declar).u.opacity;
    res = lxb_css_property_state_number_percentage(
        parser,
        token,
        opacity as *mut lxb_css_value_number_percentage_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*opacity).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_position(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 325 | 326 | 327 | 328 | 329 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.position).type_0 = type_0 as lxb_css_position_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_top(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_mp_top(
        parser,
        token,
        ctx as *mut lxb_css_rule_declaration_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_right(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_bottom(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_left(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_inset_block_start(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_inset_inline_start(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_inset_block_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_inset_inline_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_top(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_transform(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut tt: *mut lxb_css_property_text_transform_t = ::core::ptr::null_mut::<
        lxb_css_property_text_transform_t,
    >();
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    tt = (*declar).u.text_transform;
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 31 => {
            (*tt).type_case = type_0 as lxb_css_text_transform_type_t;
            lxb_css_syntax_parser_consume(parser);
            return lxb_css_parser_success(parser);
        }
        347 | 348 | 349 => {
            (*tt).type_case = type_0 as lxb_css_text_transform_type_t;
        }
        350 => {
            (*tt).full_width = type_0 as lxb_css_text_transform_type_t;
        }
        351 => {
            (*tt).full_size_kana = type_0 as lxb_css_text_transform_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    loop {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return lxb_css_parser_success(parser);
        }
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            347 | 348 | 349 => {
                if (*tt).type_case
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_transform_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*tt).type_case = type_0 as lxb_css_text_transform_type_t;
            }
            350 => {
                if (*tt).full_width
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_transform_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*tt).full_width = type_0 as lxb_css_text_transform_type_t;
            }
            351 => {
                if (*tt).full_size_kana
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_transform_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*tt).full_size_kana = type_0 as lxb_css_text_transform_type_t;
            }
            _ => {
                break;
            }
        }
    }
    return lxb_css_parser_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_align(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 269 | 270 | 47 | 48 | 7 | 330 | 331 | 332 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_align).type_0 = type_0 as lxb_css_text_align_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_align_all(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 269 | 270 | 47 | 48 | 7 | 330 | 331 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_align_all).type_0 = type_0 as lxb_css_text_align_all_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_align_last(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 | 269 | 270 | 47 | 48 | 7 | 330 | 331 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_align_last).type_0 = type_0 as lxb_css_text_align_last_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_justify(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 | 31 | 341 | 342 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_justify).type_0 = type_0 as lxb_css_text_justify_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_indent(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut text_indent: *mut lxb_css_property_text_indent_t = ::core::ptr::null_mut::<
        lxb_css_property_text_indent_t,
    >();
    text_indent = (*declar).u.text_indent;
    res = lxb_css_property_state_length_percentage(
        parser,
        token,
        &raw mut (*text_indent).length,
    );
    if res {
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        (*text_indent).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
            as lxb_css_text_indent_type_t;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if !res {
            return lxb_css_parser_failed(parser);
        }
        return lxb_css_parser_success(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            if res {
                return lxb_css_parser_failed(parser);
            }
            (*text_indent).type_0 = type_0 as lxb_css_text_indent_type_t;
            lxb_css_syntax_parser_consume(parser);
            return lxb_css_parser_success(parser);
        }
        258 => {
            (*text_indent).hanging = type_0 as lxb_css_text_indent_type_t;
        }
        340 => {
            (*text_indent).each_line = type_0 as lxb_css_text_indent_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    loop {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        res = lxb_css_property_state_length_percentage(
            parser,
            token,
            &raw mut (*text_indent).length,
        );
        if res {
            if (*text_indent).type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                    as lxb_css_text_indent_type_t
            {
                return lxb_css_parser_failed(parser);
            }
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            (*text_indent).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_text_indent_type_t;
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*text_indent).type_0
                == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                    as lxb_css_text_indent_type_t
            {
                return lxb_css_parser_failed(parser);
            }
            return lxb_css_parser_success(parser);
        }
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            258 => {
                if (*text_indent).hanging
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_indent_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*text_indent).hanging = type_0 as lxb_css_text_indent_type_t;
            }
            340 => {
                if (*text_indent).each_line
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_indent_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*text_indent).each_line = type_0 as lxb_css_text_indent_type_t;
            }
            _ => {
                break;
            }
        }
    }
    return lxb_css_parser_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_white_space(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 358 | 265 | 359 | 360 | 361 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.white_space).type_0 = type_0 as lxb_css_white_space_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_tab_size(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_number_length(
        parser,
        token,
        (*declar).u.tab_size as *mut lxb_css_value_number_length_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*(*declar).u.tab_size).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_word_break(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 362 | 363 | 324 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.word_break).type_0 = type_0 as lxb_css_word_break_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_line_break(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 | 318 | 298 | 319 | 320 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.line_break).type_0 = type_0 as lxb_css_line_break_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_hyphens(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 31 | 317 | 12 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.hyphens).type_0 = type_0 as lxb_css_hyphens_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_overflow_wrap(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 324 | 320 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.overflow_wrap).type_0 = type_0 as lxb_css_overflow_wrap_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_word_wrap(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_overflow_wrap(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_word_spacing(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_length(
        parser,
        token,
        &raw mut (*(*declar).u.word_spacing).length,
    );
    if res {
        (*(*declar).u.word_spacing).type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.word_spacing).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_letter_spacing(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_word_spacing(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_hanging_punctuation(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut hp: *mut lxb_css_property_hanging_punctuation_t = ::core::ptr::null_mut::<
        lxb_css_property_hanging_punctuation_t,
    >();
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    hp = (*declar).u.hanging_punctuation;
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 31 => {
            (*hp).type_first = type_0 as lxb_css_hanging_punctuation_type_t;
            lxb_css_syntax_parser_consume(parser);
            return lxb_css_parser_success(parser);
        }
        26 => {
            (*hp).type_first = type_0 as lxb_css_hanging_punctuation_type_t;
        }
        312 | 313 => {
            (*hp).force_allow = type_0 as lxb_css_hanging_punctuation_type_t;
        }
        27 => {
            (*hp).last = type_0 as lxb_css_hanging_punctuation_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    loop {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return lxb_css_parser_success(parser);
        }
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            26 => {
                if (*hp).type_first
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_hanging_punctuation_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*hp).type_first = type_0 as lxb_css_hanging_punctuation_type_t;
            }
            312 | 313 => {
                if (*hp).force_allow
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_hanging_punctuation_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*hp).force_allow = type_0 as lxb_css_hanging_punctuation_type_t;
            }
            27 => {
                if (*hp).last
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_hanging_punctuation_type_t
                {
                    return lxb_css_parser_failed(parser);
                }
                (*hp).last = type_0 as lxb_css_hanging_punctuation_type_t;
            }
            _ => {
                break;
            }
        }
    }
    return lxb_css_parser_failed(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_font_family(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut length: size_t = 0;
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut mraw: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut ff: *mut lxb_css_property_font_family_t = ::core::ptr::null_mut::<
        lxb_css_property_font_family_t,
    >();
    let mut name: *mut lxb_css_property_family_name_t = ::core::ptr::null_mut::<
        lxb_css_property_family_name_t,
    >();
    mraw = (*(*parser).memory).mraw;
    ff = (*declar).u.font_family;
    while php_zend_type_core::ptr_is_present(token.is_null()) {
        let mut current_block_47: u64;
        name = lexbor_mraw_alloc(
            mraw,
            ::core::mem::size_of::<lxb_css_property_family_name_t>() as size_t,
        ) as *mut lxb_css_property_family_name_t;
        if php_zend_type_core::ptr_is_absent(name.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            data = (*(token as *mut lxb_css_syntax_token_ident_t)).data;
            length = (*(token as *mut lxb_css_syntax_token_ident_t)).length;
            type_0 = lxb_css_value_by_name(data, length);
            if type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
            {
                (*name).generic = true_0 != 0;
                (*name).u.type_0 = type_0 as lxb_css_font_family_type_t;
                current_block_47 = 741153059567002161;
            } else {
                current_block_47 = 8457315219000651999;
            }
        } else {
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_STRING as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                data = (*(token as *mut lxb_css_syntax_token_string_t)).data;
                length = (*(token as *mut lxb_css_syntax_token_string_t)).length;
            } else {
                return lxb_css_parser_failed(parser)
            }
            current_block_47 = 8457315219000651999;
        }
        match current_block_47 {
            8457315219000651999 => {
                (*name).generic = false_0 != 0;
                str = &raw mut (*name).u.str_0;
                lexbor_str_init(str, mraw, length);
                if php_zend_type_core::ptr_is_absent((*name).u.str_0.data.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
                memcpy(
                    (*str).data as *mut ::core::ffi::c_void,
                    data as *const ::core::ffi::c_void,
                    length,
                );
                *(*str).data.offset(length as isize) = '\0' as i32 as lxb_char_t;
                (*str).length = length;
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_absent((*ff).first.is_null()) {
            (*ff).first = name;
        } else {
            (*(*ff).last).next = name;
        }
        (*name).next = ::core::ptr::null_mut::<lxb_css_property_family_name_t>();
        (*name).prev = (*ff).last;
        (*ff).last = name;
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            return lxb_css_parser_failed(parser);
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
    }
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_font_weight(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fw: *mut lxb_css_property_font_weight_t = (*declar).u.font_weight;
    res = lxb_css_property_state_number(parser, token, &raw mut (*fw).number);
    if res {
        if (*fw).number.num < 1 as ::core::ffi::c_int as ::core::ffi::c_double
            || (*fw).number.num > 1000 as ::core::ffi::c_int as ::core::ffi::c_double
        {
            return lxb_css_parser_failed(parser);
        }
        (*fw).type_0 = LXB_CSS_FONT_WEIGHT__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 309 | 310 | 311 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*fw).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_font_stretch(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fs: *mut lxb_css_property_font_stretch_t = (*declar).u.font_stretch;
    res = lxb_css_property_state_percentage(parser, token, &raw mut (*fs).percentage);
    if res {
        if (*fs).percentage.num < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return lxb_css_parser_failed(parser);
        }
        (*fs).type_0 = LXB_CSS_FONT_STRETCH__PERCENTAGE as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 299 | 300 | 301 | 302 | 303 | 304 | 305 | 306 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*fs).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_font_style(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fs: *mut lxb_css_property_font_style_t = (*declar).u.font_style;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    let mut current_block_21: u64;
    match type_0 {
        4 => {
            current_block_21 = 13720867882570354770;
        }
        1 | 2 | 3 | 298 | 307 => {
            current_block_21 = 13720867882570354770;
        }
        308 => {
            (*fs).type_0 = type_0;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            res = lxb_css_property_state_angle(parser, token, &raw mut (*fs).angle);
            if res {
                if (*fs).angle.num < -(90 as ::core::ffi::c_int) as ::core::ffi::c_double
                    || (*fs).angle.num
                        > 90 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    return lxb_css_parser_failed(parser);
                }
                return lxb_css_parser_success(parser);
            } else {
                (*fs).angle.unit = LXB_CSS_UNIT__UNDEF as ::core::ffi::c_int
                    as lxb_css_unit_angle_t;
            }
            current_block_21 = 26972500619410423;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    match current_block_21 {
        13720867882570354770 => {
            (*fs).type_0 = type_0;
        }
        _ => {}
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_font_size(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fs: *mut lxb_css_property_font_size_t = (*declar).u.font_size;
    res = lxb_css_property_state_length_percentage(parser, token, &raw mut (*fs).length);
    if res {
        if (*fs).length.u.length.num < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return lxb_css_parser_failed(parser);
        }
        (*fs).type_0 = LXB_CSS_FONT_SIZE__LENGTH as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 289 | 290 | 291 | 29 | 292 | 293 | 294 | 295 | 283 | 296 | 297 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*fs).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_float_reference(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 232 | 262 | 274 | 275 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.float_reference).type_0 = type_0 as lxb_css_float_reference_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_float(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fp: *mut lxb_css_property_float_t = (*declar).u.floatp;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_function_t)).data,
                (*(token as *mut lxb_css_syntax_token_function_t)).length,
            );
            if type_0
                != LXB_CSS_FLOAT_SNAP_BLOCK as ::core::ffi::c_int as lxb_css_value_type_t
                && type_0
                    != LXB_CSS_FLOAT_SNAP_INLINE as ::core::ffi::c_int
                        as lxb_css_value_type_t
            {
                return lxb_css_parser_failed(parser);
            }
            (*fp).type_0 = type_0 as lxb_css_float_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            res = lxb_css_property_state_length(
                parser,
                token,
                &raw mut (*fp).length.length,
            );
            if !res {
                return lxb_css_parser_failed(parser);
            }
            (*fp).length.type_0 = LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as lxb_css_value_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    (*fp).snap_type = LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_float_type_t;
                    lxb_css_syntax_parser_consume(parser);
                    return lxb_css_parser_success(parser);
                }
                return lxb_css_parser_failed(parser);
            }
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_failed(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                269 | 270 => {
                    if (*fp).type_0
                        != LXB_CSS_FLOAT_SNAP_BLOCK as ::core::ffi::c_int
                            as lxb_css_float_type_t
                    {
                        return lxb_css_parser_failed(parser);
                    }
                    (*fp).snap_type = type_0 as lxb_css_float_type_t;
                }
                47 | 48 => {
                    if (*fp).type_0
                        != LXB_CSS_FLOAT_SNAP_INLINE as ::core::ffi::c_int
                            as lxb_css_float_type_t
                    {
                        return lxb_css_parser_failed(parser);
                    }
                    (*fp).snap_type = type_0 as lxb_css_float_type_t;
                }
                271 => {
                    (*fp).snap_type = type_0 as lxb_css_float_type_t;
                }
                _ => return lxb_css_parser_failed(parser),
            }
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                lxb_css_syntax_parser_consume(parser);
                return lxb_css_parser_success(parser);
            }
            return lxb_css_parser_failed(parser);
        } else {
            return lxb_css_parser_failed(parser)
        }
    } else {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            4 => {}
            1 | 2 | 3 | 45 | 46 | 43 | 44 | 268 | 272 | 47 | 48 | 24 | 25 | 31 => {}
            _ => return lxb_css_parser_failed(parser),
        }
        (*fp).type_0 = type_0 as lxb_css_float_type_t;
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_parser_success(parser);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_clear(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 43 | 44 | 45 | 46 | 47 | 48 | 24 | 25 | 31 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.clear).type_0 = type_0 as lxb_css_clear_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_float_defer(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fd: *mut lxb_css_property_float_defer_t = (*declar).u.float_defer;
    res = lxb_css_property_state_integer(parser, token, &raw mut (*fd).integer);
    if res {
        (*fd).type_0 = LXB_CSS_FLOAT_DEFER__INTEGER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 27 | 31 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*fd).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_float_offset(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fo: *mut lxb_css_property_float_offset_t = (*declar).u.float_offset;
    res = lxb_css_property_state_length_percentage(
        parser,
        token,
        fo as *mut lxb_css_value_length_percentage_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*fo).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_wrap_flow(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 | 364 | 269 | 270 | 365 | 366 | 367 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.wrap_flow).type_0 = type_0 as lxb_css_wrap_flow_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_wrap_through(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 266 | 31 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.wrap_through).type_0 = type_0 as lxb_css_wrap_through_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_direction(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 260 | 261 | 262 | 263 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.flex_direction).type_0 = type_0 as lxb_css_flex_direction_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_wrap(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 265 | 266 | 267 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.flex_wrap).type_0 = type_0 as lxb_css_flex_wrap_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_flow(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut ff: *mut lxb_css_property_flex_flow_t = (*declar).u.flex_flow;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 260 | 261 | 262 | 263 => {
            (*ff).type_direction = type_0 as lxb_css_flex_direction_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                265 | 266 | 267 => {
                    (*ff).wrap = type_0 as lxb_css_flex_wrap_type_t;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        265 | 266 | 267 => {
            (*ff).wrap = type_0 as lxb_css_flex_wrap_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return lxb_css_parser_success(parser);
            }
            type_0 = lxb_css_value_by_name(
                (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                (*(token as *mut lxb_css_syntax_token_ident_t)).length,
            );
            match type_0 {
                260 | 261 | 262 | 263 => {
                    (*ff).type_direction = type_0 as lxb_css_flex_direction_type_t;
                }
                _ => return lxb_css_parser_failed(parser),
            }
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[inline]
unsafe extern "C" fn lxb_css_property_state_flex_grow_shrink(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut flex: *mut lxb_css_property_flex_t,
) -> bool {
    let mut res: bool = false;
    res = lxb_css_property_state_number(parser, token, &raw mut (*flex).grow.number);
    if !res {
        return false_0 != 0;
    }
    (*flex).grow.type_0 = LXB_CSS_FLEX_GROW__NUMBER as ::core::ffi::c_int
        as lxb_css_value_type_t;
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token_wo_ws(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    res = lxb_css_property_state_number(parser, token, &raw mut (*flex).shrink.number);
    if res {
        (*flex).shrink.type_0 = LXB_CSS_FLEX_SHRINK__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_css_property_state_flex_grow_basis(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut flex: *mut lxb_css_property_flex_t,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    res = lxb_css_property_state_width_handler(
        parser,
        token,
        &raw mut (*flex).basis as *mut lxb_css_property_width_t,
    );
    if res {
        return true_0 != 0;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    if type_0 == LXB_CSS_FLEX_BASIS_CONTENT as ::core::ffi::c_int as lxb_css_value_type_t
    {
        (*flex).basis.type_0 = type_0;
        lxb_css_syntax_parser_consume(parser);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut flex: *mut lxb_css_property_flex_t = (*declar).u.flex;
    res = lxb_css_property_state_flex_grow_shrink(parser, token, flex);
    if res {
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        res = lxb_css_property_state_flex_grow_basis(parser, token, flex);
        if !res
            && (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*flex).basis.type_0 = LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as lxb_css_value_type_t;
            (*flex).basis.u.length.num = (*flex).grow.number.num;
            (*flex).basis.u.length.unit = LXB_CSS_UNIT__UNDEF;
            (*flex).basis.u.length.is_float = (*flex).grow.number.is_float;
            (*flex).grow.type_0 = LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_value_type_t;
            if (*flex).shrink.type_0
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
            {
                (*flex).grow = (*flex).shrink as lxb_css_property_flex_grow_t;
                (*flex).shrink.type_0 = LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                    as lxb_css_value_type_t;
                res = lxb_css_property_state_number(
                    parser,
                    token,
                    &raw mut (*flex).shrink.number,
                );
                if res {
                    (*flex).shrink.type_0 = LXB_CSS_FLEX_SHRINK__NUMBER
                        as ::core::ffi::c_int as lxb_css_value_type_t;
                }
                return lxb_css_parser_success(parser);
            } else {
                res = lxb_css_property_state_flex_grow_shrink(parser, token, flex);
                if !res {
                    return lxb_css_parser_failed(parser);
                }
            }
        }
        return lxb_css_parser_success(parser);
    } else {
        res = lxb_css_property_state_flex_grow_basis(parser, token, flex);
        if res {
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            lxb_css_property_state_flex_grow_shrink(parser, token, flex);
            return lxb_css_parser_success(parser);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return lxb_css_parser_failed(parser);
        }
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            4 => {}
            1 | 2 | 3 | 31 => {}
            _ => return lxb_css_parser_failed(parser),
        }
        (*flex).type_0 = type_0 as lxb_css_flex_type_t;
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_parser_success(parser);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_grow(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fg: *mut lxb_css_property_flex_grow_t = (*declar).u.flex_grow;
    res = lxb_css_property_state_number(parser, token, &raw mut (*fg).number);
    if res {
        if (*fg).number.num < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return lxb_css_parser_failed(parser);
        }
        (*fg).type_0 = LXB_CSS_FLEX_GROW__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*fg).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_shrink(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fs: *mut lxb_css_property_flex_grow_t = (*declar).u.flex_shrink
        as *mut lxb_css_property_flex_grow_t;
    res = lxb_css_property_state_number(parser, token, &raw mut (*fs).number);
    if res {
        if (*fs).number.num < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return lxb_css_parser_failed(parser);
        }
        (*fs).type_0 = LXB_CSS_FLEX_SHRINK__NUMBER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*fs).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_flex_basis(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut fb: *mut lxb_css_property_flex_basis_t = (*declar).u.flex_basis;
    res = lxb_css_property_state_width_handler(
        parser,
        token,
        fb as *mut lxb_css_property_width_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 259 => {
            (*fb).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_justify_content(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 5 | 6 | 7 | 8 | 9 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.justify_content).type_0 = type_0 as lxb_css_justify_content_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_align_items(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 5 | 6 | 7 | 11 | 10 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.align_items).type_0 = type_0 as lxb_css_align_items_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_align_self(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 | 5 | 6 | 7 | 11 | 10 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.align_self).type_0 = type_0 as lxb_css_align_self_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_align_content(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 5 | 6 | 7 | 8 | 9 | 10 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.align_content).type_0 = type_0 as lxb_css_align_content_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_dominant_baseline(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 258 | 19 => {
            (*(*declar).u.dominant_baseline).type_0 = type_0
                as lxb_css_dominant_baseline_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_alignment_baseline_h(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ab: *mut lxb_css_property_alignment_baseline_t,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        11 | 13 | 14 | 15 | 16 | 17 | 18 | 19 => {
            (*ab).type_0 = type_0 as lxb_css_alignment_baseline_type_t;
            lxb_css_syntax_parser_consume(parser);
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_baseline_shift_h(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut bs: *mut lxb_css_property_baseline_shift_t,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    res = lxb_css_property_state_length_percentage(
        parser,
        token,
        bs as *mut lxb_css_value_length_percentage_t,
    );
    if res {
        return true_0 != 0;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        22 | 23 | 24 | 7 | 25 => {
            (*bs).type_0 = type_0;
            lxb_css_syntax_parser_consume(parser);
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_vertical_align(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut maps: uint8_t = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut va: *mut lxb_css_property_vertical_align_t = (*declar).u.vertical_align;
    maps = 0 as uint8_t;
    loop {
        res = lxb_css_property_state_alignment_baseline_h(
            parser,
            token,
            &raw mut (*va).alignment,
        );
        if res {
            if maps as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
            {
                return lxb_css_parser_failed(parser);
            }
            maps = (maps as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t;
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            res = lxb_css_property_state_baseline_shift_h(
                parser,
                token,
                &raw mut (*va).shift,
            );
            if res {
                if maps as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
                {
                    return lxb_css_parser_failed(parser);
                }
                maps = (maps as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t;
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
            }
        } else {
            res = lxb_css_property_state_baseline_shift_h(
                parser,
                token,
                &raw mut (*va).shift,
            );
            if res {
                if maps as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
                {
                    return lxb_css_parser_failed(parser);
                }
                maps = (maps as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t;
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
                res = lxb_css_property_state_alignment_baseline_h(
                    parser,
                    token,
                    &raw mut (*va).alignment,
                );
                if res {
                    if maps as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
                    {
                        return lxb_css_parser_failed(parser);
                    }
                    maps = (maps as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        as uint8_t;
                    token = lxb_css_syntax_parser_token_wo_ws(parser);
                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                        return lxb_css_parser_memory_fail(parser);
                    }
                }
            }
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::value_is_nonzero(maps as ::core::ffi::c_int) {
                return lxb_css_parser_success(parser);
            }
            return lxb_css_parser_failed(parser);
        }
        if maps as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int != 0
        {
            return lxb_css_parser_failed(parser);
        }
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 | 26 | 27 => {
                (*va).type_0 = type_0 as lxb_css_vertical_align_type_t;
            }
            _ => return lxb_css_parser_failed(parser),
        }
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token_wo_ws(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_memory_fail(parser);
        }
        maps = ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint8_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_baseline_source(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 12 | 26 | 27 => {
            (*(*declar).u.baseline_source).type_0 = type_0
                as lxb_css_baseline_source_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_alignment_baseline(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 11 | 13 | 14 | 15 | 16 | 17 | 18 | 19 => {
            (*(*declar).u.alignment_baseline).type_0 = type_0
                as lxb_css_alignment_baseline_type_t;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_baseline_shift(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_length_percentage(
        parser,
        token,
        (*declar).u.baseline_shift as *mut lxb_css_value_length_percentage_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 22 | 23 | 24 | 7 | 25 => {
            (*(*declar).u.baseline_shift).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_line_height(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_number_length_percentage(
        parser,
        token,
        (*declar).u.line_height as *mut lxb_css_value_number_length_percentage_t,
    );
    if res {
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 | 298 => {
            (*(*declar).u.line_height).type_0 = type_0;
        }
        _ => return lxb_css_parser_failed(parser),
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_z_index(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    res = lxb_css_property_state_integer(
        parser,
        token,
        &raw mut (*(*declar).u.z_index).integer,
    );
    if res {
        (*(*declar).u.z_index).type_0 = LXB_CSS_VALUE__INTEGER as ::core::ffi::c_int
            as lxb_css_value_type_t;
        return lxb_css_parser_success(parser);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 12 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.line_height).type_0 = type_0;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_direction(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 229 | 230 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.direction).type_0 = type_0 as lxb_css_direction_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_unicode_bidi(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 298 | 352 | 353 | 354 | 355 | 356 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.unicode_bidi).type_0 = type_0 as lxb_css_unicode_bidi_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_writing_mode(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 368 | 369 | 370 | 371 | 372 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.writing_mode).type_0 = type_0 as lxb_css_writing_mode_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_orientation(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 343 | 344 | 345 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_orientation).type_0 = type_0 as lxb_css_text_orientation_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_combine_upright(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut tcu: *mut lxb_css_property_text_combine_upright_t = (*declar)
        .u
        .text_combine_upright;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 31 | 333 => {}
        334 => {
            (*tcu).type_0 = type_0 as lxb_css_text_combine_upright_type_t;
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token_wo_ws(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_memory_fail(parser);
            }
            res = lxb_css_property_state_integer(parser, token, &raw mut (*tcu).digits);
            if res {
                if (*tcu).digits.num != 2 as ::core::ffi::c_long
                    && (*tcu).digits.num != 4 as ::core::ffi::c_long
                {
                    return lxb_css_parser_failed(parser);
                }
            }
            return lxb_css_parser_success(parser);
        }
        _ => return lxb_css_parser_failed(parser),
    }
    (*tcu).type_0 = type_0 as lxb_css_text_combine_upright_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_overflow_x(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 321 | 32 | 322 | 323 | 12 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.overflow_x).type_0 = type_0 as lxb_css_overflow_x_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_overflow_y(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_overflow_x(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_overflow_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_overflow_x(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_overflow_inline(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_overflow_x(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_overflow(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 322 | 346 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_overflow).type_0 = type_0 as lxb_css_text_overflow_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration_line_h(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut tdl: *mut lxb_css_property_text_decoration_line_t,
) -> lxb_status_t {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_STATUS_NEXT as ::core::ffi::c_int as lxb_status_t;
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        31 => {
            (*tdl).type_0 = type_0 as lxb_css_text_decoration_line_type_t;
            lxb_css_syntax_parser_consume(parser);
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        _ => {
            loop {
                match type_0 {
                    335 => {
                        if (*tdl).underline
                            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                as lxb_css_text_decoration_line_type_t
                        {
                            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
                        }
                        (*tdl).underline = type_0 as lxb_css_text_decoration_line_type_t;
                    }
                    336 => {
                        if (*tdl).overline
                            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                as lxb_css_text_decoration_line_type_t
                        {
                            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
                        }
                        (*tdl).overline = type_0 as lxb_css_text_decoration_line_type_t;
                    }
                    337 => {
                        if (*tdl).line_through
                            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                as lxb_css_text_decoration_line_type_t
                        {
                            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
                        }
                        (*tdl).line_through = type_0
                            as lxb_css_text_decoration_line_type_t;
                    }
                    338 => {
                        if (*tdl).blink
                            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                                as lxb_css_text_decoration_line_type_t
                        {
                            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
                        }
                        (*tdl).blink = type_0 as lxb_css_text_decoration_line_type_t;
                    }
                    _ => {
                        break;
                    }
                }
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                type_0 = lxb_css_value_by_name(
                    (*(token as *mut lxb_css_syntax_token_ident_t)).data,
                    (*(token as *mut lxb_css_syntax_token_ident_t)).length,
                );
            }
            if (*tdl).underline
                != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                    as lxb_css_text_decoration_line_type_t
                || (*tdl).overline
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_decoration_line_type_t
                || (*tdl).line_through
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_decoration_line_type_t
                || (*tdl).blink
                    != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                        as lxb_css_text_decoration_line_type_t
            {
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            return LXB_STATUS_NEXT as ::core::ffi::c_int as lxb_status_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration_line(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut status: lxb_status_t = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut tdl: *mut lxb_css_property_text_decoration_line_t = (*declar)
        .u
        .text_decoration_line;
    status = lxb_css_property_state_text_decoration_line_h(parser, token, tdl);
    if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_success(parser)
    } else if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_failed(parser)
    } else if status != LXB_STATUS_NEXT as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_memory_fail(parser)
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        1 | 2 | 3 | 4 => {
            (*tdl).type_0 = type_0 as lxb_css_text_decoration_line_type_t;
            lxb_css_syntax_parser_consume(parser);
            return lxb_css_parser_success(parser);
        }
        _ => return lxb_css_parser_failed(parser),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration_style_h(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut tds: *mut lxb_css_property_text_decoration_style_t,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        35 | 36 | 33 | 34 | 339 => {
            (*tds).type_0 = type_0 as lxb_css_text_decoration_style_type_t;
            lxb_css_syntax_parser_consume(parser);
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration_style(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    type_0 = lxb_css_value_by_name(
        (*(token as *mut lxb_css_syntax_token_ident_t)).data,
        (*(token as *mut lxb_css_syntax_token_ident_t)).length,
    );
    match type_0 {
        4 => {}
        1 | 2 | 3 | 35 | 36 | 33 | 34 | 339 => {}
        _ => return lxb_css_parser_failed(parser),
    }
    (*(*declar).u.text_decoration_style).type_0 = type_0
        as lxb_css_text_decoration_style_type_t;
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration_color(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_property_state_color(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_state_text_decoration(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut res: bool = false;
    let mut line: bool = false;
    let mut style: bool = false;
    let mut color: bool = false;
    let mut status: lxb_status_t = 0;
    let mut type_0: lxb_css_value_type_t = 0;
    let mut declar: *mut lxb_css_rule_declaration_t = ctx
        as *mut lxb_css_rule_declaration_t;
    let mut td: *mut lxb_css_property_text_decoration_t = (*declar).u.text_decoration;
    if !((*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        type_0 = lxb_css_value_by_name(
            (*(token as *mut lxb_css_syntax_token_ident_t)).data,
            (*(token as *mut lxb_css_syntax_token_ident_t)).length,
        );
        match type_0 {
            1 | 2 | 3 | 4 => {
                (*td).line.type_0 = type_0 as lxb_css_text_decoration_line_type_t;
                lxb_css_syntax_parser_consume(parser);
                return lxb_css_parser_success(parser);
            }
            _ => {}
        }
    }
    line = false_0 != 0;
    style = false_0 != 0;
    color = false_0 != 0;
    let mut i: size_t = 0 as size_t;
    while i < 3 as size_t {
        if !line {
            status = lxb_css_property_state_text_decoration_line_h(
                parser,
                token,
                &raw mut (*td).line,
            );
            if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
                line = true_0 != 0;
            } else if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
                return lxb_css_parser_failed(parser)
            } else if status != LXB_STATUS_NEXT as ::core::ffi::c_int as lxb_status_t {
                return lxb_css_parser_memory_fail(parser)
            }
        }
        if !style {
            res = lxb_css_property_state_text_decoration_style_h(
                parser,
                token,
                &raw mut (*td).style,
            );
            if res {
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
                style = true_0 != 0;
            }
        }
        if !color {
            res = lxb_css_property_state_color_handler(
                parser,
                token,
                &raw mut (*td).color as *mut lxb_css_value_color_t,
                &raw mut status,
            );
            if res {
                token = lxb_css_syntax_parser_token_wo_ws(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_memory_fail(parser);
                }
                color = true_0 != 0;
            } else if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return lxb_css_parser_failed(parser)
            }
        }
        i = i.wrapping_add(1);
    }
    if !line && !style && !color {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
pub const __LONG_MAX__: ::core::ffi::c_long = ::core::ffi::c_long::MAX;
