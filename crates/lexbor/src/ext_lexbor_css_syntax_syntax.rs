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
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_syntax_parser_run(parser: *mut lxb_css_parser_t) -> lxb_status_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_syntax_parser_list_rules_push(
        parser: *mut lxb_css_parser_t,
        list_rules: *const lxb_css_syntax_cb_list_rules_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_at_rule_push(
        parser: *mut lxb_css_parser_t,
        at_rule: *const lxb_css_syntax_cb_at_rule_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
        nested: bool,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_qualified_push(
        parser: *mut lxb_css_parser_t,
        qualified: *const lxb_css_syntax_cb_qualified_rule_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
        nested: bool,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_block_push(
        parser: *mut lxb_css_parser_t,
        block: *const lxb_css_syntax_cb_block_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_declarations_push(
        parser: *mut lxb_css_parser_t,
        declr: *const lxb_css_syntax_cb_declarations_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
        name_validate: bool,
        nested: bool,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_components_push(
        parser: *mut lxb_css_parser_t,
        comp: *const lxb_css_syntax_cb_components_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        stop: lxb_css_syntax_token_type_t,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_function_push(
        parser: *mut lxb_css_parser_t,
        func: *const lxb_css_syntax_cb_function_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_rule_list_destroy(
        list: *mut lxb_css_rule_list_t,
        self_destroy: bool,
    ) -> *mut lxb_css_rule_list_t;
    fn lxb_css_rule_declaration_list_destroy(
        list: *mut lxb_css_rule_declaration_list_t,
        self_destroy: bool,
    ) -> *mut lxb_css_rule_declaration_list_t;
    fn lxb_css_parser_clean(parser: *mut lxb_css_parser_t);
    static lexbor_str_res_ansi_replacement_character: [lxb_char_t; 4];
    static lexbor_str_res_map_hex: [lxb_char_t; 256];
    static mut lexbor_str_res_char_to_two_hex_value_lowercase: [*const ::core::ffi::c_char; 257];
    static lxb_css_syntax_res_name_map: [lxb_char_t; 256];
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
pub struct lxb_css_rule_list {
    pub rule: lxb_css_rule_t,
    pub first: *mut lxb_css_rule_t,
    pub last: *mut lxb_css_rule_t,
}
pub type lxb_css_rule_list_t = lxb_css_rule_list;
pub type lxb_css_rule_declaration_list_t = lxb_css_rule_declaration_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_rule_declaration_list {
    pub rule: lxb_css_rule_t,
    pub first: *mut lxb_css_rule_t,
    pub last: *mut lxb_css_rule_t,
    pub count: size_t,
}
static mut str_s: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_s_0: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_dk: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ds: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_dks: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn lxb_css_parser_is_running(
    mut parser: *mut lxb_css_parser_t,
) -> bool {
    return (*parser).stage as ::core::ffi::c_uint
        == LXB_CSS_PARSER_RUN as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn lxb_css_parser_buffer_set(
    mut parser: *mut lxb_css_parser_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) {
    lxb_css_syntax_tokenizer_buffer_set((*parser).tkz, data, length);
}
static mut lxb_css_syntax_str_ws: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parse_list_rules(
    mut parser: *mut lxb_css_parser_t,
    mut cb: *const lxb_css_syntax_cb_list_rules_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_css_rule_list_t {
    let mut list: *mut lxb_css_rule_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_list_t,
    >();
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if lxb_css_parser_is_running(parser) {
        (*parser).status = LXB_STATUS_ERROR_WRONG_STAGE as ::core::ffi::c_int
            as lxb_status_t;
        return ::core::ptr::null_mut::<lxb_css_rule_list_t>();
    }
    lxb_css_parser_clean(parser);
    lxb_css_parser_buffer_set(parser, data, length);
    list = lxb_css_rule_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
    } else {
        rule = lxb_css_syntax_parser_list_rules_push(
            parser,
            cb,
            None,
            list as *mut ::core::ffi::c_void,
            LXB_CSS_SYNTAX_TOKEN_UNDEF,
        );
        if php_zend_type_core::ptr_is_present(rule.is_null()) {
            (*(*parser).tkz).with_comment = false_0 != 0;
            (*parser).stage = LXB_CSS_PARSER_RUN;
            (*parser).status = lxb_css_syntax_parser_run(parser);
            if !((*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            {
                (*parser).stage = LXB_CSS_PARSER_END;
                return list;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(list.is_null()) {
        lxb_css_rule_list_destroy(list, true_0 != 0);
    }
    (*parser).stage = LXB_CSS_PARSER_END;
    return ::core::ptr::null_mut::<lxb_css_rule_list_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_parse_declarations(
    mut parser: *mut lxb_css_parser_t,
    mut cb: *const lxb_css_syntax_cb_declarations_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_css_rule_declaration_list_t {
    let mut list: *mut lxb_css_rule_declaration_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_declaration_list_t,
    >();
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    if lxb_css_parser_is_running(parser) {
        (*parser).status = LXB_STATUS_ERROR_WRONG_STAGE as ::core::ffi::c_int
            as lxb_status_t;
        return ::core::ptr::null_mut::<lxb_css_rule_declaration_list_t>();
    }
    lxb_css_parser_clean(parser);
    lxb_css_parser_buffer_set(parser, data, length);
    list = lxb_css_rule_declaration_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        (*parser).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
    } else {
        rule = lxb_css_syntax_parser_declarations_push(
            parser,
            cb,
            None,
            list as *mut ::core::ffi::c_void,
            LXB_CSS_SYNTAX_TOKEN_UNDEF,
            true_0 != 0,
            false_0 != 0,
        );
        if php_zend_type_core::ptr_is_present(rule.is_null()) {
            (*(*parser).tkz).with_comment = false_0 != 0;
            (*parser).stage = LXB_CSS_PARSER_RUN;
            (*parser).status = lxb_css_syntax_parser_run(parser);
            if !((*parser).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
            {
                (*parser).stage = LXB_CSS_PARSER_END;
                return list;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(list.is_null()) {
        lxb_css_rule_declaration_list_destroy(list, true_0 != 0);
    }
    (*parser).stage = LXB_CSS_PARSER_END;
    return ::core::ptr::null_mut::<lxb_css_rule_declaration_list_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_list_rules(
    mut parser: *mut lxb_css_parser_t,
    mut list_rules: *const lxb_css_syntax_cb_list_rules_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    return lxb_css_syntax_parser_list_rules_push(parser, list_rules, back, ctx, stop);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_at_rule(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut at_rule: *const lxb_css_syntax_cb_at_rule_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_AT_KEYWORD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
    }
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
        && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        (*parser).types_pos = (*parser)
            .types_pos
            .offset(-(1 as ::core::ffi::c_int as isize));
        (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_syntax_parser_at_rule_push(
        parser,
        at_rule,
        back,
        ctx,
        stop,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_qualified_rule(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut qualified: *const lxb_css_syntax_cb_qualified_rule_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut type_0: lxb_css_syntax_token_type_t = LXB_CSS_SYNTAX_TOKEN_UNDEF;
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RS_BRACKET;
            }
            2 | 23 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS;
            }
            25 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RC_BRACKET;
            }
            _ => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_UNDEF;
            }
        }
        if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint
        {
            (*parser).types_pos = (*parser)
                .types_pos
                .offset(-(1 as ::core::ffi::c_int as isize));
            (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
        }
    }
    return lxb_css_syntax_parser_qualified_push(
        parser,
        qualified,
        back,
        ctx,
        stop,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut block: *const lxb_css_syntax_cb_block_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_css_syntax_rule_t {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_LC_BRACKET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
    }
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
        && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_RC_BRACKET as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        (*parser).types_pos = (*parser)
            .types_pos
            .offset(-(1 as ::core::ffi::c_int as isize));
        (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_syntax_parser_block_push(parser, block, back, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_declarations(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut declr: *const lxb_css_syntax_cb_declarations_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut type_0: lxb_css_syntax_token_type_t = LXB_CSS_SYNTAX_TOKEN_UNDEF;
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RS_BRACKET;
            }
            2 | 23 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS;
            }
            25 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RC_BRACKET;
            }
            _ => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_UNDEF;
            }
        }
        if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint
        {
            (*parser).types_pos = (*parser)
                .types_pos
                .offset(-(1 as ::core::ffi::c_int as isize));
            (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
        }
    }
    return lxb_css_syntax_parser_declarations_push(
        parser,
        declr,
        back,
        ctx,
        stop,
        true_0 != 0,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_components(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut comp: *const lxb_css_syntax_cb_components_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut stop: lxb_css_syntax_token_type_t,
) -> *mut lxb_css_syntax_rule_t {
    let mut type_0: lxb_css_syntax_token_type_t = LXB_CSS_SYNTAX_TOKEN_UNDEF;
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
    {
        match (*token).type_0 as ::core::ffi::c_uint {
            21 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RS_BRACKET;
            }
            2 | 23 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS;
            }
            25 => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_RC_BRACKET;
            }
            _ => {
                type_0 = LXB_CSS_SYNTAX_TOKEN_UNDEF;
            }
        }
        if *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint
        {
            (*parser).types_pos = (*parser)
                .types_pos
                .offset(-(1 as ::core::ffi::c_int as isize));
            (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
        }
    }
    return lxb_css_syntax_parser_components_push(parser, comp, back, ctx, stop);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_consume_function(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut func: *const lxb_css_syntax_cb_function_t,
    mut back: lxb_css_parser_state_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_css_syntax_rule_t {
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null_mut::<lxb_css_syntax_rule_t>();
    }
    if (*parser).rules > (*parser).rules_begin && (*(*parser).rules).deep != 0 as size_t
        && *(*parser).types_pos.offset(-(1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        (*parser).types_pos = (*parser)
            .types_pos
            .offset(-(1 as ::core::ffi::c_int as isize));
        (*(*parser).rules).deep = (*(*parser).rules).deep.wrapping_sub(1 as size_t);
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_syntax_parser_function_push(parser, func, back, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_stack_expand(
    mut parser: *mut lxb_css_parser_t,
    mut count: size_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut cur_len: size_t = 0;
    let mut size: size_t = 0;
    let mut p: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    cur_len = (*parser).rules.offset_from((*parser).rules_begin) as ::core::ffi::c_long
        as size_t;
    length = cur_len.wrapping_add(count).wrapping_add(1024 as size_t);
    size = length
        .wrapping_mul(::core::mem::size_of::<lxb_css_syntax_rule_t>() as size_t);
    p = lexbor_realloc((*parser).rules_begin as *mut ::core::ffi::c_void, size)
        as *mut lxb_css_syntax_rule_t;
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*parser).rules_begin = p;
    (*parser).rules_end = p.offset(length as isize);
    (*parser).rules = p.offset(cur_len as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_codepoint_to_ascii(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut cp: lxb_codepoint_t,
) {
    if php_zend_type_core::value_is_zero(cp) || cp > 0x10ffff as lxb_codepoint_t
        || cp >= 0xd800 as lxb_codepoint_t && cp <= 0xdfff as lxb_codepoint_t
    {
        memcpy(
            (*tkz).pos as *mut ::core::ffi::c_void,
            &raw const lexbor_str_res_ansi_replacement_character as *const lxb_char_t
                as *const ::core::ffi::c_void,
            3 as size_t,
        );
        (*tkz).pos = (*tkz).pos.offset(3 as ::core::ffi::c_int as isize);
        *(*tkz).pos = '\0' as i32 as lxb_char_t;
        return;
    }
    let mut data: *mut lxb_char_t = (*tkz).pos;
    if cp <= 0x7f as lxb_codepoint_t {
        *data.offset(0 as ::core::ffi::c_int as isize) = cp as lxb_char_t;
        (*tkz).pos = (*tkz).pos.offset(1 as ::core::ffi::c_int as isize);
    } else if cp <= 0x7ff as lxb_codepoint_t {
        *data.offset(0 as ::core::ffi::c_int as isize) = (0xc0 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int) as ::core::ffi::c_char as lxb_char_t;
        *data.offset(1 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp & 0x3f as lxb_codepoint_t) as ::core::ffi::c_char as lxb_char_t;
        (*tkz).pos = (*tkz).pos.offset(2 as ::core::ffi::c_int as isize);
    } else if cp <= 0xffff as lxb_codepoint_t {
        *data.offset(0 as ::core::ffi::c_int as isize) = (0xe0 as lxb_codepoint_t
            | cp >> 12 as ::core::ffi::c_int) as ::core::ffi::c_char as lxb_char_t;
        *data.offset(1 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t)
            as ::core::ffi::c_char as lxb_char_t;
        *data.offset(2 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp & 0x3f as lxb_codepoint_t) as ::core::ffi::c_char as lxb_char_t;
        (*tkz).pos = (*tkz).pos.offset(3 as ::core::ffi::c_int as isize);
    } else if cp <= 0x1fffff as lxb_codepoint_t {
        *data.offset(0 as ::core::ffi::c_int as isize) = (0xf0 as lxb_codepoint_t
            | cp >> 18 as ::core::ffi::c_int) as ::core::ffi::c_char as lxb_char_t;
        *data.offset(1 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp >> 12 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t)
            as ::core::ffi::c_char as lxb_char_t;
        *data.offset(2 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t)
            as ::core::ffi::c_char as lxb_char_t;
        *data.offset(3 as ::core::ffi::c_int as isize) = (0x80 as lxb_codepoint_t
            | cp & 0x3f as lxb_codepoint_t) as ::core::ffi::c_char as lxb_char_t;
        (*tkz).pos = (*tkz).pos.offset(4 as ::core::ffi::c_int as isize);
    }
    *(*tkz).pos = '\0' as i32 as lxb_char_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_ident_serialize(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ch: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut hex_map: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
        *const ::core::ffi::c_char,
    >();
    let mut p: *const lxb_char_t = data;
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    end = data.offset(length as isize);
    hex_map = &raw mut lexbor_str_res_char_to_two_hex_value_lowercase
        as *mut *const ::core::ffi::c_char;
    while p < end {
        ch = *p;
        if lxb_css_syntax_res_name_map[ch as usize] as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                data as *mut lxb_char_t,
                p.offset_from(data) as ::core::ffi::c_long as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect("non-null function pointer")(str_s.data, str_s.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(*hex_map.offset(ch as isize) as *mut lxb_char_t, 2 as size_t, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            p = p.offset(1);
            data = p;
            if p < end
                && lexbor_str_res_map_hex[*p as usize] as ::core::ffi::c_int
                    != 0xff as ::core::ffi::c_int
            {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(lxb_css_syntax_str_ws.data, lxb_css_syntax_str_ws.length, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
        } else {
            p = p.offset(1);
        }
    }
    if data < p {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            data as *mut lxb_char_t,
            p.offset_from(data) as ::core::ffi::c_long as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_string_serialize(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ch: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut hex_map: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
        *const ::core::ffi::c_char,
    >();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = data;
    end = data.offset(length as isize);
    hex_map = &raw mut lexbor_str_res_char_to_two_hex_value_lowercase
        as *mut *const ::core::ffi::c_char;
    status = cb.expect("non-null function pointer")(str_dk.data, str_dk.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    while p < end {
        ch = *p;
        if lxb_css_syntax_res_name_map[ch as usize] as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            match ch as ::core::ffi::c_int {
                92 => {
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        data as *mut lxb_char_t,
                        p.offset_from(data) as ::core::ffi::c_long as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(str_ds.data, str_ds.length, ctx);
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                }
                34 => {
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        data as *mut lxb_char_t,
                        p.offset_from(data) as ::core::ffi::c_long as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(str_dks.data, str_dks.length, ctx);
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                }
                10 | 9 | 13 => {
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        data as *mut lxb_char_t,
                        p.offset_from(data) as ::core::ffi::c_long as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(str_s_0.data, str_s_0.length, ctx);
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        *hex_map.offset(ch as isize) as *mut lxb_char_t,
                        2 as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    p = p.offset(1);
                    if p < end
                        && lexbor_str_res_map_hex[*p as usize] as ::core::ffi::c_int
                            != 0xff as ::core::ffi::c_int
                    {
                        status = cb
                            .expect(
                                "non-null function pointer",
                            )(
                            lxb_css_syntax_str_ws.data,
                            lxb_css_syntax_str_ws.length,
                            ctx,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return status;
                        }
                    }
                    data = p;
                    continue;
                }
                _ => {
                    p = p.offset(1);
                    continue;
                }
            }
            p = p.offset(1);
            data = p;
        } else {
            p = p.offset(1);
        }
    }
    if data < p {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            data as *mut lxb_char_t,
            p.offset_from(data) as ::core::ffi::c_long as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    status = cb.expect("non-null function pointer")(str_dk.data, str_dk.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_ident_or_string_serialize(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = data;
    end = data.offset(length as isize);
    while p < end {
        let fresh0 = p;
        p = p.offset(1);
        if lxb_css_syntax_res_name_map[*fresh0 as usize] as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            return lxb_css_syntax_string_serialize(data, length, cb, ctx);
        }
    }
    return cb.expect("non-null function pointer")(data, length, ctx);
}
unsafe extern "C" fn run_static_initializers() {
    str_s = lexbor_str_t {
        data: b"\\\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_css_syntax_str_ws = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_s_0 = lexbor_str_t {
        data: b"\\\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_dk = lexbor_str_t {
        data: b"\"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ds = lexbor_str_t {
        data: b"\\\\\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_dks = lexbor_str_t {
        data: b"\\\"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
