#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lxb_css_at_rule_convert_to_undef(
        parser: *mut lxb_css_parser_t,
        at: *mut lxb_css_rule_at_t,
    ) -> lxb_status_t;
    fn lxb_css_syntax_parser_token(
        parser: *mut lxb_css_parser_t,
    ) -> *const lxb_css_syntax_token_t;
    fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
    fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_failed(parser: *mut lxb_css_parser_t) -> bool;
    fn lxb_css_parser_memory_fail_status(parser: *mut lxb_css_parser_t) -> lxb_status_t;
    fn lxb_css_state_at_rule_block_begin(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
        out_rule: *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t;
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
pub type lexbor_mem_chunk = php_lexbor_layout::LexborMemChunk;
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
pub type lexbor_mem = php_lexbor_layout::LexborMem;
pub type lexbor_mem_t = lexbor_mem;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_dobject_t = php_lexbor_layout::LexborDobject;
pub type lexbor_bst_entry = php_lexbor_layout::LexborBstEntry;
pub type lexbor_bst_entry_t = lexbor_bst_entry;
pub type lexbor_bst = php_lexbor_layout::LexborBst;
pub type lexbor_bst_t = lexbor_bst;
pub type lexbor_mraw_t = php_lexbor_layout::LexborMraw;
pub type lexbor_str_t = php_lexbor_layout::LexborStr;
pub type lxb_css_memory = php_lexbor_layout::LxbCssMemory<lexbor_dobject_t, lexbor_mraw_t>;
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
pub type lxb_css_syntax_declaration_offset = php_lexbor_layout::LxbCssSyntaxDeclarationOffset;
pub type lxb_css_parser_stage_t = ::core::ffi::c_uint;
pub const LXB_CSS_PARSER_END: lxb_css_parser_stage_t = 3;
pub const LXB_CSS_PARSER_STOP: lxb_css_parser_stage_t = 2;
pub const LXB_CSS_PARSER_RUN: lxb_css_parser_stage_t = 1;
pub const LXB_CSS_PARSER_CLEAN: lxb_css_parser_stage_t = 0;
pub type lxb_css_log_t = php_lexbor_layout::LxbCssLog<lexbor_array_obj_t, lexbor_mraw_t>;
pub type lexbor_array_obj_t = php_lexbor_layout::LexborArrayObj;
pub type lxb_css_syntax_token_t = lxb_css_syntax_token;
pub type lxb_css_syntax_token = php_lexbor_layout::LxbCssSyntaxToken<lxb_css_syntax_token_u, lxb_css_syntax_token_type_t, uintptr_t>;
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
pub type lxb_css_syntax_token_u = php_lexbor_layout::LxbCssSyntaxTokenU<lxb_css_syntax_token_base_t, lxb_css_syntax_token_comment_t, lxb_css_syntax_token_number_t, lxb_css_syntax_token_dimension_t, lxb_css_syntax_token_percentage_t, lxb_css_syntax_token_hash_t, lxb_css_syntax_token_string_t, lxb_css_syntax_token_bad_string_t, lxb_css_syntax_token_delim_t, lxb_css_syntax_token_unicode_range_t, lxb_css_syntax_token_l_parenthesis_t, lxb_css_syntax_token_r_parenthesis_t, lxb_css_syntax_token_cdc_t, lxb_css_syntax_token_function_t, lxb_css_syntax_token_ident_t, lxb_css_syntax_token_url_t, lxb_css_syntax_token_bad_url_t, lxb_css_syntax_token_at_keyword_t, lxb_css_syntax_token_whitespace_t, lxb_css_syntax_token_terminated_t>;
pub type lxb_css_syntax_token_terminated_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_base_t = lxb_css_syntax_token_base;
pub type lxb_css_syntax_token_base = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
pub type lxb_css_syntax_token_whitespace_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_string_t = lxb_css_syntax_token_string;
pub type lxb_css_syntax_token_string = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
pub type lxb_css_syntax_token_at_keyword_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_bad_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_ident_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_function_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_cdc_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_r_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_l_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_unicode_range_t = lxb_css_syntax_token_unicode_range;
pub type lxb_css_syntax_token_unicode_range = php_lexbor_layout::LxbCssSyntaxTokenUnicodeRange<lxb_css_syntax_token_base_t, lxb_codepoint_t>;
pub type lxb_css_syntax_token_delim_t = lxb_css_syntax_token_delim;
pub type lxb_css_syntax_token_delim = php_lexbor_layout::LxbCssSyntaxTokenDelim<lxb_css_syntax_token_base_t, lxb_codepoint_t>;
pub type lxb_css_syntax_token_bad_string_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_hash_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_percentage_t = lxb_css_syntax_token_number_t;
pub type lxb_css_syntax_token_number_t = lxb_css_syntax_token_number;
pub type lxb_css_syntax_token_number = php_lexbor_layout::LxbCssSyntaxTokenNumber<lxb_css_syntax_token_base_t>;
pub type lxb_css_syntax_token_dimension_t = lxb_css_syntax_token_dimension;
pub type lxb_css_syntax_token_dimension = php_lexbor_layout::LxbCssSyntaxTokenDimension<lxb_css_syntax_token_number_t, lxb_css_syntax_token_string_t>;
pub type lxb_css_syntax_token_comment_t = lxb_css_syntax_token_string_t;
pub type lxb_css_parser_state_t = lxb_css_parser_state;
pub type lxb_css_parser_state = php_lexbor_layout::LxbCssParserState<lxb_css_parser_state_f>;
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
pub type lxb_css_syntax_cb_pipe = php_lexbor_layout::LxbCssSyntaxCbPipe<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
pub type lxb_css_syntax_cb_base_t = lxb_css_syntax_cb_base;
pub type lxb_css_syntax_cb_base = php_lexbor_layout::LxbCssSyntaxCbBase<lxb_css_parser_state_f, lxb_css_syntax_cb_done_f>;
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
pub type lxb_css_syntax_cb_qualified_rule = php_lexbor_layout::LxbCssSyntaxCbQualifiedRule<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_cb_done_f, lxb_css_syntax_begin_block_f>;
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
pub type lxb_css_syntax_cb_declarations = php_lexbor_layout::LxbCssSyntaxCbDeclarations<lxb_css_syntax_cb_base_t, lxb_css_syntax_declaration_name_f, lxb_css_syntax_declaration_end_f>;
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
pub type lxb_css_syntax_cb_at_rule = php_lexbor_layout::LxbCssSyntaxCbAtRule<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_cb_done_f, lxb_css_syntax_begin_block_f>;
pub type lxb_css_syntax_cb_function_t = lxb_css_syntax_cb_function;
pub type lxb_css_syntax_cb_function = php_lexbor_layout::LxbCssSyntaxCbFunction<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
pub type lxb_css_syntax_cb_components_t = lxb_css_syntax_cb_components;
pub type lxb_css_syntax_cb_components = php_lexbor_layout::LxbCssSyntaxCbComponents<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
pub type lxb_css_syntax_cb_list_rules_t = lxb_css_syntax_cb_list_rules;
pub type lxb_css_syntax_cb_list_rules = php_lexbor_layout::LxbCssSyntaxCbListRules<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_begin_at_rule_f, lxb_css_syntax_begin_qualified_rule_f>;
pub type lxb_css_syntax_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut lxb_css_syntax_rule_t,
    ) -> *const lxb_css_syntax_token_t,
