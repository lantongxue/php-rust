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
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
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
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_free(
        dobject: *mut lexbor_dobject_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_memory_destroy(
        memory: *mut lxb_css_memory_t,
        self_destroy: bool,
    ) -> *mut lxb_css_memory_t;
    fn lxb_css_syntax_anb_serialize(
        anb: *mut lxb_css_syntax_anb_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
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
    fn lxb_css_selectors_state_pseudo_class_function_lexbor_contains(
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
pub type lxb_css_selector_destroy_f = Option<
    unsafe extern "C" fn(*mut lxb_css_selector_t, *mut lxb_css_memory_t) -> (),
>;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE: C2RustUnnamed_2 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE: C2RustUnnamed_2 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE: C2RustUnnamed_2 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL: C2RustUnnamed_2 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD: C2RustUnnamed_2 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL: C2RustUnnamed_2 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD: C2RustUnnamed_2 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT: C2RustUnnamed_2 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG: C2RustUnnamed_2 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS: C2RustUnnamed_2 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS: C2RustUnnamed_2 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR: C2RustUnnamed_2 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT: C2RustUnnamed_2 = 1;
pub type lxb_css_selector_serialize_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_selector_t,
        lexbor_serialize_cb_f,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selectors_pseudo_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub id: ::core::ffi::c_uint,
}
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_TARGET_TEXT: C2RustUnnamed_3 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SPELLING_ERROR: C2RustUnnamed_3 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_SELECTION: C2RustUnnamed_3 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_PLACEHOLDER: C2RustUnnamed_3 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_MARKER: C2RustUnnamed_3 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_INACTIVE_SELECTION: C2RustUnnamed_3 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_GRAMMAR_ERROR: C2RustUnnamed_3 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LINE: C2RustUnnamed_3 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_FIRST_LETTER: C2RustUnnamed_3 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BEFORE: C2RustUnnamed_3 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_BACKDROP: C2RustUnnamed_3 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT_AFTER: C2RustUnnamed_3 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__UNDEF: C2RustUnnamed_3 = 0;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_WARNING: C2RustUnnamed_1 = 41;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VISITED: C2RustUnnamed_1 = 40;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_VALID: C2RustUnnamed_1 = 39;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_USER_INVALID: C2RustUnnamed_1 = 38;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET_WITHIN: C2RustUnnamed_1 = 37;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_TARGET: C2RustUnnamed_1 = 36;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_SCOPE: C2RustUnnamed_1 = 35;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ROOT: C2RustUnnamed_1 = 34;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_REQUIRED: C2RustUnnamed_1 = 33;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_WRITE: C2RustUnnamed_1 = 32;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_READ_ONLY: C2RustUnnamed_1 = 31;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PLACEHOLDER_SHOWN: C2RustUnnamed_1 = 30;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_PAST: C2RustUnnamed_1 = 29;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OUT_OF_RANGE: C2RustUnnamed_1 = 28;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_OPTIONAL: C2RustUnnamed_1 = 27;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_OF_TYPE: C2RustUnnamed_1 = 26;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ONLY_CHILD: C2RustUnnamed_1 = 25;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LOCAL_LINK: C2RustUnnamed_1 = 24;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LINK: C2RustUnnamed_1 = 23;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_OF_TYPE: C2RustUnnamed_1 = 22;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_LAST_CHILD: C2RustUnnamed_1 = 21;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INVALID: C2RustUnnamed_1 = 20;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_INDETERMINATE: C2RustUnnamed_1 = 19;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_IN_RANGE: C2RustUnnamed_1 = 18;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_HOVER: C2RustUnnamed_1 = 17;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUTURE: C2RustUnnamed_1 = 16;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FULLSCREEN: C2RustUnnamed_1 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_WITHIN: C2RustUnnamed_1 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS_VISIBLE: C2RustUnnamed_1 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FOCUS: C2RustUnnamed_1 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_OF_TYPE: C2RustUnnamed_1 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FIRST_CHILD: C2RustUnnamed_1 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ENABLED: C2RustUnnamed_1 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_EMPTY: C2RustUnnamed_1 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DISABLED: C2RustUnnamed_1 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_DEFAULT: C2RustUnnamed_1 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CURRENT: C2RustUnnamed_1 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_CHECKED: C2RustUnnamed_1 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_BLANK: C2RustUnnamed_1 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ANY_LINK: C2RustUnnamed_1 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_ACTIVE: C2RustUnnamed_1 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__UNDEF: C2RustUnnamed_1 = 0;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS: C2RustUnnamed_2 = 6;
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
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__UNDEF: C2RustUnnamed_2 = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__LAST_ENTRY: C2RustUnnamed_1 = 42;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__LAST_ENTRY: C2RustUnnamed_2 = 15;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__LAST_ENTRY: C2RustUnnamed_3 = 13;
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
static mut lxb_selector_destroy_map: [lxb_css_selector_destroy_f; 10] = unsafe {
    [
        Some(
            lxb_css_selector_destroy_undef
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_any
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_any
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_id
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_id
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_attribute
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_undef
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_pseudo_class_function
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_undef
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
        Some(
            lxb_css_selector_destroy_pseudo_element_function
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    *mut lxb_css_memory_t,
                ) -> (),
        ),
    ]
};
static mut lxb_selector_serialize_map: [lxb_css_selector_serialize_f; 10] = unsafe {
    [
        Some(
            lxb_css_selector_serialize_undef
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_any
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_any
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_id
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_class
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_attribute
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_pseudo_class
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_pseudo_class_function
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_pseudo_element
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        Some(
            lxb_css_selector_serialize_pseudo_element_function
                as unsafe extern "C" fn(
                    *mut lxb_css_selector_t,
                    lexbor_serialize_cb_f,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
    ]
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_create(
    mut list: *mut lxb_css_selector_list_t,
) -> *mut lxb_css_selector_t {
    let mut selector: *mut lxb_css_selector_t = lexbor_dobject_calloc(
        (*(*list).memory).objs,
    ) as *mut lxb_css_selector_t;
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_selector_t>();
    }
    (*selector).list = list;
    return selector;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_destroy(
    mut selector: *mut lxb_css_selector_t,
) {
    let mut memory: *mut lxb_css_memory_t = ::core::ptr::null_mut::<lxb_css_memory_t>();
    if php_zend_type_core::ptr_is_present(selector.is_null()) {
        memory = (*(*selector).list).memory;
        lxb_selector_destroy_map[(*selector).type_0 as usize]
            .expect("non-null function pointer")(selector, memory);
        lexbor_dobject_free((*memory).objs, selector as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_destroy_chain(
    mut selector: *mut lxb_css_selector_t,
) {
    let mut next: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    while php_zend_type_core::ptr_is_present(selector.is_null()) {
        next = (*selector).next;
        lxb_css_selector_destroy(selector);
        selector = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_remove(mut selector: *mut lxb_css_selector_t) {
    if php_zend_type_core::ptr_is_present((*selector).next.is_null()) {
        (*(*selector).next).prev = (*selector).prev;
    }
    if php_zend_type_core::ptr_is_present((*selector).prev.is_null()) {
        (*(*selector).prev).next = (*selector).next;
    }
    if (*(*selector).list).first == selector {
        (*(*selector).list).first = (*selector).next;
    }
    if (*(*selector).list).last == selector {
        (*(*selector).list).last = (*selector).prev;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_create(
    mut mem: *mut lxb_css_memory_t,
) -> *mut lxb_css_selector_list_t {
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    list = lexbor_dobject_calloc((*mem).objs) as *mut lxb_css_selector_list_t;
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    }
    (*list).memory = mem;
    return list;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_remove(
    mut list: *mut lxb_css_selector_list_t,
) {
    if php_zend_type_core::ptr_is_present((*list).next.is_null()) {
        (*(*list).next).prev = (*list).prev;
    }
    if php_zend_type_core::ptr_is_present((*list).prev.is_null()) {
        (*(*list).prev).next = (*list).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_selectors_remove(
    mut selectors: *mut lxb_css_selectors_t,
    mut list: *mut lxb_css_selector_list_t,
) {
    lxb_css_selector_list_remove(list);
    if (*selectors).list == list {
        (*selectors).list = (*list).next;
    }
    if (*selectors).list_last == list {
        (*selectors).list_last = (*list).prev;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_destroy(
    mut list: *mut lxb_css_selector_list_t,
) {
    if php_zend_type_core::ptr_is_present(list.is_null()) {
        lxb_css_selector_destroy_chain((*list).first);
        lexbor_dobject_free((*(*list).memory).objs, list as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_destroy_chain(
    mut list: *mut lxb_css_selector_list_t,
) {
    let mut next: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    while php_zend_type_core::ptr_is_present(list.is_null()) {
        next = (*list).next;
        lxb_css_selector_list_destroy(list);
        list = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_destroy_memory(
    mut list: *mut lxb_css_selector_list_t,
) {
    if php_zend_type_core::ptr_is_present(list.is_null()) {
        lxb_css_memory_destroy((*list).memory, true_0 != 0);
    }
}
unsafe extern "C" fn lxb_css_selector_destroy_undef(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {}
unsafe extern "C" fn lxb_css_selector_destroy_any(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {
    if php_zend_type_core::ptr_is_present((*selector).ns.data.is_null()) {
        lexbor_mraw_free((*mem).mraw, (*selector).ns.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        lexbor_mraw_free((*mem).mraw, (*selector).name.data as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn lxb_css_selector_destroy_id(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        lexbor_mraw_free((*mem).mraw, (*selector).name.data as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn lxb_css_selector_destroy_attribute(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {
    if php_zend_type_core::ptr_is_present((*selector).ns.data.is_null()) {
        lexbor_mraw_free((*mem).mraw, (*selector).ns.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        lexbor_mraw_free((*mem).mraw, (*selector).name.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*selector).u.attribute.value.data.is_null()) {
        lexbor_mraw_free(
            (*mem).mraw,
            (*selector).u.attribute.value.data as *mut ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn lxb_css_selector_destroy_pseudo_class_function(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {
    let mut anbof: *mut lxb_css_selector_anb_of_t = ::core::ptr::null_mut::<
        lxb_css_selector_anb_of_t,
    >();
    let mut pseudo: *mut lxb_css_selector_pseudo_t = ::core::ptr::null_mut::<
        lxb_css_selector_pseudo_t,
    >();
    pseudo = &raw mut (*selector).u.pseudo;
    match (*pseudo).type_0 {
        3 | 4 => {
            lxb_css_selector_list_destroy_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
            );
        }
        7 => {
            lxb_css_selector_list_destroy_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
            );
        }
        8 | 9 | 10 | 11 | 12 | 13 => {
            anbof = (*pseudo).data as *mut lxb_css_selector_anb_of_t;
            if php_zend_type_core::ptr_is_present(anbof.is_null()) {
                lxb_css_selector_list_destroy_chain((*anbof).of);
                lexbor_mraw_free((*mem).mraw, anbof as *mut ::core::ffi::c_void);
            }
        }
        14 => {
            lxb_css_selector_list_destroy_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
            );
        }
        1 | 2 | 5 | _ => {}
    };
}
unsafe extern "C" fn lxb_css_selector_destroy_pseudo_element_function(
    mut selector: *mut lxb_css_selector_t,
    mut mem: *mut lxb_css_memory_t,
) {}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_selector_serialize_map[(*selector).type_0 as usize]
        .expect("non-null function pointer")(selector, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_chain(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut data: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if (*selector).combinator as ::core::ffi::c_uint
        > LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        data = lxb_css_selector_combinator(selector, &raw mut length);
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        status = cb.expect("non-null function pointer")(data, length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    status = lxb_css_selector_serialize(selector, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    selector = (*selector).next;
    while php_zend_type_core::ptr_is_present(selector.is_null()) {
        data = lxb_css_selector_combinator(selector, &raw mut length);
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        if php_zend_type_core::value_is_nonzero(length) {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if *data as ::core::ffi::c_int != ' ' as i32 {
                status = cb.expect("non-null function pointer")(data, length, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                    1 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
        }
        status = lxb_css_selector_serialize(selector, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        selector = (*selector).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_chain_char(
    mut selector: *mut lxb_css_selector_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_selector_serialize_chain(
        selector,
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
            status = lxb_css_selector_serialize_chain(
                selector,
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_list(
    mut list: *mut lxb_css_selector_list_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_present(list.is_null()) {
        return lxb_css_selector_serialize_chain((*list).first, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_list_char(
    mut list: *mut lxb_css_selector_list_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_selector_serialize_list_chain(
        list,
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
            status = lxb_css_selector_serialize_list_chain(
                list,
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_list_chain(
    mut list: *mut lxb_css_selector_list_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = lxb_css_selector_serialize_chain((*list).first, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    list = (*list).next;
    while php_zend_type_core::ptr_is_present(list.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b", \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            2 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_selector_serialize_chain((*list).first, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        list = (*list).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_list_chain_char(
    mut list: *mut lxb_css_selector_list_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_selector_serialize_list_chain(
        list,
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
            status = lxb_css_selector_serialize_list_chain(
                list,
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
unsafe extern "C" fn lxb_css_selector_serialize_undef(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_any(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_present((*selector).ns.data.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )((*selector).ns.data, (*selector).ns.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b"|\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )((*selector).name.data, (*selector).name.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_id(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b"#\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )((*selector).name.data, (*selector).name.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_class(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b".\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present((*selector).name.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )((*selector).name.data, (*selector).name.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_escape_write(
    mut p: *mut lxb_char_t,
    mut end: *mut lxb_char_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    begin = p;
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b"\"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    while p < end {
        if *p as ::core::ffi::c_int == '"' as i32 {
            if begin < p {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(begin, p.offset_from(begin) as ::core::ffi::c_long as size_t, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"\\000022\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                7 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            begin = p.offset(1 as ::core::ffi::c_int as isize);
        }
        p = p.offset(1);
    }
    if begin < p {
        status = cb
            .expect(
                "non-null function pointer",
            )(begin, p.offset_from(begin) as ::core::ffi::c_long as size_t, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b"\"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_attribute(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut attr: *mut lxb_css_selector_attribute_t = ::core::ptr::null_mut::<
        lxb_css_selector_attribute_t,
    >();
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b"[\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_selector_serialize_any(selector, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    attr = &raw mut (*selector).u.attribute;
    if php_zend_type_core::ptr_is_absent((*attr).value.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )(
            b"]\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
    }
    match (*attr).match_0 as ::core::ffi::c_uint {
        0 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        1 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"~=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        2 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"|=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        3 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"^=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        4 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"$=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        5 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"*=\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        _ => {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
        }
    }
    p = (*attr).value.data;
    end = (*attr).value.data.offset((*attr).value.length as isize);
    status = lxb_css_selector_serialize_escape_write(p, end, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*attr).modifier as ::core::ffi::c_uint
        != LXB_CSS_SELECTOR_MODIFIER_UNSET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match (*attr).modifier as ::core::ffi::c_uint {
            1 => {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    b"i\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                    1 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            2 => {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                    1 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            _ => {
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
    }
    return cb
        .expect(
            "non-null function pointer",
        )(
        b"]\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
}
unsafe extern "C" fn lxb_css_selector_serialize_pseudo_class(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_selector_serialize_pseudo_single(selector, cb, ctx, true_0 != 0);
}
unsafe extern "C" fn lxb_css_selector_serialize_pseudo_class_function(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut pseudo: *mut lxb_css_selector_pseudo_t = ::core::ptr::null_mut::<
        lxb_css_selector_pseudo_t,
    >();
    let mut contains: *mut lxb_css_selector_contains_t = ::core::ptr::null_mut::<
        lxb_css_selector_contains_t,
    >();
    let mut pfunc: *const lxb_css_selectors_pseudo_data_func_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_func_t,
    >();
    pseudo = &raw mut (*selector).u.pseudo;
    pfunc = (&raw const lxb_css_selectors_pseudo_data_pseudo_class_function
        as *const lxb_css_selectors_pseudo_data_func_t)
        .offset((*pseudo).type_0 as isize)
        as *const lxb_css_selectors_pseudo_data_func_t;
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b":\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")((*pfunc).name, (*pfunc).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b"(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    match (*pseudo).type_0 {
        3 | 4 => {
            status = lxb_css_selector_serialize_list_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
                cb,
                ctx,
            );
        }
        1 | 2 | 5 => {}
        7 => {
            status = lxb_css_selector_serialize_list_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
                cb,
                ctx,
            );
        }
        8 | 9 | 10 | 11 | 12 | 13 => {
            status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            if php_zend_type_core::ptr_is_present((*pseudo).data.is_null()) {
                status = lxb_css_selector_serialize_anb_of(
                    (*pseudo).data as *mut lxb_css_selector_anb_of_t,
                    cb,
                    ctx,
                );
            }
        }
        14 => {
            status = lxb_css_selector_serialize_list_chain(
                (*pseudo).data as *mut lxb_css_selector_list_t,
                cb,
                ctx,
            );
        }
        6 => {
            contains = (*pseudo).data as *mut lxb_css_selector_contains_t;
            p = (*contains).str_0.data;
            end = p.offset((*contains).str_0.length as isize);
            status = lxb_css_selector_serialize_escape_write(p, end, cb, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if (*contains).insensitive {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    b" i\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut lxb_char_t,
                    2 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
        }
        _ => {
            status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b")\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        1 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_pseudo_element(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_selector_serialize_pseudo_single(selector, cb, ctx, false_0 != 0);
}
unsafe extern "C" fn lxb_css_selector_serialize_pseudo_element_function(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selector_serialize_pseudo_single(
    mut selector: *mut lxb_css_selector_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut is_class: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut pseudo: *mut lxb_css_selector_pseudo_t = ::core::ptr::null_mut::<
        lxb_css_selector_pseudo_t,
    >();
    let mut pclass: *const lxb_css_selectors_pseudo_data_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_t,
    >();
    pseudo = &raw mut (*selector).u.pseudo;
    if is_class {
        pclass = (&raw const lxb_css_selectors_pseudo_data_pseudo_class
            as *const lxb_css_selectors_pseudo_data_t)
            .offset((*pseudo).type_0 as isize) as *const lxb_css_selectors_pseudo_data_t;
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b":\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        pclass = (&raw const lxb_css_selectors_pseudo_data_pseudo_element
            as *const lxb_css_selectors_pseudo_data_t)
            .offset((*pseudo).type_0 as isize) as *const lxb_css_selectors_pseudo_data_t;
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b"::\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            2 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    status = cb
        .expect("non-null function pointer")((*pclass).name, (*pclass).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_serialize_anb_of(
    mut anbof: *mut lxb_css_selector_anb_of_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut of: [lxb_char_t; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [lxb_char_t; 5]>(*b" of \0")
    };
    status = lxb_css_syntax_anb_serialize(&raw mut (*anbof).anb, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present((*anbof).of.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const of as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        return lxb_css_selector_serialize_list_chain((*anbof).of, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_combinator(
    mut selector: *mut lxb_css_selector_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    match (*selector).combinator as ::core::ffi::c_uint {
        0 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 1 as size_t;
            }
            return b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        1 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 0 as size_t;
            }
            return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        2 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 1 as size_t;
            }
            return b">\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        3 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 1 as size_t;
            }
            return b"+\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        4 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 1 as size_t;
            }
            return b"~\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        5 => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 2 as size_t;
            }
            return b"||\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                *out_length = 0 as size_t;
            }
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_append(
    mut list: *mut lxb_css_selector_list_t,
    mut selector: *mut lxb_css_selector_t,
) {
    (*selector).prev = (*list).last;
    if php_zend_type_core::ptr_is_present((*list).last.is_null()) {
        (*(*list).last).next = selector;
    } else {
        (*list).first = selector;
    }
    (*list).last = selector;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_append_next(
    mut dist: *mut lxb_css_selector_t,
    mut src: *mut lxb_css_selector_t,
) {
    if php_zend_type_core::ptr_is_present((*dist).next.is_null()) {
        (*(*dist).next).prev = src;
    }
    (*src).prev = dist;
    (*src).next = (*dist).next;
    (*dist).next = src;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selector_list_append_next(
    mut dist: *mut lxb_css_selector_list_t,
    mut src: *mut lxb_css_selector_list_t,
) {
    if php_zend_type_core::ptr_is_present((*dist).next.is_null()) {
        (*(*dist).next).prev = src;
    }
    (*src).prev = dist;
    (*src).next = (*dist).next;
    (*dist).next = src;
}
