#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lxb_css_at_rule_by_id(id: uintptr_t) -> *const lxb_css_entry_at_rule_data_t;
    fn lxb_css_at_rule_serialize_name(
        style: *const ::core::ffi::c_void,
        type_0: lxb_css_at_rule_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_at_rule__undef_destroy(
        memory: *mut lxb_css_memory_t,
        style: *mut ::core::ffi::c_void,
        self_destroy: bool,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_at_rule_media_destroy(
        memory: *mut lxb_css_memory_t,
        style: *mut ::core::ffi::c_void,
        self_destroy: bool,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_at_rule_namespace_destroy(
        memory: *mut lxb_css_memory_t,
        style: *mut ::core::ffi::c_void,
        self_destroy: bool,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_property_by_id(id: uintptr_t) -> *const lxb_css_entry_data_t;
    fn lxb_css_property_destroy(
        memory: *mut lxb_css_memory_t,
        style: *mut ::core::ffi::c_void,
        type_0: lxb_css_property_type_t,
        self_destroy: bool,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_css_property_serialize_name(
        style: *const ::core::ffi::c_void,
        type_0: lxb_css_property_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_selector_list_destroy(list: *mut lxb_css_selector_list_t);
    fn lxb_css_selector_serialize_list_chain(
        list: *mut lxb_css_selector_list_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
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
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const LXB_CSS_AT_RULE__LAST_ENTRY: C2RustUnnamed_10 = 5;
pub const LXB_CSS_AT_RULE_NAMESPACE: C2RustUnnamed_10 = 4;
pub const LXB_CSS_AT_RULE_MEDIA: C2RustUnnamed_10 = 3;
pub const LXB_CSS_AT_RULE_FONT_FACE: C2RustUnnamed_10 = 2;
pub const LXB_CSS_AT_RULE__CUSTOM: C2RustUnnamed_10 = 1;
pub const LXB_CSS_AT_RULE__UNDEF: C2RustUnnamed_10 = 0;
pub type C2RustUnnamed_11 = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY__LAST_ENTRY: C2RustUnnamed_11 = 103;
pub const LXB_CSS_PROPERTY_Z_INDEX: C2RustUnnamed_11 = 102;
pub const LXB_CSS_PROPERTY_WRITING_MODE: C2RustUnnamed_11 = 101;
pub const LXB_CSS_PROPERTY_WRAP_THROUGH: C2RustUnnamed_11 = 100;
pub const LXB_CSS_PROPERTY_WRAP_FLOW: C2RustUnnamed_11 = 99;
pub const LXB_CSS_PROPERTY_WORD_WRAP: C2RustUnnamed_11 = 98;
pub const LXB_CSS_PROPERTY_WORD_SPACING: C2RustUnnamed_11 = 97;
pub const LXB_CSS_PROPERTY_WORD_BREAK: C2RustUnnamed_11 = 96;
pub const LXB_CSS_PROPERTY_WIDTH: C2RustUnnamed_11 = 95;
pub const LXB_CSS_PROPERTY_WHITE_SPACE: C2RustUnnamed_11 = 94;
pub const LXB_CSS_PROPERTY_VISIBILITY: C2RustUnnamed_11 = 93;
pub const LXB_CSS_PROPERTY_VERTICAL_ALIGN: C2RustUnnamed_11 = 92;
pub const LXB_CSS_PROPERTY_UNICODE_BIDI: C2RustUnnamed_11 = 91;
pub const LXB_CSS_PROPERTY_TOP: C2RustUnnamed_11 = 90;
pub const LXB_CSS_PROPERTY_TEXT_TRANSFORM: C2RustUnnamed_11 = 89;
pub const LXB_CSS_PROPERTY_TEXT_OVERFLOW: C2RustUnnamed_11 = 88;
pub const LXB_CSS_PROPERTY_TEXT_ORIENTATION: C2RustUnnamed_11 = 87;
pub const LXB_CSS_PROPERTY_TEXT_JUSTIFY: C2RustUnnamed_11 = 86;
pub const LXB_CSS_PROPERTY_TEXT_INDENT: C2RustUnnamed_11 = 85;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_STYLE: C2RustUnnamed_11 = 84;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_LINE: C2RustUnnamed_11 = 83;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_COLOR: C2RustUnnamed_11 = 82;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION: C2RustUnnamed_11 = 81;
pub const LXB_CSS_PROPERTY_TEXT_COMBINE_UPRIGHT: C2RustUnnamed_11 = 80;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_LAST: C2RustUnnamed_11 = 79;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_ALL: C2RustUnnamed_11 = 78;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN: C2RustUnnamed_11 = 77;
pub const LXB_CSS_PROPERTY_TAB_SIZE: C2RustUnnamed_11 = 76;
pub const LXB_CSS_PROPERTY_RIGHT: C2RustUnnamed_11 = 75;
pub const LXB_CSS_PROPERTY_POSITION: C2RustUnnamed_11 = 74;
pub const LXB_CSS_PROPERTY_PADDING_TOP: C2RustUnnamed_11 = 73;
pub const LXB_CSS_PROPERTY_PADDING_RIGHT: C2RustUnnamed_11 = 72;
pub const LXB_CSS_PROPERTY_PADDING_LEFT: C2RustUnnamed_11 = 71;
pub const LXB_CSS_PROPERTY_PADDING_BOTTOM: C2RustUnnamed_11 = 70;
pub const LXB_CSS_PROPERTY_PADDING: C2RustUnnamed_11 = 69;
pub const LXB_CSS_PROPERTY_OVERFLOW_Y: C2RustUnnamed_11 = 68;
pub const LXB_CSS_PROPERTY_OVERFLOW_X: C2RustUnnamed_11 = 67;
pub const LXB_CSS_PROPERTY_OVERFLOW_WRAP: C2RustUnnamed_11 = 66;
pub const LXB_CSS_PROPERTY_OVERFLOW_INLINE: C2RustUnnamed_11 = 65;
pub const LXB_CSS_PROPERTY_OVERFLOW_BLOCK: C2RustUnnamed_11 = 64;
pub const LXB_CSS_PROPERTY_ORDER: C2RustUnnamed_11 = 63;
pub const LXB_CSS_PROPERTY_OPACITY: C2RustUnnamed_11 = 62;
pub const LXB_CSS_PROPERTY_MIN_WIDTH: C2RustUnnamed_11 = 61;
pub const LXB_CSS_PROPERTY_MIN_HEIGHT: C2RustUnnamed_11 = 60;
pub const LXB_CSS_PROPERTY_MAX_WIDTH: C2RustUnnamed_11 = 59;
pub const LXB_CSS_PROPERTY_MAX_HEIGHT: C2RustUnnamed_11 = 58;
pub const LXB_CSS_PROPERTY_MARGIN_TOP: C2RustUnnamed_11 = 57;
pub const LXB_CSS_PROPERTY_MARGIN_RIGHT: C2RustUnnamed_11 = 56;
pub const LXB_CSS_PROPERTY_MARGIN_LEFT: C2RustUnnamed_11 = 55;
pub const LXB_CSS_PROPERTY_MARGIN_BOTTOM: C2RustUnnamed_11 = 54;
pub const LXB_CSS_PROPERTY_MARGIN: C2RustUnnamed_11 = 53;
pub const LXB_CSS_PROPERTY_LINE_HEIGHT: C2RustUnnamed_11 = 52;
pub const LXB_CSS_PROPERTY_LINE_BREAK: C2RustUnnamed_11 = 51;
pub const LXB_CSS_PROPERTY_LETTER_SPACING: C2RustUnnamed_11 = 50;
pub const LXB_CSS_PROPERTY_LEFT: C2RustUnnamed_11 = 49;
pub const LXB_CSS_PROPERTY_JUSTIFY_CONTENT: C2RustUnnamed_11 = 48;
pub const LXB_CSS_PROPERTY_INSET_INLINE_START: C2RustUnnamed_11 = 47;
pub const LXB_CSS_PROPERTY_INSET_INLINE_END: C2RustUnnamed_11 = 46;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_START: C2RustUnnamed_11 = 45;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_END: C2RustUnnamed_11 = 44;
pub const LXB_CSS_PROPERTY_HYPHENS: C2RustUnnamed_11 = 43;
pub const LXB_CSS_PROPERTY_HEIGHT: C2RustUnnamed_11 = 42;
pub const LXB_CSS_PROPERTY_HANGING_PUNCTUATION: C2RustUnnamed_11 = 41;
pub const LXB_CSS_PROPERTY_FONT_WEIGHT: C2RustUnnamed_11 = 40;
pub const LXB_CSS_PROPERTY_FONT_STYLE: C2RustUnnamed_11 = 39;
pub const LXB_CSS_PROPERTY_FONT_STRETCH: C2RustUnnamed_11 = 38;
pub const LXB_CSS_PROPERTY_FONT_SIZE: C2RustUnnamed_11 = 37;
pub const LXB_CSS_PROPERTY_FONT_FAMILY: C2RustUnnamed_11 = 36;
pub const LXB_CSS_PROPERTY_FLOAT_REFERENCE: C2RustUnnamed_11 = 35;
pub const LXB_CSS_PROPERTY_FLOAT_OFFSET: C2RustUnnamed_11 = 34;
pub const LXB_CSS_PROPERTY_FLOAT_DEFER: C2RustUnnamed_11 = 33;
pub const LXB_CSS_PROPERTY_FLOAT: C2RustUnnamed_11 = 32;
pub const LXB_CSS_PROPERTY_FLEX_WRAP: C2RustUnnamed_11 = 31;
pub const LXB_CSS_PROPERTY_FLEX_SHRINK: C2RustUnnamed_11 = 30;
pub const LXB_CSS_PROPERTY_FLEX_GROW: C2RustUnnamed_11 = 29;
pub const LXB_CSS_PROPERTY_FLEX_FLOW: C2RustUnnamed_11 = 28;
pub const LXB_CSS_PROPERTY_FLEX_DIRECTION: C2RustUnnamed_11 = 27;
pub const LXB_CSS_PROPERTY_FLEX_BASIS: C2RustUnnamed_11 = 26;
pub const LXB_CSS_PROPERTY_FLEX: C2RustUnnamed_11 = 25;
pub const LXB_CSS_PROPERTY_DOMINANT_BASELINE: C2RustUnnamed_11 = 24;
pub const LXB_CSS_PROPERTY_DISPLAY: C2RustUnnamed_11 = 23;
pub const LXB_CSS_PROPERTY_DIRECTION: C2RustUnnamed_11 = 22;
pub const LXB_CSS_PROPERTY_COLOR: C2RustUnnamed_11 = 21;
pub const LXB_CSS_PROPERTY_CLEAR: C2RustUnnamed_11 = 20;
pub const LXB_CSS_PROPERTY_BOX_SIZING: C2RustUnnamed_11 = 19;
pub const LXB_CSS_PROPERTY_BOTTOM: C2RustUnnamed_11 = 18;
pub const LXB_CSS_PROPERTY_BORDER_TOP_COLOR: C2RustUnnamed_11 = 17;
pub const LXB_CSS_PROPERTY_BORDER_TOP: C2RustUnnamed_11 = 16;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT_COLOR: C2RustUnnamed_11 = 15;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT: C2RustUnnamed_11 = 14;
pub const LXB_CSS_PROPERTY_BORDER_LEFT_COLOR: C2RustUnnamed_11 = 13;
pub const LXB_CSS_PROPERTY_BORDER_LEFT: C2RustUnnamed_11 = 12;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM_COLOR: C2RustUnnamed_11 = 11;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM: C2RustUnnamed_11 = 10;
pub const LXB_CSS_PROPERTY_BORDER: C2RustUnnamed_11 = 9;
pub const LXB_CSS_PROPERTY_BASELINE_SOURCE: C2RustUnnamed_11 = 8;
pub const LXB_CSS_PROPERTY_BASELINE_SHIFT: C2RustUnnamed_11 = 7;
pub const LXB_CSS_PROPERTY_BACKGROUND_COLOR: C2RustUnnamed_11 = 6;
pub const LXB_CSS_PROPERTY_ALIGNMENT_BASELINE: C2RustUnnamed_11 = 5;
pub const LXB_CSS_PROPERTY_ALIGN_SELF: C2RustUnnamed_11 = 4;
pub const LXB_CSS_PROPERTY_ALIGN_ITEMS: C2RustUnnamed_11 = 3;
pub const LXB_CSS_PROPERTY_ALIGN_CONTENT: C2RustUnnamed_11 = 2;
pub const LXB_CSS_PROPERTY__CUSTOM: C2RustUnnamed_11 = 1;
pub const LXB_CSS_PROPERTY__UNDEF: C2RustUnnamed_11 = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_destroy(
    mut rule: *mut lxb_css_rule_t,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    match (*rule).type_0 as ::core::ffi::c_uint {
        2 => {
            return lxb_css_rule_list_destroy(
                rule as *mut lxb_css_rule_list_t,
                self_destroy,
            ) as *mut ::core::ffi::c_void;
        }
        3 => {
            return lxb_css_rule_at_destroy(rule as *mut lxb_css_rule_at_t, self_destroy)
                as *mut ::core::ffi::c_void;
        }
        4 => {
            return lxb_css_rule_style_destroy(
                rule as *mut lxb_css_rule_style_t,
                self_destroy,
            ) as *mut ::core::ffi::c_void;
        }
        5 => {
            return lxb_css_rule_bad_style_destroy(
                rule as *mut lxb_css_rule_bad_style_t,
                self_destroy,
            ) as *mut ::core::ffi::c_void;
        }
        7 => {
            return lxb_css_rule_declaration_destroy(
                rule as *mut lxb_css_rule_declaration_t,
                self_destroy,
            ) as *mut ::core::ffi::c_void;
        }
        6 => {
            return lxb_css_rule_declaration_list_destroy(
                rule as *mut lxb_css_rule_declaration_list_t,
                self_destroy,
            ) as *mut ::core::ffi::c_void;
        }
        1 | 0 => return NULL,
        _ => {}
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_serialize(
    mut rule: *const lxb_css_rule_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*rule).type_0 as ::core::ffi::c_uint {
        2 => {
            return lxb_css_rule_list_serialize(rule as *mut lxb_css_rule_list_t, cb, ctx);
        }
        3 => return lxb_css_rule_at_serialize(rule as *mut lxb_css_rule_at_t, cb, ctx),
        4 => {
            return lxb_css_rule_style_serialize(
                rule as *mut lxb_css_rule_style_t,
                cb,
                ctx,
            );
        }
        5 => {
            return lxb_css_rule_bad_style_serialize(
                rule as *mut lxb_css_rule_bad_style_t,
                cb,
                ctx,
            );
        }
        7 => {
            return lxb_css_rule_declaration_serialize(
                rule as *mut lxb_css_rule_declaration_t,
                cb,
                ctx,
            );
        }
        6 => {
            return lxb_css_rule_declaration_list_serialize(
                rule as *mut lxb_css_rule_declaration_list_t,
                cb,
                ctx,
            );
        }
        1 | 0 | _ => {}
    }
    return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_serialize_chain(
    mut rule: *const lxb_css_rule_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut ws_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"\n\0")
    };
    status = lxb_css_rule_serialize(rule, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    rule = (*rule).next;
    while php_zend_type_core::ptr_is_present(rule.is_null()) {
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
        status = lxb_css_rule_serialize(rule, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        rule = (*rule).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_list_destroy(
    mut list: *mut lxb_css_rule_list_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_list_t {
    let mut rule: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut next: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut parent: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut child_rule: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut memory: *mut lxb_css_memory_t = ::core::ptr::null_mut::<lxb_css_memory_t>();
    let mut at: *mut lxb_css_rule_at_t = ::core::ptr::null_mut::<lxb_css_rule_at_t>();
    let mut style: *mut lxb_css_rule_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_style_t,
    >();
    let mut bad: *mut lxb_css_rule_bad_style_t = ::core::ptr::null_mut::<
        lxb_css_rule_bad_style_t,
    >();
    let mut sub_list: *mut lxb_css_rule_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_list_t,
    >();
    let mut declr_list: *mut lxb_css_rule_declaration_list_t = ::core::ptr::null_mut::<
        lxb_css_rule_declaration_list_t,
    >();
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_rule_list_t>();
    }
    rule = (*list).first;
    memory = (*(list as *mut lxb_css_rule_t)).memory;
    while php_zend_type_core::ptr_is_present(rule.is_null()) {
        child_rule = ::core::ptr::null_mut::<lxb_css_rule_t>();
        match (*rule).type_0 as ::core::ffi::c_uint {
            2 => {
                sub_list = rule as *mut lxb_css_rule_list_t;
                if php_zend_type_core::ptr_is_present((*sub_list).first.is_null()) {
                    child_rule = (*sub_list).first;
                    (*sub_list).first = ::core::ptr::null_mut::<lxb_css_rule_t>();
                    (*sub_list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
                }
            }
            4 => {
                style = rule as *mut lxb_css_rule_style_t;
                if php_zend_type_core::ptr_is_present((*style).child.is_null()) {
                    child_rule = (*style).child as *mut lxb_css_rule_t;
                    (*style).child = ::core::ptr::null_mut::<lxb_css_rule_list_t>();
                }
            }
            5 => {
                bad = rule as *mut lxb_css_rule_bad_style_t;
                if php_zend_type_core::ptr_is_present((*bad).child.is_null()) {
                    child_rule = (*bad).child as *mut lxb_css_rule_t;
                    (*bad).child = ::core::ptr::null_mut::<lxb_css_rule_list_t>();
                }
            }
            3 => {
                at = rule as *mut lxb_css_rule_at_t;
                if (*at).type_0
                    == LXB_CSS_AT_RULE_MEDIA as ::core::ffi::c_int as uintptr_t
                {
                    if php_zend_type_core::ptr_is_present((*at).u.media.is_null()) && !(*(*at).u.media).block.is_null() {
                        child_rule = (*(*at).u.media).block as *mut lxb_css_rule_t;
                        (*(*at).u.media).block = ::core::ptr::null_mut::<
                            lxb_css_rule_list_t,
                        >();
                    }
                } else if (*at).type_0
                    == LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as uintptr_t
                {
                    if php_zend_type_core::ptr_is_present((*at).u.undef.is_null()) && !(*(*at).u.undef).block.is_null() {
                        child_rule = (*(*at).u.undef).block as *mut lxb_css_rule_t;
                        (*(*at).u.undef).block = ::core::ptr::null_mut::<
                            lxb_css_rule_list_t,
                        >();
                    }
                } else if (*at).type_0
                    == LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as uintptr_t
                {
                    if php_zend_type_core::ptr_is_present((*at).u.custom.is_null()) && !(*(*at).u.custom).block.is_null() {
                        child_rule = (*(*at).u.custom).block as *mut lxb_css_rule_t;
                        (*(*at).u.custom).block = ::core::ptr::null_mut::<
                            lxb_css_rule_list_t,
                        >();
                    }
                } else if (*at).type_0
                    == LXB_CSS_AT_RULE_FONT_FACE as ::core::ffi::c_int as uintptr_t
                {
                    if php_zend_type_core::ptr_is_present((*at).u.font_face.is_null())
                        && !(*(*at).u.font_face).block.is_null()
                    {
                        child_rule = (*(*at).u.font_face).block as *mut lxb_css_rule_t;
                        (*(*at).u.font_face).block = ::core::ptr::null_mut::<
                            lxb_css_rule_list_t,
                        >();
                    }
                }
            }
            6 => {
                declr_list = rule as *mut lxb_css_rule_declaration_list_t;
                if php_zend_type_core::ptr_is_present((*declr_list).first.is_null()) {
                    child_rule = (*declr_list).first;
                    (*declr_list).first = ::core::ptr::null_mut::<lxb_css_rule_t>();
                    (*declr_list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
                }
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present(child_rule.is_null()) {
            rule = child_rule;
        } else {
            next = (*rule).next;
            parent = (*rule).parent;
            lxb_css_rule_destroy(rule, true_0 != 0);
            if php_zend_type_core::ptr_is_present(next.is_null()) {
                rule = next;
            } else {
                if parent == list as *mut lxb_css_rule_t {
                    break;
                }
                rule = parent;
            }
        }
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).tree, list as *mut ::core::ffi::c_void)
            as *mut lxb_css_rule_list_t;
    }
    (*list).first = ::core::ptr::null_mut::<lxb_css_rule_t>();
    (*list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
    return list;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_list_serialize(
    mut list: *const lxb_css_rule_list_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut rule: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    static mut nl_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"\n\0")
    };
    rule = (*list).first;
    if php_zend_type_core::ptr_is_absent(rule.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = lxb_css_rule_serialize(rule, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    rule = (*rule).next;
    while php_zend_type_core::ptr_is_present(rule.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const nl_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_serialize(rule, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        rule = (*rule).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_at_destroy(
    mut at: *mut lxb_css_rule_at_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_at_t {
    let mut memory: *mut lxb_css_memory_t = (*(at as *mut lxb_css_rule_t)).memory;
    match (*at).type_0 {
        0 => {
            lxb_css_at_rule__undef_destroy(
                memory,
                (*at).u.undef as *mut ::core::ffi::c_void,
                true_0 != 0,
            );
        }
        3 => {
            lxb_css_at_rule_media_destroy(
                memory,
                (*at).u.media as *mut ::core::ffi::c_void,
                true_0 != 0,
            );
        }
        4 => {
            lxb_css_at_rule_namespace_destroy(
                memory,
                (*at).u.ns as *mut ::core::ffi::c_void,
                true_0 != 0,
            );
        }
        5 | _ => {}
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).tree, at as *mut ::core::ffi::c_void)
            as *mut lxb_css_rule_at_t;
    }
    return at;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_at_serialize(
    mut at: *const lxb_css_rule_at_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut undef: *const lxb_css_at_rule__undef_t = ::core::ptr::null::<
        lxb_css_at_rule__undef_t,
    >();
    let mut custom: *const lxb_css_at_rule__custom_t = ::core::ptr::null::<
        lxb_css_at_rule__custom_t,
    >();
    let mut data: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    let mut undata: *const lxb_css_entry_at_rule_data_t = ::core::ptr::null::<
        lxb_css_entry_at_rule_data_t,
    >();
    static mut at_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"@\0")
    };
    data = lxb_css_at_rule_by_id((*at).type_0);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(
        &raw const at_str as *const lxb_char_t as *mut lxb_char_t,
        (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t).wrapping_sub(1 as size_t),
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*at).type_0 == LXB_CSS_AT_RULE__UNDEF as ::core::ffi::c_int as uintptr_t {
        undef = (*at).u.undef;
        undata = lxb_css_at_rule_by_id((*undef).type_0 as uintptr_t);
        if php_zend_type_core::ptr_is_absent(undata.is_null()) {
            return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
        }
        status = cb
            .expect("non-null function pointer")((*undata).name, (*undata).length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else if (*at).type_0 == LXB_CSS_AT_RULE__CUSTOM as ::core::ffi::c_int as uintptr_t
    {
        custom = (*at).u.custom;
        status = cb
            .expect(
                "non-null function pointer",
            )((*custom).name.data, (*custom).name.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        status = cb
            .expect("non-null function pointer")((*data).name, (*data).length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return (*data).serialize.expect("non-null function pointer")((*at).u.user, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_at_serialize_name(
    mut at: *const lxb_css_rule_at_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_at_rule_serialize_name(
        (*at).u.user,
        (*at).type_0 as lxb_css_at_rule_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_style_destroy(
    mut style: *mut lxb_css_rule_style_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_style_t {
    let mut memory: *mut lxb_css_memory_t = (*(style as *mut lxb_css_rule_t)).memory;
    lxb_css_selector_list_destroy((*style).selector);
    lxb_css_rule_declaration_list_destroy((*style).declarations, true_0 != 0);
    lxb_css_rule_list_destroy((*style).child, true_0 != 0);
    (*style).selector = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*style).declarations = ::core::ptr::null_mut::<lxb_css_rule_declaration_list_t>();
    (*style).child = ::core::ptr::null_mut::<lxb_css_rule_list_t>();
    if self_destroy {
        return lexbor_mraw_free((*memory).tree, style as *mut ::core::ffi::c_void)
            as *mut lxb_css_rule_style_t;
    }
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_style_serialize(
    mut style: *const lxb_css_rule_style_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut lc_str: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b" {\0")
    };
    static mut rc_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"}\0")
    };
    static mut cm_str: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b"; \0")
    };
    status = lxb_css_selector_serialize_list_chain((*style).selector, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present((*style).declarations.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const lc_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_declaration_list_serialize((*style).declarations, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if php_zend_type_core::ptr_is_absent((*style).child.is_null()) {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                &raw const rc_str as *const lxb_char_t as *mut lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*style).child.is_null()) && !(*(*style).child).first.is_null() {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const cm_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_list_serialize((*style).child, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_present((*style).declarations.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const rc_str as *const lxb_char_t as *mut lxb_char_t,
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
pub unsafe extern "C" fn lxb_css_rule_bad_style_destroy(
    mut bad: *mut lxb_css_rule_bad_style_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_bad_style_t {
    let mut memory: *mut lxb_css_memory_t = (*(bad as *mut lxb_css_rule_t)).memory;
    lexbor_str_destroy(&raw mut (*bad).selectors, (*memory).mraw, false_0 != 0);
    (*bad).declarations = lxb_css_rule_declaration_list_destroy(
        (*bad).declarations,
        true_0 != 0,
    );
    (*bad).child = lxb_css_rule_list_destroy((*bad).child, true_0 != 0);
    if self_destroy {
        return lexbor_mraw_free((*memory).tree, bad as *mut ::core::ffi::c_void)
            as *mut lxb_css_rule_bad_style_t;
    }
    return bad;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_bad_style_serialize(
    mut bad: *const lxb_css_rule_bad_style_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    static mut lc_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"{\0")
    };
    static mut rc_str: [lxb_char_t; 2] = unsafe {
        ::core::mem::transmute::<[u8; 2], [lxb_char_t; 2]>(*b"}\0")
    };
    if php_zend_type_core::ptr_is_present((*bad).selectors.data.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )((*bad).selectors.data, (*bad).selectors.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::ptr_is_present((*bad).declarations.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const lc_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_declaration_list_serialize((*bad).declarations, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        return cb
            .expect(
                "non-null function pointer",
            )(
            &raw const rc_str as *const lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_declaration_list_destroy(
    mut list: *mut lxb_css_rule_declaration_list_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_declaration_list_t {
    let mut declr: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    let mut next: *mut lxb_css_rule_t = ::core::ptr::null_mut::<lxb_css_rule_t>();
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_rule_declaration_list_t>();
    }
    declr = (*list).first;
    while php_zend_type_core::ptr_is_present(declr.is_null()) {
        next = (*declr).next;
        lxb_css_rule_destroy(declr, true_0 != 0);
        declr = next;
    }
    if self_destroy {
        return lexbor_mraw_free(
            (*(*(list as *mut lxb_css_rule_t)).memory).tree,
            list as *mut ::core::ffi::c_void,
        ) as *mut lxb_css_rule_declaration_list_t;
    }
    (*list).first = ::core::ptr::null_mut::<lxb_css_rule_t>();
    (*list).last = ::core::ptr::null_mut::<lxb_css_rule_t>();
    return list;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_declaration_list_serialize(
    mut list: *const lxb_css_rule_declaration_list_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut declr: *const lxb_css_rule_t = ::core::ptr::null::<lxb_css_rule_t>();
    static mut sm_str: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b"; \0")
    };
    declr = (*list).first;
    if php_zend_type_core::ptr_is_absent(declr.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = lxb_css_rule_serialize(declr, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    declr = (*declr).next;
    while php_zend_type_core::ptr_is_present(declr.is_null()) {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const sm_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_rule_serialize(declr, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        declr = (*declr).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_declaration_destroy(
    mut declr: *mut lxb_css_rule_declaration_t,
    mut self_destroy: bool,
) -> *mut lxb_css_rule_declaration_t {
    let mut memory: *mut lxb_css_memory_t = (*(declr as *mut lxb_css_rule_t)).memory;
    if php_zend_type_core::ptr_is_present((*declr).u.user.is_null()) {
        (*declr).u.user = lxb_css_property_destroy(
            memory,
            (*declr).u.user,
            (*declr).type_0 as lxb_css_property_type_t,
            true_0 != 0,
        );
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).tree, declr as *mut ::core::ffi::c_void)
            as *mut lxb_css_rule_declaration_t;
    }
    return declr;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_rule_declaration_serialize(
    mut declaration: *const lxb_css_rule_declaration_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    let mut undata: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    let mut undef: *const lxb_css_property__undef_t = ::core::ptr::null::<
        lxb_css_property__undef_t,
    >();
    let mut custom: *const lxb_css_property__custom_t = ::core::ptr::null::<
        lxb_css_property__custom_t,
    >();
    static mut cl_str: [lxb_char_t; 3] = unsafe {
        ::core::mem::transmute::<[u8; 3], [lxb_char_t; 3]>(*b": \0")
    };
    static mut imp_str: [lxb_char_t; 12] = unsafe {
        ::core::mem::transmute::<[u8; 12], [lxb_char_t; 12]>(*b" !important\0")
    };
    data = lxb_css_property_by_id((*declaration).type_0);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    if (*declaration).type_0
        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as uintptr_t
    {
        undef = (*declaration).u.undef;
        if (*undef).type_0
            > LXB_CSS_PROPERTY__CUSTOM as ::core::ffi::c_int as lxb_css_property_type_t
        {
            undata = lxb_css_property_by_id((*undef).type_0 as uintptr_t);
            if php_zend_type_core::ptr_is_absent(undata.is_null()) {
                return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )((*undata).name, (*undata).length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                &raw const cl_str as *const lxb_char_t as *mut lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    } else if (*declaration).type_0
        == LXB_CSS_PROPERTY__CUSTOM as ::core::ffi::c_int as uintptr_t
    {
        custom = (*declaration).u.custom;
        status = cb
            .expect(
                "non-null function pointer",
            )((*custom).name.data, (*custom).name.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const cl_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        status = cb
            .expect("non-null function pointer")((*data).name, (*data).length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const cl_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    status = (*data)
        .serialize
        .expect("non-null function pointer")((*declaration).u.user, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::value_is_nonzero((*declaration).important as ::core::ffi::c_int)
        && (*declaration).type_0
            != LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as uintptr_t
    {
        status = cb
            .expect(
                "non-null function pointer",
            )(
            &raw const imp_str as *const lxb_char_t as *mut lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 12]>() as size_t)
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
pub unsafe extern "C" fn lxb_css_rule_declaration_serialize_name(
    mut declr: *const lxb_css_rule_declaration_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_serialize_name(
        (*declr).u.user,
        (*declr).type_0 as lxb_css_property_type_t,
        cb,
        ctx,
    );
}