>;
pub type lxb_css_selectors_t = lxb_css_selectors;
pub type lxb_css_selectors = php_lexbor_layout::LxbCssSelectors<lxb_css_selector_list_t, lxb_css_selector_t, lxb_css_selector_combinator_t, uintptr_t>;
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
pub type lxb_css_selector_u = php_lexbor_layout::LxbCssSelectorU<lxb_css_selector_attribute_t, lxb_css_selector_pseudo_t>;
pub type lxb_css_selector_pseudo_t = php_lexbor_layout::LxbCssSelectorPseudo;
pub type lxb_css_selector_attribute_t = php_lexbor_layout::LxbCssSelectorAttribute<lxb_css_selector_match_t, lxb_css_selector_modifier_t, lexbor_str_t>;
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
pub type lxb_css_syntax_tokenizer = php_lexbor_layout::LxbCssSyntaxTokenizer<lexbor_dobject_t, lexbor_array_obj_t, lexbor_mraw_t, lxb_css_syntax_token_t, lxb_char_t, lxb_status_t>;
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
pub struct lxb_css_rule_at {
    pub rule: lxb_css_rule_t,
    pub type_0: uintptr_t,
    pub u: C2RustUnnamed_1,
    pub name_begin: size_t,
    pub prelude_begin: size_t,
    pub prelude_end: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_parser_failed_set(
    mut parser: *mut lxb_css_parser_t,
    mut is: bool,
) {
    (*(*parser).rules).failed = is;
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_prelude(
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_end = (*token).offset as size_t;
    status = lxb_css_make_data(
        parser,
        &raw mut (*(*at).u.undef).prelude,
        (*at).prelude_begin,
        (*at).prelude_end,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_memory_fail_status(parser);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    return lxb_css_state_at_rule_block_begin(parser, token, ctx, out_rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_prelude_failed(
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__undef_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    let mut block: *mut lxb_css_rule_list_t = lxb_css_syntax_returned(parser)
        as *mut lxb_css_rule_list_t;
    (*(*at).u.undef).block = block;
    lxb_css_syntax_set_return(parser, at as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_at_rule__undef_prelude(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_end = (*token).offset as size_t;
    status = lxb_css_make_data(
        parser,
        &raw mut (*(*at).u.custom).prelude,
        (*at).prelude_begin,
        (*at).prelude_end,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_css_parser_memory_fail_status(parser);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    return lxb_css_state_at_rule_block_begin(parser, token, ctx, out_rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_at_rule__undef_prelude_failed(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule__custom_end(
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_prelude(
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_end = (*token).offset as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    lxb_css_parser_failed_set(parser, true_0 != 0);
    return lxb_css_state_at_rule_block_begin(parser, token, ctx, out_rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_at_rule__undef_prelude_failed(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_namespace_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    if failed {
        status = lxb_css_at_rule_convert_to_undef(parser, at);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*(*at).u.undef).block = lxb_css_syntax_returned(parser)
            as *mut lxb_css_rule_list_t;
    }
    lxb_css_syntax_set_return(parser, at as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_prelude(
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
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_end = (*token).offset as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    return lxb_css_state_at_rule_block_begin(parser, token, ctx, out_rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_at_rule__undef_prelude_failed(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_media_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    let mut list: *mut lxb_css_rule_list_t = lxb_css_syntax_returned(parser)
        as *mut lxb_css_rule_list_t;
    if php_zend_type_core::ptr_is_present(list.is_null()) && !failed {
        (*(*at).u.media).block = list;
    } else {
        status = lxb_css_at_rule_convert_to_undef(parser, at);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*(*at).u.undef).block = list;
    }
    lxb_css_syntax_set_return(parser, at as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_prelude(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_begin = (*token).offset as size_t;
    if (*token).type_0 as ::core::ffi::c_uint
        != LXB_CSS_SYNTAX_TOKEN__END as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_css_parser_failed(parser);
    }
    return lxb_css_parser_success(parser);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_prelude_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    (*at).prelude_end = (*token).offset as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_block(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut out_rule: *mut *mut ::core::ffi::c_void,
) -> *const lxb_css_syntax_cb_block_t {
    return lxb_css_state_at_rule_block_begin(parser, token, ctx, out_rule);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_prelude_failed(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    return lxb_css_at_rule__undef_prelude_failed(parser, token, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_at_rule_font_face_end(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut failed: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut at: *mut lxb_css_rule_at_t = ctx as *mut lxb_css_rule_at_t;
    let mut block: *mut lxb_css_rule_list_t = lxb_css_syntax_returned(parser)
        as *mut lxb_css_rule_list_t;
    if !failed {
        (*(*at).u.font_face).block = block;
    } else {
        status = lxb_css_at_rule_convert_to_undef(parser, at);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*(*at).u.undef).block = block;
    }
    lxb_css_syntax_set_return(parser, at as *mut ::core::ffi::c_void);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
