#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_clean_all(str: *mut lexbor_str_t);
    fn lxb_css_log_format(
        log: *mut lxb_css_log_t,
        type_0: lxb_css_log_type_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_log_not_supported(
        log: *mut lxb_css_log_t,
        module_name: *const ::core::ffi::c_char,
        description: *const ::core::ffi::c_char,
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_token(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> *mut lxb_css_syntax_token_t;
    fn lxb_css_syntax_token_next(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> *mut lxb_css_syntax_token_t;
    fn lxb_css_syntax_token_consume(tkz: *mut lxb_css_syntax_tokenizer_t);
    fn lxb_css_syntax_token_string_dup(
        token: *mut lxb_css_syntax_token_string_t,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_token_error(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        module_name: *const ::core::ffi::c_char,
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_consume_function(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        func: *const lxb_css_syntax_cb_function_t,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> *mut lxb_css_syntax_rule_t;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_selector_create(
        list: *mut lxb_css_selector_list_t,
    ) -> *mut lxb_css_selector_t;
    fn lxb_css_selector_destroy(selector: *mut lxb_css_selector_t);
    fn lxb_css_selector_remove(selector: *mut lxb_css_selector_t);
    fn lxb_css_selector_list_create(
        mem: *mut lxb_css_memory_t,
    ) -> *mut lxb_css_selector_list_t;
    fn lxb_css_selector_list_selectors_remove(
        selectors: *mut lxb_css_selectors_t,
        list: *mut lxb_css_selector_list_t,
    );
    fn lxb_css_selector_list_destroy(list: *mut lxb_css_selector_list_t);
    fn lxb_css_selector_list_destroy_chain(list: *mut lxb_css_selector_list_t);
    fn lxb_css_selector_list_append_next(
        dist: *mut lxb_css_selector_list_t,
        src: *mut lxb_css_selector_list_t,
    );
    fn lxb_css_selector_append_next(
        dist: *mut lxb_css_selector_t,
        src: *mut lxb_css_selector_t,
    );
    fn lxb_css_parser_fail(parser: *mut lxb_css_parser_t, status: lxb_status_t) -> bool;
    fn lxb_css_parser_unexpected(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_unexpected_status(parser: *mut lxb_css_parser_t) -> lxb_status_t;
    fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_states_next(
        parser: *mut lxb_css_parser_t,
        next: lxb_css_parser_state_f,
        back: lxb_css_parser_state_f,
        ctx: *mut ::core::ffi::c_void,
        root: bool,
    ) -> *mut lxb_css_parser_state_t;
    fn lxb_css_selector_pseudo_class_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_selectors_pseudo_data_t;
    fn lxb_css_selector_pseudo_class_function_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_selectors_pseudo_data_func_t;
    fn lxb_css_selector_pseudo_class_function_by_id(
        id: ::core::ffi::c_uint,
    ) -> *const lxb_css_selectors_pseudo_data_func_t;
    fn lxb_css_selector_pseudo_element_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_selectors_pseudo_data_t;
    fn lxb_css_selector_pseudo_element_function_by_name(
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_css_selectors_pseudo_data_func_t;
    fn lxb_css_selector_pseudo_element_function_by_id(
        id: ::core::ffi::c_uint,
    ) -> *const lxb_css_selectors_pseudo_data_func_t;
    fn lxb_css_selector_pseudo_function_by_id(
        id: ::core::ffi::c_uint,
        is_class: bool,
    ) -> *const lxb_css_selectors_pseudo_data_func_t;
    fn lxb_css_selector_pseudo_function_can_empty(
        id: ::core::ffi::c_uint,
        is_class: bool,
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
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS__LAST_ENTRY: C2RustUnnamed_1 = 42;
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
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__LAST_ENTRY: C2RustUnnamed_2 = 15;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE: C2RustUnnamed_2 = 14;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_OF_TYPE: C2RustUnnamed_2 = 13;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_OF_TYPE: C2RustUnnamed_2 = 12;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_COL: C2RustUnnamed_2 = 11;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_LAST_CHILD: C2RustUnnamed_2 = 10;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_COL: C2RustUnnamed_2 = 9;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NTH_CHILD: C2RustUnnamed_2 = 8;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_NOT: C2RustUnnamed_2 = 7;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LEXBOR_CONTAINS: C2RustUnnamed_2 = 6;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_LANG: C2RustUnnamed_2 = 5;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_IS: C2RustUnnamed_2 = 4;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_HAS: C2RustUnnamed_2 = 3;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_DIR: C2RustUnnamed_2 = 2;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_CURRENT: C2RustUnnamed_2 = 1;
pub const LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION__UNDEF: C2RustUnnamed_2 = 0;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_PSEUDO_ELEMENT__LAST_ENTRY: C2RustUnnamed_3 = 13;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LXB_CSS_SELECTOR_SPECIFICITY_MASK: uint32_t = ((1 as ::core::ffi::c_int
    as uint32_t) << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
    .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int;
pub const LXB_CSS_SELECTOR_SP_B_MAX: ::core::ffi::c_int = ((1 as ::core::ffi::c_int)
    << 18 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
pub const LXB_CSS_SELECTOR_SP_C_MAX: ::core::ffi::c_int = ((1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_selectors_append_next(
    mut selectors: *mut lxb_css_selectors_t,
    mut selector: *mut lxb_css_selector_t,
) {
    if !(*(*selectors).list_last).last.is_null() {
        lxb_css_selector_append_next((*(*selectors).list_last).last, selector);
    } else {
        (*(*selectors).list_last).first = selector;
    }
    (*(*selectors).list_last).last = selector;
}
#[inline]
unsafe extern "C" fn lxb_css_selectors_list_append_next(
    mut selectors: *mut lxb_css_selectors_t,
    mut list: *mut lxb_css_selector_list_t,
) {
    if php_zend_type_core::ptr_is_present((*selectors).list_last.is_null()) {
        lxb_css_selector_list_append_next((*selectors).list_last, list);
    } else {
        (*selectors).list = list;
    }
    (*selectors).list_last = list;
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
unsafe extern "C" fn lxb_css_parser_state_set(
    mut parser: *mut lxb_css_parser_t,
    mut state: lxb_css_parser_state_f,
) {
    (*(*parser).rules).state = state;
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
    let fresh0 = (*parser).states;
    (*parser).states = (*parser).states.offset(-1);
    return fresh0;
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
unsafe extern "C" fn lxb_css_parser_states_current(
    mut parser: *mut lxb_css_parser_t,
) -> *mut lxb_css_parser_state_t {
    return (*parser).states;
}
static mut lxb_css_selectors_module_name: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"Selectors\0")
};
#[inline]
unsafe extern "C" fn lxb_css_selectors_done(mut parser: *mut lxb_css_parser_t) -> bool {
    lxb_css_parser_states_pop(parser);
    return lxb_css_parser_states_set_back(parser);
}
#[inline]
unsafe extern "C" fn lxb_css_selectors_state_specificity_set_b(
    mut selectors: *mut lxb_css_selectors_t,
) {
    let mut last: *mut lxb_css_selector_list_t = (*selectors).list_last;
    if php_zend_type_core::ptr_is_absent((*selectors).parent.is_null()) {
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
            | ((*last).specificity >> 9 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                    << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int))
                .wrapping_add(1 as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int;
    } else if (*last).specificity
        > LXB_CSS_SELECTOR_SP_B_MAX as lxb_css_selector_specificity_t
    {
        if (*selectors).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*last).specificity = (*last).specificity
                & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int)
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                    as lxb_css_selector_specificity_t;
        }
    } else {
        if (*selectors).combinator as ::core::ffi::c_uint
            != LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*last).specificity = 0 as lxb_css_selector_specificity_t;
        }
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
            | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                as lxb_css_selector_specificity_t;
    };
}
#[inline]
unsafe extern "C" fn lxb_css_selectors_state_specificity_set_c(
    mut selectors: *mut lxb_css_selectors_t,
) {
    let mut last: *mut lxb_css_selector_list_t = (*selectors).list_last;
    if php_zend_type_core::ptr_is_absent((*selectors).parent.is_null()) {
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 0 as ::core::ffi::c_int)
            | ((*last).specificity
                & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                    << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int))
                .wrapping_add(1 as lxb_css_selector_specificity_t);
    } else if (*last).specificity
        > LXB_CSS_SELECTOR_SP_C_MAX as lxb_css_selector_specificity_t
    {
        if (*selectors).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*last).specificity = (*last).specificity
                & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as lxb_css_selector_specificity_t)
                    << 0 as ::core::ffi::c_int) | 1 as lxb_css_selector_specificity_t;
        }
    } else {
        if (*selectors).combinator as ::core::ffi::c_uint
            != LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*last).specificity = 0 as lxb_css_selector_specificity_t;
        }
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 0 as ::core::ffi::c_int) | 1 as lxb_css_selector_specificity_t;
    };
}
#[inline]
unsafe extern "C" fn lxb_css_selectors_state_func_specificity(
    mut selectors: *mut lxb_css_selectors_t,
) {
    let mut prev: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    let mut last: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    last = (*selectors).list_last;
    prev = (*last).prev;
    if (*prev).specificity > (*last).specificity {
        (*last).specificity = (*prev).specificity;
    }
    (*prev).specificity = 0 as lxb_css_selector_specificity_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_complex_list(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_complex_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_complex_list_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_complex_list_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_list_end(
        parser,
        token,
        Some(
            lxb_css_selectors_state_complex_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_relative_list(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_relative_list_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_relative_list_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_relative_list_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_list_end(
        parser,
        token,
        Some(
            lxb_css_selectors_state_relative_list_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_relative(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_relative_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_relative_list_wo_root(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_relative_handler(
        parser,
        token,
        ctx,
        true_0 != 0,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_selectors_state_relative_wo_root(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_relative_handler(
        parser,
        token,
        ctx,
        false_0 != 0,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_css_selectors_state_relative_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut list: bool,
    mut root: bool,
) -> bool {
    let mut current_block: u64;
    let mut back: lxb_css_parser_state_f = None;
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    match (*token).type_0 as ::core::ffi::c_uint {
        10 => {
            lxb_css_syntax_parser_consume(parser);
            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT;
            return true_0 != 0;
        }
        12 => {
            match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                62 => {
                    current_block = 17859764035508253838;
                    match current_block {
                        12322728166547096196 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING;
                            current_block = 7175849428784450219;
                        }
                        17859764035508253838 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CHILD;
                            current_block = 7175849428784450219;
                        }
                        4052458644377219453 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_SIBLING;
                            current_block = 7175849428784450219;
                        }
                        _ => {
                            token = lxb_css_syntax_token_next((*parser).tkz);
                            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                            }
                            if (*token).type_0 as ::core::ffi::c_uint
                                == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                && (*(token as *mut lxb_css_syntax_token_delim_t)).character
                                    == '|' as i32 as lxb_codepoint_t
                            {
                                lxb_css_syntax_parser_consume(parser);
                                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CELL;
                                current_block = 7175849428784450219;
                            } else {
                                current_block = 4009627538208928747;
                            }
                        }
                    }
                    match current_block {
                        4009627538208928747 => {}
                        _ => {
                            lxb_css_syntax_parser_consume(parser);
                        }
                    }
                }
                43 => {
                    current_block = 4052458644377219453;
                    match current_block {
                        12322728166547096196 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING;
                            current_block = 7175849428784450219;
                        }
                        17859764035508253838 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CHILD;
                            current_block = 7175849428784450219;
                        }
                        4052458644377219453 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_SIBLING;
                            current_block = 7175849428784450219;
                        }
                        _ => {
                            token = lxb_css_syntax_token_next((*parser).tkz);
                            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                            }
                            if (*token).type_0 as ::core::ffi::c_uint
                                == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                && (*(token as *mut lxb_css_syntax_token_delim_t)).character
                                    == '|' as i32 as lxb_codepoint_t
                            {
                                lxb_css_syntax_parser_consume(parser);
                                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CELL;
                                current_block = 7175849428784450219;
                            } else {
                                current_block = 4009627538208928747;
                            }
                        }
                    }
                    match current_block {
                        4009627538208928747 => {}
                        _ => {
                            lxb_css_syntax_parser_consume(parser);
                        }
                    }
                }
                126 => {
                    current_block = 12322728166547096196;
                    match current_block {
                        12322728166547096196 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING;
                            current_block = 7175849428784450219;
                        }
                        17859764035508253838 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CHILD;
                            current_block = 7175849428784450219;
                        }
                        4052458644377219453 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_SIBLING;
                            current_block = 7175849428784450219;
                        }
                        _ => {
                            token = lxb_css_syntax_token_next((*parser).tkz);
                            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                            }
                            if (*token).type_0 as ::core::ffi::c_uint
                                == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                && (*(token as *mut lxb_css_syntax_token_delim_t)).character
                                    == '|' as i32 as lxb_codepoint_t
                            {
                                lxb_css_syntax_parser_consume(parser);
                                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CELL;
                                current_block = 7175849428784450219;
                            } else {
                                current_block = 4009627538208928747;
                            }
                        }
                    }
                    match current_block {
                        4009627538208928747 => {}
                        _ => {
                            lxb_css_syntax_parser_consume(parser);
                        }
                    }
                }
                124 => {
                    current_block = 17184494082806500326;
                    match current_block {
                        12322728166547096196 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING;
                            current_block = 7175849428784450219;
                        }
                        17859764035508253838 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CHILD;
                            current_block = 7175849428784450219;
                        }
                        4052458644377219453 => {
                            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_SIBLING;
                            current_block = 7175849428784450219;
                        }
                        _ => {
                            token = lxb_css_syntax_token_next((*parser).tkz);
                            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                            }
                            if (*token).type_0 as ::core::ffi::c_uint
                                == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                && (*(token as *mut lxb_css_syntax_token_delim_t)).character
                                    == '|' as i32 as lxb_codepoint_t
                            {
                                lxb_css_syntax_parser_consume(parser);
                                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CELL;
                                current_block = 7175849428784450219;
                            } else {
                                current_block = 4009627538208928747;
                            }
                        }
                    }
                    match current_block {
                        4009627538208928747 => {}
                        _ => {
                            lxb_css_syntax_parser_consume(parser);
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    back = (if php_zend_type_core::value_is_nonzero(list as ::core::ffi::c_int) {
        Some(
            lxb_css_selectors_state_complex_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    } else {
        Some(
            lxb_css_selectors_state_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        )
    }) as lxb_css_parser_state_f;
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_compound_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        back,
        ctx,
        root,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_complex(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_complex_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_complex_wo_root(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_complex_handler(parser, token, ctx, false_0 != 0);
}
unsafe extern "C" fn lxb_css_selectors_state_complex_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut root: bool,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_compound_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_complex_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        root,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_complex_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut current_block: u64;
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    loop {
        match (*token).type_0 as ::core::ffi::c_uint {
            10 => {
                lxb_css_syntax_parser_consume(parser);
                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT;
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
            }
            28 => return lxb_css_selectors_done(parser),
            12 => {
                match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                    62 => {
                        current_block = 6813406183669001822;
                        break;
                    }
                    43 => {
                        current_block = 3713501895033794924;
                        break;
                    }
                    126 => {
                        current_block = 12709227934713942414;
                        break;
                    }
                    124 => {
                        current_block = 10729282959712923086;
                        break;
                    }
                    _ => {
                        current_block = 8550501873951870930;
                        break;
                    }
                }
            }
            20 => return lxb_css_selectors_done(parser),
            _ => {
                if (*selectors).combinator as ::core::ffi::c_uint
                    != LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 12888470236307455537;
                    break;
                } else {
                    current_block = 9934969718043394055;
                    break;
                }
            }
        }
    }
    match current_block {
        10729282959712923086 => {
            token = lxb_css_syntax_token_next((*parser).tkz);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                    as ::core::ffi::c_uint
                && (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    == '|' as i32 as lxb_codepoint_t
            {
                lxb_css_syntax_parser_consume(parser);
                (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CELL;
                current_block = 14648156034262866959;
            } else {
                current_block = 9934969718043394055;
            }
        }
        8550501873951870930 => {
            if (*selectors).combinator as ::core::ffi::c_uint
                != LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                current_block = 12888470236307455537;
            } else {
                current_block = 9934969718043394055;
            }
        }
        6813406183669001822 => {
            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CHILD;
            current_block = 14648156034262866959;
        }
        3713501895033794924 => {
            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_SIBLING;
            current_block = 14648156034262866959;
        }
        12709227934713942414 => {
            (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING;
            current_block = 14648156034262866959;
        }
        _ => {}
    }
    match current_block {
        12888470236307455537 => {
            lxb_css_selectors_done(parser);
            return lxb_css_parser_unexpected(parser);
        }
        14648156034262866959 => {
            lxb_css_syntax_parser_consume(parser);
        }
        _ => {}
    }
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_compound_handler
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_compound_list(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_compound_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_compound_list_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_compound_list_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_list_end(
        parser,
        token,
        Some(
            lxb_css_selectors_state_compound_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_compound(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_compound_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_compound_wo_root(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    list = lxb_css_selector_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    lxb_css_selectors_list_append_next((*parser).selectors, list);
    (*list).parent = (*(*parser).selectors).parent;
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_compound_handler
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_compound_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    loop {
        lxb_css_parser_state_set(
            parser,
            Some(
                lxb_css_selectors_state_compound_sub
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
        );
        match (*token).type_0 as ::core::ffi::c_uint {
            4 => {
                status = lxb_css_selectors_state_hash(parser, token);
                current_block = 6717214610478484138;
                break;
            }
            12 => {
                match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                    46 => {
                        current_block = 12485585037491154495;
                        break;
                    }
                    124 | 42 => {
                        current_block = 1673067698532875142;
                        break;
                    }
                    _ => {
                        current_block = 10284133999228003982;
                        break;
                    }
                }
            }
            1 => {
                status = lxb_css_selectors_state_element(parser, token);
                current_block = 6717214610478484138;
                break;
            }
            21 => {
                lxb_css_syntax_parser_consume(parser);
                status = lxb_css_selectors_state_attribute(parser);
                current_block = 6717214610478484138;
                break;
            }
            18 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 12124785117276362961;
                    break;
                } else {
                    current_block = 7175849428784450219;
                    break;
                }
            }
            10 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
            }
            28 => {
                selectors = (*parser).selectors;
                if (*selectors).combinator as ::core::ffi::c_uint
                    > LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                    || (*(*selectors).list_last).first.is_null()
                {
                    current_block = 10284133999228003982;
                    break;
                } else {
                    current_block = 1847472278776910194;
                    break;
                }
            }
            _ => {
                current_block = 10284133999228003982;
                break;
            }
        }
    }
    match current_block {
        7175849428784450219 => {
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    lxb_css_parser_state_set(
                        parser,
                        Some(
                            lxb_css_selectors_state_compound_pseudo
                                as unsafe extern "C" fn(
                                    *mut lxb_css_parser_t,
                                    *const lxb_css_syntax_token_t,
                                    *mut ::core::ffi::c_void,
                                ) -> bool,
                        ),
                    );
                    status = lxb_css_selectors_state_pseudo_element(parser, token);
                } else {
                    if (*token).type_0 as ::core::ffi::c_uint
                        != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        return lxb_css_parser_unexpected(parser);
                    }
                    status = lxb_css_selectors_state_pseudo_element_function(
                        parser,
                        token,
                        Some(
                            lxb_css_selectors_state_compound_pseudo
                                as unsafe extern "C" fn(
                                    *mut lxb_css_parser_t,
                                    *const lxb_css_syntax_token_t,
                                    *mut ::core::ffi::c_void,
                                ) -> bool,
                        ),
                    );
                }
                current_block = 6717214610478484138;
            } else if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                current_block = 10284133999228003982;
            } else {
                status = lxb_css_selectors_state_pseudo_class_function(
                    parser,
                    token,
                    Some(
                        lxb_css_selectors_state_compound_sub
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                            ) -> bool,
                    ),
                );
                current_block = 6717214610478484138;
            }
        }
        12485585037491154495 => {
            lxb_css_syntax_parser_consume(parser);
            status = lxb_css_selectors_state_class(parser, token);
            current_block = 6717214610478484138;
        }
        1673067698532875142 => {
            status = lxb_css_selectors_state_element_ns(parser, token);
            current_block = 6717214610478484138;
        }
        12124785117276362961 => {
            status = lxb_css_selectors_state_pseudo_class(parser, token);
            current_block = 6717214610478484138;
        }
        1847472278776910194 => return lxb_css_selectors_done(parser),
        _ => {}
    }
    match current_block {
        6717214610478484138 => {
            if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return true_0 != 0;
            }
            if status
                == LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t
            {
                return lxb_css_parser_memory_fail(parser);
            }
        }
        _ => {}
    }
    lxb_css_parser_states_to_root(parser);
    lxb_css_parser_states_set_back(parser);
    return lxb_css_parser_unexpected(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_compound_sub(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut status: lxb_status_t = 0;
    match (*token).type_0 as ::core::ffi::c_uint {
        4 => {
            status = lxb_css_selectors_state_hash(parser, token);
        }
        12 => {
            match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                46 => {
                    lxb_css_syntax_parser_consume(parser);
                    status = lxb_css_selectors_state_class(parser, token);
                }
                _ => return lxb_css_parser_states_set_back(parser),
            }
        }
        21 => {
            lxb_css_syntax_parser_consume(parser);
            status = lxb_css_selectors_state_attribute(parser);
        }
        18 => {
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
            }
            if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                status = lxb_css_selectors_state_pseudo_class(parser, token);
            } else if (*token).type_0 as ::core::ffi::c_uint
                == LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    lxb_css_parser_state_set(
                        parser,
                        Some(
                            lxb_css_selectors_state_compound_pseudo
                                as unsafe extern "C" fn(
                                    *mut lxb_css_parser_t,
                                    *const lxb_css_syntax_token_t,
                                    *mut ::core::ffi::c_void,
                                ) -> bool,
                        ),
                    );
                    status = lxb_css_selectors_state_pseudo_element(parser, token);
                } else {
                    if (*token).type_0 as ::core::ffi::c_uint
                        != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        return lxb_css_parser_unexpected(parser);
                    }
                    status = lxb_css_selectors_state_pseudo_element_function(
                        parser,
                        token,
                        Some(
                            lxb_css_selectors_state_compound_pseudo
                                as unsafe extern "C" fn(
                                    *mut lxb_css_parser_t,
                                    *const lxb_css_syntax_token_t,
                                    *mut ::core::ffi::c_void,
                                ) -> bool,
                        ),
                    );
                }
            } else {
                if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return lxb_css_parser_unexpected(parser);
                }
                status = lxb_css_selectors_state_pseudo_class_function(
                    parser,
                    token,
                    Some(
                        lxb_css_selectors_state_compound_sub
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                            ) -> bool,
                    ),
                );
            }
        }
        _ => return lxb_css_parser_states_set_back(parser),
    }
    if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return true_0 != 0;
    }
    if status == LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_css_parser_memory_fail(parser);
    }
    return lxb_css_parser_unexpected(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_compound_pseudo(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut status: lxb_status_t = 0;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_states_set_back(parser);
    }
    lxb_css_syntax_parser_consume(parser);
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        status = lxb_css_selectors_state_pseudo_class(parser, token);
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
        }
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            status = lxb_css_selectors_state_pseudo_element(parser, token);
        } else if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            status = lxb_css_selectors_state_pseudo_element_function(
                parser,
                token,
                Some(
                    lxb_css_selectors_state_compound_pseudo
                        as unsafe extern "C" fn(
                            *mut lxb_css_parser_t,
                            *const lxb_css_syntax_token_t,
                            *mut ::core::ffi::c_void,
                        ) -> bool,
                ),
            );
        } else {
            return lxb_css_parser_unexpected(parser)
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_unexpected(parser)
    } else {
        status = lxb_css_selectors_state_pseudo_class_function(
            parser,
            token,
            Some(
                lxb_css_selectors_state_compound_pseudo
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
        );
    }
    if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return true_0 != 0;
    }
    if status == LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_css_parser_memory_fail(parser);
    }
    return lxb_css_parser_unexpected(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_simple_list(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_simple_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_simple_list_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_simple_list_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_selectors_state_list_end(
        parser,
        token,
        Some(
            lxb_css_selectors_state_simple_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_simple(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    states = lxb_css_parser_states_next(
        parser,
        Some(
            lxb_css_selectors_state_simple_wo_root
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        Some(
            lxb_css_selectors_state_end
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        ctx,
        true_0 != 0,
    );
    if php_zend_type_core::ptr_is_absent(states.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_simple_wo_root(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    list = lxb_css_selector_list_create((*parser).memory);
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return lxb_css_parser_memory_fail(parser);
    }
    lxb_css_selectors_list_append_next((*parser).selectors, list);
    (*list).parent = (*(*parser).selectors).parent;
    lxb_css_parser_state_set(
        parser,
        Some(
            lxb_css_selectors_state_simple_handler
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
    );
    return false_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_simple_handler(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    loop {
        lxb_css_parser_state_set(
            parser,
            Some(
                lxb_css_selectors_state_simple_back
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
        );
        match (*token).type_0 as ::core::ffi::c_uint {
            4 => {
                status = lxb_css_selectors_state_hash(parser, token);
                current_block = 11459959175219260272;
                break;
            }
            12 => {
                match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                    46 => {
                        current_block = 324709762913668596;
                        break;
                    }
                    124 | 42 => {
                        current_block = 18122161107652318248;
                        break;
                    }
                    _ => {
                        current_block = 15300651696957266594;
                        break;
                    }
                }
            }
            1 => {
                status = lxb_css_selectors_state_element(parser, token);
                current_block = 11459959175219260272;
                break;
            }
            21 => {
                lxb_css_syntax_parser_consume(parser);
                status = lxb_css_selectors_state_attribute(parser);
                current_block = 11459959175219260272;
                break;
            }
            18 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 13242334135786603907;
                    break;
                } else {
                    current_block = 2370887241019905314;
                    break;
                }
            }
            10 => {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(parser, (*(*parser).tkz).status);
                }
            }
            28 => return lxb_css_parser_states_set_back(parser),
            _ => {
                current_block = 15300651696957266594;
                break;
            }
        }
    }
    match current_block {
        2370887241019905314 => {
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                current_block = 15300651696957266594;
            } else {
                status = lxb_css_selectors_state_pseudo_class_function(
                    parser,
                    token,
                    Some(
                        lxb_css_selectors_state_simple_back
                            as unsafe extern "C" fn(
                                *mut lxb_css_parser_t,
                                *const lxb_css_syntax_token_t,
                                *mut ::core::ffi::c_void,
                            ) -> bool,
                    ),
                );
                current_block = 11459959175219260272;
            }
        }
        324709762913668596 => {
            lxb_css_syntax_parser_consume(parser);
            status = lxb_css_selectors_state_class(parser, token);
            current_block = 11459959175219260272;
        }
        18122161107652318248 => {
            status = lxb_css_selectors_state_element_ns(parser, token);
            current_block = 11459959175219260272;
        }
        13242334135786603907 => {
            status = lxb_css_selectors_state_pseudo_class(parser, token);
            current_block = 11459959175219260272;
        }
        _ => {}
    }
    match current_block {
        11459959175219260272 => {
            if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return true_0 != 0;
            }
            if status
                == LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t
            {
                return lxb_css_parser_memory_fail(parser);
            }
        }
        _ => {}
    }
    lxb_css_parser_states_set_back(parser);
    return lxb_css_parser_unexpected(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_simple_back(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_parser_states_set_back(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_hash(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut last: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    selectors = (*parser).selectors;
    last = (*selectors).list_last;
    if php_zend_type_core::ptr_is_absent((*selectors).parent.is_null()) {
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 18 as ::core::ffi::c_int)
            | ((*last).specificity >> 18 as ::core::ffi::c_int
                & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                    << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as lxb_css_selector_specificity_t)
                    << 9 as ::core::ffi::c_int))
                .wrapping_add(1 as lxb_css_selector_specificity_t)
                << 18 as ::core::ffi::c_int;
    } else if (*last).specificity >> 18 as ::core::ffi::c_int
        & !LXB_CSS_SELECTOR_SPECIFICITY_MASK == 0 as uint32_t
    {
        if (*selectors).combinator as ::core::ffi::c_uint
            != LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*last).specificity = 0 as lxb_css_selector_specificity_t;
        }
        (*last).specificity = (*last).specificity
            & !(((1 as ::core::ffi::c_int as lxb_css_selector_specificity_t)
                << 9 as ::core::ffi::c_int)
                .wrapping_sub(1 as lxb_css_selector_specificity_t)
                << 18 as ::core::ffi::c_int)
            | ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int)
                as lxb_css_selector_specificity_t;
    }
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ID;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    lxb_css_syntax_parser_consume(parser);
    return status;
}
unsafe extern "C" fn lxb_css_selectors_state_class(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return (*(*parser).tkz).status;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        selectors = (*parser).selectors;
        lxb_css_selectors_state_specificity_set_b(selectors);
        selector = lxb_css_selector_create((*selectors).list_last);
        if php_zend_type_core::ptr_is_absent(selector.is_null()) {
            return lxb_css_parser_memory_fail(parser) as lxb_status_t;
        }
        lxb_css_selectors_append_next(selectors, selector);
        (*selector).combinator = (*selectors).combinator;
        (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
        (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_CLASS;
        status = lxb_css_syntax_token_string_dup(
            token as *mut lxb_css_syntax_token_string_t,
            &raw mut (*selector).name,
            (*(*parser).memory).mraw,
        );
        lxb_css_syntax_parser_consume(parser);
        return status;
    }
    return lxb_css_parser_unexpected_status(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_element_ns(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ANY;
    (*selector).name.data = lexbor_mraw_alloc((*(*parser).memory).mraw, 2 as size_t)
        as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*selector).name.data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    *(*selector).name.data.offset(0 as ::core::ffi::c_int as isize) = '*' as i32
        as lxb_char_t;
    *(*selector).name.data.offset(1 as ::core::ffi::c_int as isize) = '\0' as i32
        as lxb_char_t;
    (*selector).name.length = 1 as size_t;
    if (*(token as *mut lxb_css_syntax_token_delim_t)).character
        == '*' as i32 as lxb_codepoint_t
    {
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_selectors_state_ns(parser, selector);
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_selectors_state_ns_ident(parser, selector);
}
unsafe extern "C" fn lxb_css_selectors_state_element(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    selectors = (*parser).selectors;
    lxb_css_selectors_state_specificity_set_c(selectors);
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ELEMENT;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    lxb_css_syntax_parser_consume(parser);
    return lxb_css_selectors_state_ns(parser, selector);
}
unsafe extern "C" fn lxb_css_selectors_state_attribute(
    mut parser: *mut lxb_css_parser_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut modifier: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    let mut attribute: *mut lxb_css_selector_attribute_t = ::core::ptr::null_mut::<
        lxb_css_selector_attribute_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return (*(*parser).tkz).status;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return (*(*parser).tkz).status;
        }
    }
    match (*token).type_0 as ::core::ffi::c_uint {
        12 => {
            if (*(token as *mut lxb_css_syntax_token_delim_t)).character
                != '|' as i32 as lxb_codepoint_t
            {
                current_block = 15117861947786041242;
            } else {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 15117861947786041242;
                } else {
                    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ATTRIBUTE;
                    (*selector).ns.data = lexbor_mraw_alloc(
                        (*(*parser).memory).mraw,
                        2 as size_t,
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent((*selector).ns.data.is_null()) {
                        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    *(*selector).ns.data.offset(0 as ::core::ffi::c_int as isize) = '*'
                        as i32 as lxb_char_t;
                    *(*selector).ns.data.offset(1 as ::core::ffi::c_int as isize) = '\0'
                        as i32 as lxb_char_t;
                    (*selector).ns.length = 1 as size_t;
                    status = lxb_css_syntax_token_string_dup(
                        token as *mut lxb_css_syntax_token_string_t,
                        &raw mut (*selector).name,
                        (*(*parser).memory).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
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
                    current_block = 10213293998891106930;
                }
            }
        }
        1 => {
            (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ATTRIBUTE;
            status = lxb_css_syntax_token_string_dup(
                token as *mut lxb_css_syntax_token_string_t,
                &raw mut (*selector).name,
                (*(*parser).memory).mraw,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return (*(*parser).tkz).status;
            }
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                    as ::core::ffi::c_uint
                || (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    != '|' as i32 as lxb_codepoint_t
            {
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
                current_block = 10213293998891106930;
            } else {
                lxb_css_syntax_parser_consume(parser);
                token = lxb_css_syntax_parser_token(parser);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return (*(*parser).tkz).status;
                }
                if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    attribute = &raw mut (*selector).u.attribute;
                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                    current_block = 5321807372746156467;
                } else {
                    (*selector).ns = (*selector).name;
                    lexbor_str_clean_all(&raw mut (*selector).name);
                    status = lxb_css_syntax_token_string_dup(
                        token as *mut lxb_css_syntax_token_string_t,
                        &raw mut (*selector).name,
                        (*(*parser).memory).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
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
                    current_block = 10213293998891106930;
                }
            }
        }
        _ => {
            current_block = 15117861947786041242;
        }
    }
    match current_block {
        10213293998891106930 => {
            attribute = &raw mut (*selector).u.attribute;
            match (*token).type_0 as ::core::ffi::c_uint {
                22 => {
                    current_block = 10395375749316210741;
                }
                12 => {
                    match (*(token as *mut lxb_css_syntax_token_delim_t)).character {
                        126 => {
                            current_block = 8910832212690981194;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        124 => {
                            current_block = 2635392693142315671;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        94 => {
                            current_block = 6887316770602260123;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        36 => {
                            current_block = 6190224796226280489;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        42 => {
                            current_block = 5039719549998545727;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        61 => {
                            current_block = 12554867728871092036;
                            match current_block {
                                5039719549998545727 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUBSTRING;
                                    current_block = 3812947724376655173;
                                }
                                8910832212690981194 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_INCLUDE;
                                    current_block = 3812947724376655173;
                                }
                                2635392693142315671 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_DASH;
                                    current_block = 3812947724376655173;
                                }
                                6887316770602260123 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_PREFIX;
                                    current_block = 3812947724376655173;
                                }
                                6190224796226280489 => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_SUFFIX;
                                    current_block = 3812947724376655173;
                                }
                                _ => {
                                    (*attribute).match_0 = LXB_CSS_SELECTOR_MATCH_EQUAL;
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
                                    current_block = 17223302018290451288;
                                }
                            }
                            match current_block {
                                17223302018290451288 => {}
                                _ => {
                                    lxb_css_syntax_parser_consume(parser);
                                    token = lxb_css_syntax_parser_token(parser);
                                    if php_zend_type_core::ptr_is_absent(token.is_null()) {
                                        return (*(*parser).tkz).status;
                                    }
                                    current_block = 5321807372746156467;
                                }
                            }
                        }
                        _ => {
                            current_block = 15117861947786041242;
                        }
                    }
                }
                _ => {
                    current_block = 15117861947786041242;
                }
            }
        }
        _ => {}
    }
    match current_block {
        5321807372746156467 => {
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                    as ::core::ffi::c_uint
                || (*(token as *mut lxb_css_syntax_token_delim_t)).character
                    != '=' as i32 as lxb_codepoint_t
            {
                current_block = 15117861947786041242;
            } else {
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
                current_block = 17223302018290451288;
            }
        }
        _ => {}
    }
    match current_block {
        17223302018290451288 => {
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN_STRING as ::core::ffi::c_int
                    as ::core::ffi::c_uint
                && (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
            {
                current_block = 15117861947786041242;
            } else {
                status = lxb_css_syntax_token_string_dup(
                    token as *mut lxb_css_syntax_token_string_t,
                    &raw mut (*attribute).value,
                    (*(*parser).memory).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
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
                if (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_RS_BRACKET as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 10395375749316210741;
                } else if (*token).type_0 as ::core::ffi::c_uint
                    != LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block = 15117861947786041242;
                } else {
                    modifier = *(*(token as *mut lxb_css_syntax_token_string_t)).data;
                    match modifier as ::core::ffi::c_int {
                        105 => {
                            current_block = 14545058271346994353;
                            match current_block {
                                6730157465675062711 => {
                                    (*attribute).modifier = LXB_CSS_SELECTOR_MODIFIER_S;
                                }
                                _ => {
                                    (*attribute).modifier = LXB_CSS_SELECTOR_MODIFIER_I;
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
                            if (*token).type_0 as ::core::ffi::c_uint
                                != LXB_CSS_SYNTAX_TOKEN_RS_BRACKET as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                current_block = 15117861947786041242;
                            } else {
                                current_block = 10395375749316210741;
                            }
                        }
                        115 => {
                            current_block = 6730157465675062711;
                            match current_block {
                                6730157465675062711 => {
                                    (*attribute).modifier = LXB_CSS_SELECTOR_MODIFIER_S;
                                }
                                _ => {
                                    (*attribute).modifier = LXB_CSS_SELECTOR_MODIFIER_I;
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
                            if (*token).type_0 as ::core::ffi::c_uint
                                != LXB_CSS_SYNTAX_TOKEN_RS_BRACKET as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                current_block = 15117861947786041242;
                            } else {
                                current_block = 10395375749316210741;
                            }
                        }
                        _ => {
                            current_block = 15117861947786041242;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        15117861947786041242 => return lxb_css_parser_unexpected_status(parser),
        _ => {
            lxb_css_selectors_state_specificity_set_b(selectors);
            lxb_css_syntax_parser_consume(parser);
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
    };
}
unsafe extern "C" fn lxb_css_selectors_state_ns(
    mut parser: *mut lxb_css_parser_t,
    mut selector: *mut lxb_css_selector_t,
) -> lxb_status_t {
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return (*(*parser).tkz).status;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(token as *mut lxb_css_syntax_token_delim_t)).character
            == '|' as i32 as lxb_codepoint_t
    {
        lxb_css_syntax_parser_consume(parser);
        return lxb_css_selectors_state_ns_ident(parser, selector);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selectors_state_ns_ident(
    mut parser: *mut lxb_css_parser_t,
    mut selector: *mut lxb_css_selector_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut token: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    token = lxb_css_syntax_parser_token(parser);
    if php_zend_type_core::ptr_is_absent(token.is_null()) {
        return (*(*parser).tkz).status;
    }
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        selectors = (*parser).selectors;
        lxb_css_selectors_state_specificity_set_c(selectors);
        (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ELEMENT;
        (*selector).ns = (*selector).name;
        lexbor_str_clean_all(&raw mut (*selector).name);
        status = lxb_css_syntax_token_string_dup(
            token as *mut lxb_css_syntax_token_string_t,
            &raw mut (*selector).name,
            (*(*parser).memory).mraw,
        );
        lxb_css_syntax_parser_consume(parser);
        return status;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(token as *mut lxb_css_syntax_token_delim_t)).character
            == '*' as i32 as lxb_codepoint_t
    {
        lxb_css_syntax_parser_consume(parser);
        (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_ANY;
        (*selector).ns = (*selector).name;
        (*selector).name.data = lexbor_mraw_alloc((*(*parser).memory).mraw, 2 as size_t)
            as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent((*selector).name.data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        *(*selector).name.data.offset(0 as ::core::ffi::c_int as isize) = '*' as i32
            as lxb_char_t;
        *(*selector).name.data.offset(1 as ::core::ffi::c_int as isize) = '\0' as i32
            as lxb_char_t;
        (*selector).name.length = 1 as size_t;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_css_parser_unexpected_status(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_class(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut pseudo: *const lxb_css_selectors_pseudo_data_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    pseudo = lxb_css_selector_pseudo_class_by_name(
        (*selector).name.data,
        (*selector).name.length,
    );
    if php_zend_type_core::ptr_is_absent(pseudo.is_null()) {
        return lxb_css_parser_unexpected_status(parser);
    }
    match (*pseudo).id {
        5 | 6 | 13 | 14 | 15 | 16 | 18 | 19 | 20 | 24 | 28 | 29 | 35 | 36 | 37 | 38 | 39
        | 40 | 41 => {
            msg = lxb_css_log_not_supported(
                (*parser).log,
                &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
                (*selector).name.data as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                return lxb_css_parser_memory_fail(parser) as lxb_status_t;
            }
            return lxb_css_parser_unexpected_status(parser);
        }
        _ => {}
    }
    (*selector).u.pseudo.type_0 = (*pseudo).id;
    (*selector).u.pseudo.data = NULL;
    lxb_css_syntax_parser_consume(parser);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_class_function(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut success: lxb_css_parser_state_f,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut func: *const lxb_css_selectors_pseudo_data_func_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_func_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    func = lxb_css_selector_pseudo_class_function_by_name(
        (*selector).name.data,
        (*selector).name.length,
    );
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        return lxb_css_parser_unexpected_status(parser);
    }
    match (*func).id {
        2 | 5 | 9 | 11 => {
            msg = lxb_css_log_not_supported(
                (*parser).log,
                &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
                (*selector).name.data as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                current_block = 1768653292398310198;
            } else {
                return lxb_css_parser_unexpected_status(parser)
            }
        }
        8 | 10 => {
            lxb_css_selectors_state_specificity_set_b(selectors);
            current_block = 17478428563724192186;
        }
        _ => {
            current_block = 17478428563724192186;
        }
    }
    match current_block {
        17478428563724192186 => {
            (*selector).u.pseudo.type_0 = (*func).id;
            (*selector).u.pseudo.data = NULL;
            (*selectors).combinator = (*func).combinator;
            (*selectors).comb_default = (*func).combinator;
            (*selectors).parent = selector;
            rule = lxb_css_syntax_consume_function(
                parser,
                token,
                &raw const (*func).cb,
                success,
                (*selectors).list_last as *mut ::core::ffi::c_void,
            );
            if php_zend_type_core::ptr_is_present(rule.is_null()) {
                lxb_css_syntax_parser_consume(parser);
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        }
        _ => {}
    }
    lxb_css_parser_memory_fail(parser);
    return (*parser).status;
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_element(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut pseudo: *const lxb_css_selectors_pseudo_data_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    pseudo = lxb_css_selector_pseudo_element_by_name(
        (*selector).name.data,
        (*selector).name.length,
    );
    if php_zend_type_core::ptr_is_absent(pseudo.is_null()) {
        return lxb_css_parser_unexpected_status(parser);
    }
    match (*pseudo).id {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => {
            msg = lxb_css_log_not_supported(
                (*parser).log,
                &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
                (*selector).name.data as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(msg.is_null()) {
                lxb_css_parser_memory_fail(parser);
                return (*parser).status;
            }
            return lxb_css_parser_unexpected_status(parser);
        }
        _ => {}
    }
    (*selector).u.pseudo.type_0 = (*pseudo).id;
    (*selector).u.pseudo.data = NULL;
    lxb_css_syntax_parser_consume(parser);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_selectors_state_pseudo_element_function(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut success: lxb_css_parser_state_f,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = ::core::ptr::null_mut::<
        lxb_css_selectors_t,
    >();
    let mut rule: *mut lxb_css_syntax_rule_t = ::core::ptr::null_mut::<
        lxb_css_syntax_rule_t,
    >();
    let mut func: *const lxb_css_selectors_pseudo_data_func_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_func_t,
    >();
    selectors = (*parser).selectors;
    selector = lxb_css_selector_create((*selectors).list_last);
    if php_zend_type_core::ptr_is_absent(selector.is_null()) {
        return lxb_css_parser_memory_fail(parser) as lxb_status_t;
    }
    lxb_css_selectors_append_next(selectors, selector);
    (*selector).combinator = (*selectors).combinator;
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selector).type_0 = LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT_FUNCTION;
    status = lxb_css_syntax_token_string_dup(
        token as *mut lxb_css_syntax_token_string_t,
        &raw mut (*selector).name,
        (*(*parser).memory).mraw,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    func = lxb_css_selector_pseudo_element_function_by_name(
        (*selector).name.data,
        (*selector).name.length,
    );
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        return lxb_css_parser_unexpected_status(parser);
    }
    (*selector).u.pseudo.type_0 = (*func).id;
    (*selector).u.pseudo.data = NULL;
    (*selectors).combinator = (*func).combinator;
    (*selectors).comb_default = (*func).combinator;
    (*selectors).parent = selector;
    rule = lxb_css_syntax_consume_function(
        parser,
        token,
        &raw const (*func).cb,
        success,
        (*selectors).list_last as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_absent(rule.is_null()) {
        lxb_css_parser_memory_fail(parser);
        return (*parser).status;
    }
    lxb_css_syntax_parser_consume(parser);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_css_selectors_state_restore_combinator(
    mut selectors: *mut lxb_css_selectors_t,
) {
    let mut parent: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut comb_default: lxb_css_selector_combinator_t = LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT;
    let mut data_func: *const lxb_css_selectors_pseudo_data_func_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_func_t,
    >();
    comb_default = LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT;
    if php_zend_type_core::ptr_is_present((*selectors).parent.is_null()) {
        parent = (*selectors).parent;
        if (*parent).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            data_func = lxb_css_selector_pseudo_class_function_by_id(
                (*parent).u.pseudo.type_0,
            );
        } else {
            data_func = lxb_css_selector_pseudo_element_function_by_id(
                (*parent).u.pseudo.type_0,
            );
        }
        comb_default = (*data_func).combinator;
    }
    (*selectors).combinator = LXB_CSS_SELECTOR_COMBINATOR_CLOSE;
    (*selectors).comb_default = comb_default;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_function_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut cy: bool = false;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_log_format(
            (*parser).log,
            LXB_CSS_LOG_SYNTAX_ERROR,
            b"%s. End Of File in pseudo function\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent((*selectors).list_last.is_null()) {
        lxb_css_selectors_state_restore_parent(
            selectors,
            ctx as *mut lxb_css_selector_list_t,
        );
        selector = (*(*selectors).list_last).last;
        cy = (*selector).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION as ::core::ffi::c_int
                as ::core::ffi::c_uint;
        cy = lxb_css_selector_pseudo_function_can_empty((*selector).u.pseudo.type_0, cy);
        if cy {
            lxb_css_parser_set_ok(parser);
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        lxb_css_log_format(
            (*parser).log,
            LXB_CSS_LOG_SYNTAX_ERROR,
            b"%s. Pseudo function can't be empty: %S()\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
            &raw mut (*selector).name,
        );
        lxb_css_selector_remove(selector);
        lxb_css_selector_destroy(selector);
        lxb_css_parser_failed_set_by_id(parser, -(1 as ::core::ffi::c_int), true_0 != 0);
        (*selectors).err_in_function = true_0 != 0;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    } else {
        lxb_css_selectors_state_restore_parent(
            selectors,
            ctx as *mut lxb_css_selector_list_t,
        );
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_function_forgiving(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    return lxb_css_selectors_state_forgiving_cb(
        parser,
        token,
        ctx,
        Some(
            lxb_css_selectors_state_complex_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        failed,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_selectors_state_function_forgiving_relative(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    return lxb_css_selectors_state_forgiving_cb(
        parser,
        token,
        ctx,
        Some(
            lxb_css_selectors_state_relative_list
                as unsafe extern "C" fn(
                    *mut lxb_css_parser_t,
                    *const lxb_css_syntax_token_t,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        failed,
    );
}
unsafe extern "C" fn lxb_css_selectors_state_forgiving_cb(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut state: lxb_css_parser_state_f,
    mut failed: bool,
) -> lxb_status_t {
    let mut cy: bool = false;
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    lxb_css_parser_set_ok(parser);
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_log_format(
            (*parser).log,
            LXB_CSS_LOG_SYNTAX_ERROR,
            b"%s. End Of File in pseudo function\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent((*selectors).list_last.is_null()) {
        lxb_css_selectors_state_restore_parent(
            selectors,
            ctx as *mut lxb_css_selector_list_t,
        );
        selector = (*(*selectors).list_last).last;
        cy = (*selector).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION as ::core::ffi::c_int
                as ::core::ffi::c_uint;
        cy = lxb_css_selector_pseudo_function_can_empty((*selector).u.pseudo.type_0, cy);
        if cy {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        lxb_css_log_format(
            (*parser).log,
            LXB_CSS_LOG_SYNTAX_ERROR,
            b"%s. Pseudo function can't be empty: %S()\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const lxb_css_selectors_module_name as *const ::core::ffi::c_char,
            &raw mut (*selector).name,
        );
        lxb_css_selector_remove(selector);
        lxb_css_selector_destroy(selector);
        lxb_css_parser_failed_set_by_id(parser, -(1 as ::core::ffi::c_int), true_0 != 0);
        (*selectors).err_in_function = true_0 != 0;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    } else {
        if (*(*selectors).parent).u.pseudo.type_0
            == LXB_CSS_SELECTOR_PSEUDO_CLASS_FUNCTION_WHERE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            (*(*selectors).list_last).specificity = 0 as lxb_css_selector_specificity_t;
        }
        lxb_css_selectors_state_restore_parent(
            selectors,
            ctx as *mut lxb_css_selector_list_t,
        );
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    };
}
unsafe extern "C" fn lxb_css_selectors_state_restore_parent(
    mut selectors: *mut lxb_css_selectors_t,
    mut last: *mut lxb_css_selector_list_t,
) {
    let mut src: uint32_t = 0;
    let mut dst: uint32_t = 0;
    if php_zend_type_core::ptr_is_present((*selectors).list_last.is_null()) && (*selectors).list_last != last {
        dst = (*last).specificity as uint32_t;
        src = (*(*selectors).list_last).specificity as uint32_t;
        (*selectors).list_last = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
        if php_zend_type_core::ptr_is_absent((*last).parent.is_null()) {
            dst = dst
                & !(((1 as ::core::ffi::c_int as uint32_t) << 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 18 as ::core::ffi::c_int)
                | (dst >> 18 as ::core::ffi::c_int
                    & !(((1 as ::core::ffi::c_int as uint32_t)
                        << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                        .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int))
                    .wrapping_add(
                        src >> 18 as ::core::ffi::c_int
                            & !(((1 as ::core::ffi::c_int as uint32_t)
                                << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                                .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int),
                    ) << 18 as ::core::ffi::c_int;
            dst = dst
                & !(((1 as ::core::ffi::c_int as uint32_t) << 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int)
                | (dst >> 9 as ::core::ffi::c_int
                    & !(((1 as ::core::ffi::c_int as uint32_t)
                        << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                        .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int))
                    .wrapping_add(
                        src >> 9 as ::core::ffi::c_int
                            & !(((1 as ::core::ffi::c_int as uint32_t)
                                << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                                .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int),
                    ) << 9 as ::core::ffi::c_int;
            dst = dst
                & !(((1 as ::core::ffi::c_int as uint32_t) << 9 as ::core::ffi::c_int)
                    .wrapping_sub(1 as uint32_t) << 0 as ::core::ffi::c_int)
                | (dst
                    & !(((1 as ::core::ffi::c_int as uint32_t)
                        << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                        .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int))
                    .wrapping_add(
                        src
                            & !(((1 as ::core::ffi::c_int as uint32_t)
                                << 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                                .wrapping_sub(1 as uint32_t) << 9 as ::core::ffi::c_int),
                    );
        } else if (*selectors).combinator as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_COMBINATOR_CLOSE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            dst |= src;
        } else if src > dst {
            dst = src;
        }
        (*last).specificity = dst as lxb_css_selector_specificity_t;
    }
    if php_zend_type_core::ptr_is_present((*selectors).list.is_null()) {
        (*(*last).last).u.pseudo.data = (*selectors).list as *mut ::core::ffi::c_void;
    }
    (*selectors).list_last = last;
    while php_zend_type_core::ptr_is_present((*last).prev.is_null()) {
        last = (*last).prev;
    }
    (*selectors).list = last;
    (*selectors).parent = (*last).parent;
    lxb_css_selectors_state_restore_combinator(selectors);
}
unsafe extern "C" fn lxb_css_selectors_state_list_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut state: lxb_css_parser_state_f,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    if lxb_css_parser_is_failed(parser) {
        token = lxb_css_selectors_state_function_error(parser, token);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_fail(
                parser,
                LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
            );
        }
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return (*(*parser).tkz).status != 0;
        }
    }
    if php_zend_type_core::ptr_is_present((*selectors).parent.is_null()) && php_zend_type_core::ptr_is_present((*selectors).list_last.is_null())
        && !(*(*selectors).list_last).prev.is_null()
    {
        lxb_css_selectors_state_func_specificity(selectors);
    }
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        states = lxb_css_parser_states_current(parser);
        if (*states).root {
            if (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                token = lxb_css_selectors_state_function_error(parser, token);
                if php_zend_type_core::ptr_is_absent(token.is_null()) {
                    return lxb_css_parser_fail(
                        parser,
                        LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                            as lxb_status_t,
                    );
                }
            }
            lxb_css_parser_states_pop(parser);
            return lxb_css_parser_success(parser);
        }
        return lxb_css_selectors_done(parser);
    }
    (*selectors).combinator = (*selectors).comb_default;
    lxb_css_syntax_token_consume((*parser).tkz);
    lxb_css_parser_state_set(parser, state);
    lxb_css_parser_set_ok(parser);
    return true_0 != 0;
}
unsafe extern "C" fn lxb_css_selectors_state_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut states: *mut lxb_css_parser_state_t = ::core::ptr::null_mut::<
        lxb_css_parser_state_t,
    >();
    if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return (*(*parser).tkz).status != 0;
        }
    }
    if lxb_css_parser_is_failed(parser) {
        token = lxb_css_selectors_state_function_error(parser, token);
        if php_zend_type_core::ptr_is_absent(token.is_null()) {
            return lxb_css_parser_fail(
                parser,
                LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t,
            );
        }
    }
    states = lxb_css_parser_states_current(parser);
    if (*states).root {
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            token = lxb_css_selectors_state_function_error(parser, token);
            if php_zend_type_core::ptr_is_absent(token.is_null()) {
                return lxb_css_parser_fail(
                    parser,
                    LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t,
                );
            }
        }
        lxb_css_parser_states_pop(parser);
        return lxb_css_parser_success(parser);
    }
    return lxb_css_selectors_done(parser);
}
unsafe extern "C" fn lxb_css_selectors_state_function_error(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
) -> *const lxb_css_syntax_token_t {
    let mut cy: bool = false;
    let mut comma: bool = false;
    let mut list: *mut lxb_css_selector_list_t = ::core::ptr::null_mut::<
        lxb_css_selector_list_t,
    >();
    let mut selector: *mut lxb_css_selector_t = ::core::ptr::null_mut::<
        lxb_css_selector_t,
    >();
    let mut selectors: *mut lxb_css_selectors_t = (*parser).selectors;
    let mut origin: *const lxb_css_syntax_token_t = ::core::ptr::null::<
        lxb_css_syntax_token_t,
    >();
    let mut func: *const lxb_css_selectors_pseudo_data_func_t = ::core::ptr::null::<
        lxb_css_selectors_pseudo_data_func_t,
    >();
    cy = false_0 != 0;
    comma = true_0 != 0;
    list = (*selectors).list_last;
    selector = (*selectors).parent;
    if php_zend_type_core::ptr_is_present(selector.is_null()) {
        cy = (*selector).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION as ::core::ffi::c_int
                as ::core::ffi::c_uint;
        func = lxb_css_selector_pseudo_function_by_id((*selector).u.pseudo.type_0, cy);
        if php_zend_type_core::ptr_is_absent(func.is_null()) {
            return ::core::ptr::null::<lxb_css_syntax_token_t>();
        }
        cy = (*func).forgiving;
        comma = (*func).comma;
    }
    if !(*selectors).err_in_function {
        origin = lxb_css_syntax_token((*parser).tkz);
        if php_zend_type_core::ptr_is_absent(origin.is_null()) {
            return ::core::ptr::null::<lxb_css_syntax_token_t>();
        }
        if (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            origin = token;
        } else if (*origin).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            origin = ::core::ptr::null::<lxb_css_syntax_token_t>();
        }
        if php_zend_type_core::ptr_is_present(origin.is_null()) {
            if lxb_css_syntax_token_error(
                    parser,
                    origin,
                    b"Selectors\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                return ::core::ptr::null::<lxb_css_syntax_token_t>();
            }
        }
    }
    (*selectors).err_in_function = false_0 != 0;
    if cy {
        lxb_css_selector_list_selectors_remove(selectors, list);
        lxb_css_selector_list_destroy(list);
        while php_zend_type_core::ptr_is_present(token.is_null())
            && (*token).type_0 as ::core::ffi::c_uint
                != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if comma as ::core::ffi::c_int == true_0
                && (*token).type_0 as ::core::ffi::c_uint
                    == LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                && lxb_css_parser_rule_deep(parser) == 0 as size_t
            {
                break;
            }
            lxb_css_syntax_parser_consume(parser);
            token = lxb_css_syntax_parser_token(parser);
        }
        return token;
    }
    lxb_css_selector_list_destroy_chain((*selectors).list);
    (*selectors).list = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    (*selectors).list_last = ::core::ptr::null_mut::<lxb_css_selector_list_t>();
    while php_zend_type_core::ptr_is_present(token.is_null())
        && (*token).type_0 as ::core::ffi::c_uint
            != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lxb_css_syntax_parser_consume(parser);
        token = lxb_css_syntax_parser_token(parser);
    }
    return token;
}
