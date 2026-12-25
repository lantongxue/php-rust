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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
    fn lexbor_conv_float_to_data(
        num: ::core::ffi::c_double,
        buf: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
    fn lexbor_conv_dec_to_hex(
        number: uint32_t,
        out: *mut lxb_char_t,
        length: size_t,
        upper: bool,
    ) -> size_t;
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
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_realloc(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        new_size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_css_log_format(
        log: *mut lxb_css_log_t,
        type_0: lxb_css_log_type_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut lxb_css_log_message_t;
    fn lxb_css_syntax_tokenizer_token(
        tkz: *mut lxb_css_syntax_tokenizer_t,
    ) -> *mut lxb_css_syntax_token_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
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
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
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
pub type lxb_css_syntax_token_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_ctx_t {
    pub str_0: *mut lexbor_str_t,
    pub mraw: *mut lexbor_mraw_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_create(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_css_syntax_token_t {
    return lexbor_dobject_calloc(dobj) as *mut lxb_css_syntax_token_t;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_clean(mut token: *mut lxb_css_syntax_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_css_syntax_token_t>() as size_t,
    );
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_destroy(
    mut token: *mut lxb_css_syntax_token_t,
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_css_syntax_token_t {
    return lexbor_dobject_free(dobj, token as *mut ::core::ffi::c_void)
        as *mut lxb_css_syntax_token_t;
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_type_name(
    mut token: *const lxb_css_syntax_token_t,
) -> *const lxb_char_t {
    return lxb_css_syntax_token_type_name_by_id((*token).type_0);
}
#[inline]
unsafe extern "C" fn lxb_css_syntax_token_type(
    mut token: *const lxb_css_syntax_token_t,
) -> lxb_css_syntax_token_type_t {
    return (*token).type_0;
}
static mut lxb_css_syntax_token_res_name_shs_map: [lexbor_shs_entry_t; 136] = unsafe {
    [
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 135 as size_t,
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
        lexbor_shs_entry_t {
            key: b"colon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_COLON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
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
            key: b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: ::core::ptr::null::<::core::ffi::c_void>()
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"right-curly-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_RC_BRACKET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"right-square-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_RS_BRACKET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 20 as size_t,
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
            key: b"delim\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_DELIM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"left-parenthesis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_L_PARENTHESIS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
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
            key: b"dimension\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_DIMENSION as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"url\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_URL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_STRING as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"comma\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_COMMA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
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
            key: b"bad-url\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_BAD_URL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
            key: b"hash\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_HASH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ident\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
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
            key: b"function\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_FUNCTION as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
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
            key: b"cdc\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_CDC as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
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
            key: b"unicode-range\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_UNICODE_RANGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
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
            key: b"left-curly-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_LC_BRACKET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"left-square-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_LS_BRACKET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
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
            key: b"bad-string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_BAD_STRING as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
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
            key: b"whitespace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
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
            key: b"cdo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_CDO as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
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
            key: b"comment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_COMMENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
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
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"at-keyword\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_AT_KEYWORD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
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
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"right-parenthesis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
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
            key: b"number\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_NUMBER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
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
            key: b"percentage\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_PERCENTAGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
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
            key: b"end-of-file\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN__EOF as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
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
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"semicolon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_SYNTAX_TOKEN_SEMICOLON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> *mut lxb_css_syntax_token_t {
    if php_zend_type_core::ptr_is_present((*tkz).first.is_null()) {
        return (*tkz).first;
    }
    return lxb_css_syntax_tokenizer_token(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_next(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) -> *mut lxb_css_syntax_token_t {
    return lxb_css_syntax_tokenizer_token(tkz);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_consume(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
) {
    let mut token: *mut lxb_css_syntax_token_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_t,
    >();
    if php_zend_type_core::ptr_is_present((*tkz).first.is_null()) {
        token = (*tkz).first;
        (*tkz).first = (*token).next;
        if (*tkz).last == token {
            (*tkz).last = ::core::ptr::null_mut::<lxb_css_syntax_token_t>();
        }
        lxb_css_syntax_token_string_free(tkz, token);
        lexbor_dobject_free((*tkz).tokens, token as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_consume_n(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut count: ::core::ffi::c_uint,
) {
    while count != 0 as ::core::ffi::c_uint {
        count = count.wrapping_sub(1);
        lxb_css_syntax_token_consume(tkz);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_string_dup(
    mut token: *mut lxb_css_syntax_token_string_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    length = (*token).length.wrapping_add(1 as size_t);
    if length > (*str).length {
        if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
            (*str).data = lexbor_mraw_alloc(mraw, length) as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            (*str).length = 0 as size_t;
        } else if lexbor_str_realloc(str, mraw, length).is_null() {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t
        }
    }
    memcpy(
        (*str).data as *mut ::core::ffi::c_void,
        (*token).data as *const ::core::ffi::c_void,
        length,
    );
    (*str).length = (*token).length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_string_make(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
) -> lxb_status_t {
    let mut data: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut token_string: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    if (*token).type_0 as ::core::ffi::c_uint
        >= LXB_CSS_SYNTAX_TOKEN_IDENT as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*token).type_0 as ::core::ffi::c_uint
            <= LXB_CSS_SYNTAX_TOKEN_WHITESPACE as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        token_string = token as *mut lxb_css_syntax_token_string_t;
    } else if (*token).type_0 as ::core::ffi::c_uint
        == LXB_CSS_SYNTAX_TOKEN_DIMENSION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        token_string = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t))
            .str_0;
    } else {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    }
    data = lexbor_mraw_alloc(
        (*tkz).mraw,
        (*token_string).length.wrapping_add(1 as size_t),
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return (*tkz).status;
    }
    memcpy(
        data as *mut ::core::ffi::c_void,
        (*token_string).data as *const ::core::ffi::c_void,
        (*token_string).length.wrapping_add(1 as size_t),
    );
    (*token_string).data = data;
    (*token).cloned = true_0 != 0;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_string_free(
    mut tkz: *mut lxb_css_syntax_tokenizer_t,
    mut token: *mut lxb_css_syntax_token_t,
) {
    let mut token_string: *mut lxb_css_syntax_token_string_t = ::core::ptr::null_mut::<
        lxb_css_syntax_token_string_t,
    >();
    if (*token).cloned {
        if (*token).type_0 as ::core::ffi::c_uint
            == LXB_CSS_SYNTAX_TOKEN_DIMENSION as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            token_string = &raw mut (*(token as *mut lxb_css_syntax_token_dimension_t))
                .str_0;
        } else {
            token_string = token as *mut lxb_css_syntax_token_string_t;
        }
        lexbor_mraw_free(
            (*tkz).mraw,
            (*token_string).data as *mut lxb_char_t as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_type_name_by_id(
    mut type_0: lxb_css_syntax_token_type_t,
) -> *const lxb_char_t {
    match type_0 as ::core::ffi::c_uint {
        1 => {
            return b"ident\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        2 => {
            return b"function\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        3 => {
            return b"at-keyword\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        4 => {
            return b"hash\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        5 => {
            return b"string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        6 => {
            return b"bad-string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        7 => {
            return b"url\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        8 => {
            return b"bad-url\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        12 => {
            return b"delim\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        13 => {
            return b"unicode-range\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        14 => {
            return b"number\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        15 => {
            return b"percentage\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        11 => {
            return b"dimension\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        10 => {
            return b"whitespace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        16 => {
            return b"CDO\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        17 => {
            return b"CDC\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        18 => {
            return b"colon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        19 => {
            return b"semicolon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        20 => {
            return b"comma\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        21 => {
            return b"left-square-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        22 => {
            return b"right-square-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        23 => {
            return b"left-parenthesis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        24 => {
            return b"right-parenthesis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        25 => {
            return b"left-curly-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        26 => {
            return b"right-curly-bracket\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        9 => {
            return b"comment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        27 => {
            return b"end-of-file\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
        28 => {
            return b"end\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        }
        _ => {
            return b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_type_id_by_name(
    mut type_name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_css_syntax_token_type_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_syntax_token_res_name_shs_map as *const lexbor_shs_entry_t,
        type_name,
        len,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return LXB_CSS_SYNTAX_TOKEN_UNDEF;
    }
    return (*entry).value as uintptr_t as lxb_css_syntax_token_type_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_serialize(
    mut token: *const lxb_css_syntax_token_t,
    mut cb: lxb_css_syntax_token_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut len: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut str: *const lxb_css_syntax_token_string_t = ::core::ptr::null::<
        lxb_css_syntax_token_string_t,
    >();
    let mut dim: *const lxb_css_syntax_token_dimension_t = ::core::ptr::null::<
        lxb_css_syntax_token_dimension_t,
    >();
    match (*token).type_0 as ::core::ffi::c_uint {
        12 => {
            len = lxb_css_syntax_token_encode_utf_8(
                &raw mut buf as *mut lxb_char_t,
                (*token).types.delim.character,
            ) as size_t;
            buf[len as usize] = 0 as lxb_char_t;
            return cb
                .expect(
                    "non-null function pointer",
                )(&raw mut buf as *mut lxb_char_t, len, ctx);
        }
        13 => {
            buf[0 as ::core::ffi::c_int as usize] = 'U' as i32 as lxb_char_t;
            buf[1 as ::core::ffi::c_int as usize] = '+' as i32 as lxb_char_t;
            len = 2 as size_t;
            len = len
                .wrapping_add(
                    lexbor_conv_dec_to_hex(
                        (*token).types.unicode_range.start as uint32_t,
                        (&raw mut buf as *mut lxb_char_t).offset(len as isize)
                            as *mut lxb_char_t,
                        (::core::mem::size_of::<[lxb_char_t; 128]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_sub(len),
                        true_0 != 0,
                    ),
                );
            buf[len as usize] = '-' as i32 as lxb_char_t;
            len = len.wrapping_add(1 as size_t);
            len = len
                .wrapping_add(
                    lexbor_conv_dec_to_hex(
                        (*token).types.unicode_range.end as uint32_t,
                        (&raw mut buf as *mut lxb_char_t).offset(len as isize)
                            as *mut lxb_char_t,
                        (::core::mem::size_of::<[lxb_char_t; 128]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_sub(len),
                        true_0 != 0,
                    ),
                );
            buf[len as usize] = 0 as lxb_char_t;
            return cb
                .expect(
                    "non-null function pointer",
                )(&raw mut buf as *mut lxb_char_t, len, ctx);
        }
        14 => {
            len = lexbor_conv_float_to_data(
                (*token).types.number.num,
                &raw mut buf as *mut lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 128]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            buf[len as usize] = 0 as lxb_char_t;
            return cb
                .expect(
                    "non-null function pointer",
                )(&raw mut buf as *mut lxb_char_t, len, ctx);
        }
        15 => {
            len = lexbor_conv_float_to_data(
                (*token).types.number.num,
                &raw mut buf as *mut lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 128]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            buf[len as usize] = 0 as lxb_char_t;
            status = cb
                .expect(
                    "non-null function pointer",
                )(&raw mut buf as *mut lxb_char_t, len, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"%\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        16 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"<!--\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                4 as size_t,
                ctx,
            );
        }
        17 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"-->\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                3 as size_t,
                ctx,
            );
        }
        18 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b":\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        19 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b";\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        20 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b",\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        21 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"[\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        22 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"]\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        23 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        24 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b")\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        25 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"{\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        26 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"}\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        4 => {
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
            str = &raw const (*token).types.string;
            return cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
        }
        3 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"@\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            str = &raw const (*token).types.string;
            return cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
        }
        10 | 1 => {
            str = &raw const (*token).types.string;
            return cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
        }
        2 => {
            str = &raw const (*token).types.string;
            status = cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        5 | 6 => {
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
            let mut begin: *const lxb_char_t = (*token).types.string.data;
            let mut end: *const lxb_char_t = begin
                .offset((*token).types.string.length as isize);
            let mut ptr: *const lxb_char_t = begin;
            while begin < end {
                if *begin as ::core::ffi::c_int == 0x5c as ::core::ffi::c_int {
                    begin = begin.offset(1 as ::core::ffi::c_int as isize);
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        ptr,
                        begin.offset_from(ptr) as ::core::ffi::c_long as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    if begin == end {
                        status = cb
                            .expect(
                                "non-null function pointer",
                            )(
                            b"\\\0" as *const u8 as *const ::core::ffi::c_char
                                as *const lxb_char_t,
                            1 as size_t,
                            ctx,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return status;
                        }
                        ptr = begin;
                        break;
                    } else {
                        begin = begin.offset(-(1 as ::core::ffi::c_int as isize));
                        ptr = begin;
                    }
                } else if *begin as ::core::ffi::c_int == 0x22 as ::core::ffi::c_int {
                    if ptr != begin {
                        status = cb
                            .expect(
                                "non-null function pointer",
                            )(
                            ptr,
                            begin.offset_from(ptr) as ::core::ffi::c_long as size_t,
                            ctx,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return status;
                        }
                    }
                    status = cb
                        .expect(
                            "non-null function pointer",
                        )(
                        b"\\\0" as *const u8 as *const ::core::ffi::c_char
                            as *const lxb_char_t,
                        1 as size_t,
                        ctx,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    ptr = begin;
                }
                begin = begin.offset(1);
            }
            if ptr != begin {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(ptr, begin.offset_from(ptr) as ::core::ffi::c_long as size_t, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"\"\0" as *const u8 as *const ::core::ffi::c_char as *const lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        7 | 8 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"url(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                4 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            str = &raw const (*token).types.string;
            status = cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b")\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
        }
        9 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                b"/*\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            str = &raw const (*token).types.string;
            status = cb
                .expect("non-null function pointer")((*str).data, (*str).length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"*/\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                2 as size_t,
                ctx,
            );
        }
        11 => {
            len = lexbor_conv_float_to_data(
                (*token).types.number.num,
                &raw mut buf as *mut lxb_char_t,
                (::core::mem::size_of::<[lxb_char_t; 128]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            buf[len as usize] = 0 as lxb_char_t;
            status = cb
                .expect(
                    "non-null function pointer",
                )(&raw mut buf as *mut lxb_char_t, len, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            dim = &raw const (*token).types.dimension;
            return cb
                .expect(
                    "non-null function pointer",
                )((*dim).str_0.data, (*dim).str_0.length, ctx);
        }
        27 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"END-OF-FILE\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                11 as size_t,
                ctx,
            );
        }
        28 => {
            return cb
                .expect(
                    "non-null function pointer",
                )(
                b"END\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                3 as size_t,
                ctx,
            );
        }
        _ => return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t,
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_serialize_str(
    mut token: *const lxb_css_syntax_token_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut ctx: lxb_css_syntax_token_ctx_t = lxb_css_syntax_token_ctx_t {
        str_0: ::core::ptr::null_mut::<lexbor_str_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
    };
    ctx.str_0 = str;
    ctx.mraw = mraw;
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        lexbor_str_init(str, mraw, 1 as size_t);
        if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    return lxb_css_syntax_token_serialize(
        token,
        Some(
            lxb_css_syntax_token_str_cb
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn lxb_css_syntax_token_str_cb(
    mut data: *const lxb_char_t,
    mut len: size_t,
    mut cb_ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ptr: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut ctx: *mut lxb_css_syntax_token_ctx_t = cb_ctx
        as *mut lxb_css_syntax_token_ctx_t;
    ptr = lexbor_str_append((*ctx).str_0, (*ctx).mraw, data, len);
    if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_serialize_char(
    mut token: *const lxb_css_syntax_token_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_syntax_token_serialize(
        token,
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
            status = lxb_css_syntax_token_serialize(
                token,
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
pub unsafe extern "C" fn lxb_css_syntax_token_error(
    mut parser: *mut lxb_css_parser_t,
    mut token: *const lxb_css_syntax_token_t,
    mut module_name: *const ::core::ffi::c_char,
) -> *mut lxb_css_log_message_t {
    let mut name: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    static mut unexpected: [::core::ffi::c_char; 25] = unsafe {
        ::core::mem::transmute::<
            [u8; 25],
            [::core::ffi::c_char; 25],
        >(*b"%s. Unexpected token: %s\0")
    };
    name = lxb_css_syntax_token_serialize_char(token, ::core::ptr::null_mut::<size_t>());
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    msg = lxb_css_log_format(
        (*parser).log,
        LXB_CSS_LOG_SYNTAX_ERROR,
        &raw const unexpected as *const ::core::ffi::c_char,
        module_name,
        name,
    );
    lexbor_free(name as *mut ::core::ffi::c_void);
    return msg;
}
unsafe extern "C" fn lxb_css_syntax_token_encode_utf_8(
    mut data: *mut lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    if cp < 0x80 as lxb_codepoint_t {
        *data = cp as lxb_char_t;
        return 1 as int8_t;
    }
    if cp < 0x800 as lxb_codepoint_t {
        let fresh0 = data;
        data = data.offset(1);
        *fresh0 = (0xc0 as lxb_codepoint_t | cp >> 6 as ::core::ffi::c_int)
            as lxb_char_t;
        *data = (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        return 2 as int8_t;
    }
    if cp < 0x10000 as lxb_codepoint_t {
        let fresh1 = data;
        data = data.offset(1);
        *fresh1 = (0xe0 as lxb_codepoint_t | cp >> 12 as ::core::ffi::c_int)
            as lxb_char_t;
        let fresh2 = data;
        data = data.offset(1);
        *fresh2 = (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t;
        *data = (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        return 3 as int8_t;
    }
    if cp < 0x110000 as lxb_codepoint_t {
        let fresh3 = data;
        data = data.offset(1);
        *fresh3 = (0xf0 as lxb_codepoint_t | cp >> 18 as ::core::ffi::c_int)
            as lxb_char_t;
        let fresh4 = data;
        data = data.offset(1);
        *fresh4 = (0x80 as lxb_codepoint_t
            | cp >> 12 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t;
        let fresh5 = data;
        data = data.offset(1);
        *fresh5 = (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t;
        *data = (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        return 4 as int8_t;
    }
    return 0 as int8_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_create_noi(
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_css_syntax_token_t {
    return lxb_css_syntax_token_create(dobj);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_clean_noi(
    mut token: *mut lxb_css_syntax_token_t,
) {
    lxb_css_syntax_token_clean(token);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_destroy_noi(
    mut token: *mut lxb_css_syntax_token_t,
    mut dobj: *mut lexbor_dobject_t,
) -> *mut lxb_css_syntax_token_t {
    return lxb_css_syntax_token_destroy(token, dobj);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_type_name_noi(
    mut token: *mut lxb_css_syntax_token_t,
) -> *const lxb_char_t {
    return lxb_css_syntax_token_type_name(token);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_syntax_token_type_noi(
    mut token: *mut lxb_css_syntax_token_t,
) -> lxb_css_syntax_token_type_t {
    return lxb_css_syntax_token_type(token);
}
