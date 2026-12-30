//! Canonical lexbor inline helpers, defined once.
//!
//! Every translated TU used to carry its own private copy of
//! these `static inline` helpers from lexbor html/dom headers.
//! TUs now `use` the single definition here instead. Only
//! helpers whose signature types are layout-identical across
//! TUs live here; tree/css/tokenizer helpers anchored on
//! per-TU struct definitions stay local and registered.
//!
//! This is an FFI quarantine crate, not a forbid(unsafe_code)
//! core: the bodies dereference raw pointers exactly like the
//! TU copies did. Layout types come from php-lexbor-layout.
//! Semantics are the majority TU body verbatim.

#![allow(non_camel_case_types, dead_code, non_snake_case)]

pub unsafe extern "C" fn lxb_html_document_original_ref(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_document_t {
    if (*(document as *mut lxb_dom_node_t)).owner_document
        != &raw mut (*document).dom_document
    {
        return (*(document as *mut lxb_dom_node_t)).owner_document;
    }
    return document as *mut lxb_dom_document_t;
}

pub unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}

pub unsafe extern "C" fn lxb_dom_document_owner(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_t {
    return (*(document as *mut lxb_dom_node_t)).owner_document;
}

pub fn lxb_html_tag_is_void(mut tag_id: lxb_tag_id_t) -> bool {
    match tag_id {
        18 | 23 | 32 | 40 | 55 | 100 | 105 | 106 | 115 | 124 | 168 | 190 | 196 => {
            return true_0 != 0;
        }
        _ => return false_0 != 0,
    };
}

pub unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}

pub unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}

pub unsafe fn lexbor_array_get(
    mut array: *mut lexbor_array_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return *(*array).list.offset(idx as isize);
}

pub unsafe fn lexbor_array_length(mut array: *mut lexbor_array_t) -> size_t {
    return (*array).length;
}

pub unsafe extern "C" fn lexbor_mraw_data_size(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return *((data as *mut uint8_t)
        .wrapping_offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        (LEXBOR_MEM_ALIGN_STEP as usize)
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut size_t);
}

pub unsafe fn lexbor_str_size(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_mraw_data_size((*str).data as *mut ::core::ffi::c_void);
}

pub extern "C" fn lexbor_mem_align(mut size: size_t) -> size_t {
    return if size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as size_t {
        size.wrapping_add(
            LEXBOR_MEM_ALIGN_STEP.wrapping_sub(size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP)),
        )
    } else {
        size
    };
}

pub unsafe extern "C" fn lxb_dom_attr_value(
    mut attr: *mut lxb_dom_attr_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*(*attr).value).length;
    }
    return (*(*attr).value).data;
}

pub unsafe extern "C" fn lxb_dom_document_create_text(
    mut document: *mut lxb_dom_document_t,
    mut len: size_t,
) -> *mut lxb_char_t {
    return lexbor_mraw_alloc(
        (*document).text,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(len),
    ) as *mut lxb_char_t;
}

pub unsafe extern "C" fn lxb_dom_document_destroy_interface(
    mut intrfc: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return (*(*(intrfc as *mut lxb_dom_node_t)).owner_document)
        .destroy_interface
        .expect("non-null function pointer")(intrfc);
}

pub unsafe fn lxb_html_token_clean(mut token: *mut lxb_html_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
}

// support decls copied from TU definitions (round 114)
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LEXBOR_MEM_ALIGN_STEP: usize = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as usize;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub type lexbor_array_obj_t = php_lexbor_layout::LexborArrayObj;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_hash_entry_t = lexbor_hash_entry;
extern "C" {
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type lexbor_str_t = php_lexbor_layout::LexborStr;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_dom_attr_t = lxb_dom_attr;
pub type lxb_dom_document_t = lxb_dom_document;
pub type lxb_dom_node_t = lxb_dom_node;
pub type lxb_html_document_t = lxb_html_document;
pub type lxb_html_token_t = php_lexbor_layout::LxbHtmlToken<lxb_html_token_attr_t>;
pub type lxb_tag_id_t = uintptr_t;
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub type uint8_t = __uint8_t;
pub type lexbor_hash_entry = php_lexbor_layout::LexborHashEntry;
pub type lxb_dom_attr = php_lexbor_layout::LxbDomAttr<lxb_dom_document_t, php_lexbor_layout::LexborStr, lxb_dom_element_t>;
pub type lxb_dom_document = php_lexbor_layout::LxbDomDocument<lxb_dom_document_type_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode, lexbor_mraw_t, lexbor_hash_t, lxb_dom_document_css_t>;
pub type lxb_dom_node = php_lexbor_layout::LxbDomNode<lxb_dom_document_t>;
pub type lxb_html_document = php_lexbor_layout::LxbHtmlDocument<lxb_dom_document_t, lxb_html_head_element_t, lxb_html_body_element_t, lxb_html_document_parse_cb_t>;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
pub type uintptr_t = usize;
pub type __uint8_t = u8;
pub type lxb_dom_element_t = lxb_dom_element;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lexbor_mraw_t = php_lexbor_layout::LexborMraw;
pub type lexbor_hash_t = lexbor_hash;
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_document_parse_cb_t = php_lexbor_layout::LxbHtmlDocumentParseCb<lxb_html_tree_t, lxb_dom_node_t>;
pub type lxb_html_token_attr = php_lexbor_layout::LxbHtmlTokenAttr<lxb_dom_attr_data_t>;
pub type lxb_dom_element = php_lexbor_layout::LxbDomElement<lxb_dom_document_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode>;
pub type lxb_dom_document_type = php_lexbor_layout::LxbDomDocumentTypeOpaque;
pub type lexbor_hash = php_lexbor_layout::LexborHash;
pub type lxb_dom_document_css = php_lexbor_layout::LxbDomDocumentCssOpaque;
pub type lxb_html_head_element = php_lexbor_layout::LxbHtmlHeadElementOpaque;
pub type lxb_html_body_element = php_lexbor_layout::LxbHtmlBodyElementOpaque;
pub type lxb_html_tree_t = lxb_html_tree;
pub type lxb_dom_attr_data_t = php_lexbor_layout::LxbDomAttrData<lexbor_hash_entry_t>;
pub type lxb_html_tree = php_lexbor_layout::LxbHtmlTreeOpaque;

/// Lexbor declaration isolation (round 165): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void}; pub type size_t = usize; pub type ssize_t = isize; pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64;
    pub type VaList = ::core::ffi::VaList<'static>; pub type int8_t = i8;
    pub type lexbor_array_obj_t = php_lexbor_layout::LexborArrayObj;
    pub type lexbor_array_t = php_lexbor_layout::LexborArray;
    pub type lexbor_dobject_t = php_lexbor_layout::LexborDobject;
    pub type lexbor_hash_insert_t = php_lexbor_layout::LexborHashInsert<lexbor_hash_id_f, lexbor_hash_cmp_f, lexbor_hash_copy_f>;
    pub type lexbor_hash_search_t = php_lexbor_layout::LexborHashSearch<lexbor_hash_id_f, lexbor_hash_cmp_f>;
    pub type lexbor_hash_t = php_lexbor_layout::LexborHash;
    pub type lexbor_libxml2_bridge_extracted_observations = c_void;
    pub type lexbor_libxml2_bridge_parse_context = c_void;
    pub type lexbor_libxml2_bridge_status = ::core::ffi::c_uint;
    pub type lexbor_libxml2_bridge_tokenizer_error_reporter = php_zend_layout::LexborLibxml2BridgeTokenizerErrorReporter<c_void>;
    pub type lexbor_libxml2_bridge_tree_error_reporter = php_zend_layout::LexborLibxml2BridgeTreeErrorReporter<c_void>;
    pub type lexbor_mraw_t = php_lexbor_layout::LexborMraw;
    pub type lexbor_plog_t = php_lexbor_layout::LexborPlog<lexbor_array_obj_t>;
    pub type lexbor_serialize_cb_cp_f = php_zend_layout::LexborSerializeCbCpF<lxb_codepoint_t, lxb_status_t>;
    pub type lexbor_serialize_cb_f = php_zend_layout::LexborSerializeCbF<lxb_char_t, lxb_status_t>;
    pub type lexbor_shs_entry_t = php_lexbor_layout::LexborShsEntry;
    pub type lexbor_str_t = php_lexbor_layout::LexborStr;
    pub type lxb_char_t = ::core::ffi::c_uchar;
    pub type lxb_codepoint_t = u32;
    pub type lxb_css_entry_at_rule_data_t = php_lexbor_layout::LxbCssEntryAtRuleData<lxb_char_t, uintptr_t, lxb_css_style_create_f, lxb_css_style_destroy_f, lxb_css_style_serialize_f>;
    pub type lxb_css_entry_data_t = php_lexbor_layout::LxbCssEntryData<lxb_char_t, uintptr_t, lxb_css_parser_state_f, lxb_css_style_create_f, lxb_css_style_destroy_f, lxb_css_style_serialize_f>;
    pub type lxb_css_log_message_t = php_lexbor_layout::LxbCssLogMessage<lexbor_str_t, lxb_css_log_type_t>;
    pub type lxb_css_memory_t = php_lexbor_layout::LxbCssMemory<lexbor_dobject_t, lexbor_mraw_t>;
    pub type lxb_css_parser_state_f = php_zend_layout::LxbCssParserStateF<lxb_css_parser_t, lxb_css_syntax_token_t>;
    pub type lxb_css_parser_state_t = php_lexbor_layout::LxbCssParserState<lxb_css_parser_state_f>;
    pub type lxb_css_parser_t = php_lexbor_layout::LxbCssParser<c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type lxb_css_rule_at_t = php_lexbor_layout::LxbCssRuleAt<c_void, c_void, c_void>;
    pub type lxb_css_rule_declaration_list_t = php_lexbor_layout::LxbCssRuleDeclarationList<lxb_css_rule_t>;
    pub type lxb_css_rule_declaration_t = php_lexbor_layout::LxbCssRuleDeclaration<c_void, c_void, c_void, c_void>;
    pub type lxb_css_rule_list_t = php_lexbor_layout::LxbCssRuleList<lxb_css_rule_t>;
    pub type lxb_css_rule_style_t = c_void;
    pub type lxb_css_rule_t = php_zend_layout::NominalLxbCssRule<lxb_css_memory_t>;
    pub type lxb_css_selector_list_t = php_lexbor_layout::NominalLxbCssSelectorList<lxb_css_selector_t, lxb_css_memory_t>;
    pub type lxb_css_selector_t = php_lexbor_layout::NominalLxbCssSelector<lexbor_str_t, lxb_css_selector_u, lxb_css_memory_t>;
    pub type lxb_css_selectors_pseudo_data_func_t = php_lexbor_layout::LxbCssSelectorsPseudoDataFunc<lxb_char_t, lxb_css_selector_combinator_t, lxb_css_syntax_cb_function_t>;
    pub type lxb_css_selectors_t = php_lexbor_layout::LxbCssSelectors<lxb_css_selector_list_t, lxb_css_selector_t, lxb_css_selector_combinator_t, uintptr_t>;
    pub type lxb_css_syntax_anb_t = php_lexbor_layout::LxbCssSyntaxAnb;
    pub type lxb_css_syntax_cb_at_rule_t = php_lexbor_layout::LxbCssSyntaxCbAtRule<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_cb_done_f, lxb_css_syntax_begin_block_f>;
    pub type lxb_css_syntax_cb_block_t = php_lexbor_layout::LxbCssSyntaxCbBlock<c_void, c_void, c_void, c_void, c_void>;
    pub type lxb_css_syntax_cb_components_t = php_lexbor_layout::LxbCssSyntaxCbComponents<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
    pub type lxb_css_syntax_cb_declarations_t = php_lexbor_layout::LxbCssSyntaxCbDeclarations<lxb_css_syntax_cb_base_t, lxb_css_syntax_declaration_name_f, lxb_css_syntax_declaration_end_f>;
    pub type lxb_css_syntax_cb_function_t = php_lexbor_layout::LxbCssSyntaxCbFunction<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
    pub type lxb_css_syntax_cb_list_rules_t = php_lexbor_layout::LxbCssSyntaxCbListRules<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_begin_at_rule_f, lxb_css_syntax_begin_qualified_rule_f>;
    pub type lxb_css_syntax_cb_pipe_t = php_lexbor_layout::LxbCssSyntaxCbPipe<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f>;
    pub type lxb_css_syntax_cb_qualified_rule_t = php_lexbor_layout::LxbCssSyntaxCbQualifiedRule<lxb_css_syntax_cb_base_t, lxb_css_parser_state_f, lxb_css_syntax_cb_done_f, lxb_css_syntax_begin_block_f>;
    pub type lxb_css_syntax_rule_t = php_lexbor_layout::LxbCssSyntaxRule<c_void, c_void, c_void, c_void>;
    pub type lxb_css_syntax_token_t = php_lexbor_layout::LxbCssSyntaxToken<lxb_css_syntax_token_u, lxb_css_syntax_token_type_t, uintptr_t>;
    pub type lxb_css_syntax_token_type_t = ::core::ffi::c_uint;
    pub type lxb_css_syntax_tokenizer_t = php_lexbor_layout::LxbCssSyntaxTokenizer<lexbor_dobject_t, lexbor_array_obj_t, lexbor_mraw_t, lxb_css_syntax_token_t, lxb_char_t, lxb_status_t>;
    pub type lxb_css_value_color_t = c_void;
    pub type lxb_css_value_integer_type_t = php_lexbor_layout::LxbCssPropertyZIndex<lxb_css_value_type_t, lxb_css_value_integer_t>;
    pub type lxb_css_value_length_percentage_t = c_void;
    pub type lxb_css_value_length_percentage_type_t = php_lexbor_layout::LxbCssPropertyFontSize<lxb_css_value_type_t, lxb_css_value_length_percentage_t>;
    pub type lxb_css_value_number_length_percentage_t = c_void;
    pub type lxb_css_value_number_length_t = c_void;
    pub type lxb_css_value_number_percentage_t = php_lexbor_layout::LxbCssValueNumberPercentage<c_void, c_void>;
    pub type lxb_css_value_number_type_t = php_lexbor_layout::LxbCssPropertyFlexShrink<lxb_css_value_type_t, lxb_css_value_number_t>;
    pub type lxb_css_value_type_t = ::core::ffi::c_uint;
    pub type lxb_dom_attr_data_t = php_lexbor_layout::LxbDomAttrData<lexbor_hash_entry_t>;
    pub type lxb_dom_attr_id_t = usize;
    pub type lxb_dom_attr_t = php_lexbor_layout::LxbDomAttr<lxb_dom_document_t, php_lexbor_layout::LexborStr, lxb_dom_element_t>;
    pub type lxb_dom_cdata_section_t = php_lexbor_layout::LxbDomCdataSection<lxb_dom_text_t>;
    pub type lxb_dom_character_data_t = php_lexbor_layout::LxbDomCharacterDataV2<lxb_dom_node_t, lexbor_str_t>;
    pub type lxb_dom_collection_t = c_void;
    pub type lxb_dom_comment_t = php_lexbor_layout::LxbDomCommentV2;
    pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
    pub type lxb_dom_document_fragment_t = php_lexbor_layout::LxbDomDocumentFragmentV2<lxb_dom_node_t, lxb_dom_element_t>;
    pub type lxb_dom_document_t = php_lexbor_layout::LxbDomDocument<lxb_dom_document_type_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode, lexbor_mraw_t, lexbor_hash_t, lxb_dom_document_css_t>;
    pub type lxb_dom_document_type_t = php_lexbor_layout::LxbDomDocumentTypeOpaque;
    pub type lxb_dom_element_t = php_lexbor_layout::LxbDomElement<lxb_dom_document_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode>;
    pub type lxb_dom_exception_code_t = ::core::ffi::c_int;
    pub type lxb_dom_interface_clone_f = php_zend_layout::LxbDomInterfaceCloneF<lxb_dom_document_t>;
    pub type lxb_dom_interface_create_f = php_zend_layout::LxbDomInterfaceCreateF<lxb_dom_document_t, lxb_tag_id_t, lxb_ns_id_t>;
    pub type lxb_dom_interface_destroy_f = php_zend_layout::LxbDomInterfaceDestroyF;
    pub type lxb_dom_node_simple_walker_f = php_zend_layout::LxbDomNodeSimpleWalkerF<lxb_dom_node_t, lexbor_action_t>;
    pub type lxb_dom_node_t = php_lexbor_layout::LxbDomNode<lxb_dom_document_t>;
    pub type lxb_dom_processing_instruction_t = php_lexbor_layout::LxbDomProcessingInstruction<lxb_dom_character_data_t, lexbor_str_t>;
    pub type lxb_dom_text_t = php_lexbor_layout::LxbDomText<lxb_dom_character_data_t>;
    pub type lxb_encoding_data_t = php_lexbor_layout::LxbEncodingData<c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type lxb_encoding_decode_t = php_lexbor_layout::LxbEncodingDecode<c_void, c_void, c_void, c_void>;
    pub type lxb_encoding_encode_t = php_lexbor_layout::LxbEncodingEncode<lxb_encoding_data_t, lxb_char_t>;
    pub type lxb_encoding_t = ::core::ffi::c_uint;
    pub type lxb_html_anchor_element_t = c_void;
    pub type lxb_html_area_element_t = c_void;
    pub type lxb_html_audio_element_t = c_void;
    pub type lxb_html_base_element_t = c_void;
    pub type lxb_html_body_element_t = php_lexbor_layout::LxbHtmlBodyElementOpaque;
    pub type lxb_html_br_element_t = c_void;
    pub type lxb_html_button_element_t = c_void;
    pub type lxb_html_canvas_element_t = c_void;
    pub type lxb_html_d_list_element_t = c_void;
    pub type lxb_html_data_element_t = c_void;
    pub type lxb_html_data_list_element_t = c_void;
    pub type lxb_html_details_element_t = c_void;
    pub type lxb_html_dialog_element_t = c_void;
    pub type lxb_html_directory_element_t = c_void;
    pub type lxb_html_div_element_t = c_void;
    pub type lxb_html_document_t = php_lexbor_layout::LxbHtmlDocument<lxb_dom_document_t, lxb_html_head_element_t, lxb_html_body_element_t, lxb_html_document_parse_cb_t>;
    pub type lxb_html_element_t = php_lexbor_layout::LxbHtmlElement<lxb_dom_element_t>;
    pub type lxb_html_embed_element_t = c_void;
    pub type lxb_html_encoding_t = c_void;
    pub type lxb_html_field_set_element_t = c_void;
    pub type lxb_html_font_element_t = c_void;
    pub type lxb_html_form_element_t = php_lexbor_layout::LxbHtmlFormElementOpaque;
    pub type lxb_html_frame_element_t = c_void;
    pub type lxb_html_frame_set_element_t = c_void;
    pub type lxb_html_head_element_t = php_lexbor_layout::LxbHtmlHeadElementOpaque;
    pub type lxb_html_heading_element_t = c_void;
    pub type lxb_html_hr_element_t = c_void;
    pub type lxb_html_html_element_t = php_lexbor_layout::LxbHtmlHtmlElement<lxb_html_element_t>;
    pub type lxb_html_iframe_element_t = c_void;
    pub type lxb_html_image_element_t = c_void;
    pub type lxb_html_input_element_t = c_void;
    pub type lxb_html_label_element_t = c_void;
    pub type lxb_html_legend_element_t = c_void;
    pub type lxb_html_li_element_t = c_void;
    pub type lxb_html_link_element_t = c_void;
    pub type lxb_html_map_element_t = c_void;
    pub type lxb_html_marquee_element_t = c_void;
    pub type lxb_html_menu_element_t = c_void;
    pub type lxb_html_meta_element_t = c_void;
    pub type lxb_html_meter_element_t = c_void;
    pub type lxb_html_mod_element_t = c_void;
    pub type lxb_html_o_list_element_t = c_void;
    pub type lxb_html_object_element_t = c_void;
    pub type lxb_html_opt_group_element_t = c_void;
    pub type lxb_html_option_element_t = php_lexbor_layout::LxbHtmlOptionElement<lxb_html_element_t>;
    pub type lxb_html_output_element_t = c_void;
    pub type lxb_html_paragraph_element_t = c_void;
    pub type lxb_html_param_element_t = c_void;
    pub type lxb_html_parser_t = php_lexbor_layout::LxbHtmlParser<lxb_html_tokenizer_t, lxb_html_tree_t, lxb_dom_node_t, lxb_html_parser_state_t, lxb_status_t>;
    pub type lxb_html_picture_element_t = c_void;
    pub type lxb_html_pre_element_t = c_void;
    pub type lxb_html_progress_element_t = c_void;
    pub type lxb_html_quote_element_t = c_void;
    pub type lxb_html_script_element_t = php_lexbor_layout::LxbHtmlScriptElement<lxb_html_element_t>;
    pub type lxb_html_search_element_t = c_void;
    pub type lxb_html_select_element_t = php_lexbor_layout::LxbHtmlSelectElement<lxb_html_element_t>;
    pub type lxb_html_selectedcontent_element_t = php_lexbor_layout::LxbHtmlSelectedcontentElement<lxb_html_element_t>;
    pub type lxb_html_slot_element_t = c_void;
    pub type lxb_html_source_element_t = c_void;
    pub type lxb_html_span_element_t = c_void;
    pub type lxb_html_style_element_t = c_void;
    pub type lxb_html_table_caption_element_t = c_void;
    pub type lxb_html_table_cell_element_t = c_void;
    pub type lxb_html_table_col_element_t = c_void;
    pub type lxb_html_table_element_t = c_void;
    pub type lxb_html_table_row_element_t = c_void;
    pub type lxb_html_table_section_element_t = c_void;
    pub type lxb_html_tag_category_t = ::core::ffi::c_int;
    pub type lxb_html_tag_fixname_t = c_void;
    pub type lxb_html_template_element_t = php_lexbor_layout::LxbHtmlTemplateElement<lxb_html_element_t, lxb_dom_document_fragment_t>;
    pub type lxb_html_text_area_element_t = c_void;
    pub type lxb_html_time_element_t = c_void;
    pub type lxb_html_title_element_t = php_lexbor_layout::LxbHtmlTitleElement<lxb_html_element_t, lexbor_str_t>;
    pub type lxb_html_token_attr_t = php_lexbor_layout::LxbHtmlTokenAttr<lxb_dom_attr_data_t>;
    pub type lxb_html_token_t = php_lexbor_layout::LxbHtmlToken<lxb_html_token_attr_t>;
    pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
    pub type lxb_html_tokenizer_error_t = php_lexbor_layout::LxbHtmlTokenizerError<lxb_char_t, lxb_html_tokenizer_error_id_t>;
    pub type lxb_html_tokenizer_t = php_lexbor_layout::LxbHtmlTokenizer<lxb_html_token_t, lxb_html_tree_t, lexbor_sbst_entry_static_t>;
    pub type lxb_html_track_element_t = c_void;
    pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
    pub type lxb_html_tree_insertion_position_t = ::core::ffi::c_uint;
    pub type lxb_html_tree_t = php_lexbor_layout::LxbHtmlTreeOpaque;
    pub type lxb_html_u_list_element_t = c_void;
    pub type lxb_html_unknown_element_t = c_void;
    pub type lxb_html_video_element_t = c_void;
    pub type lxb_ns_id_t = usize;
    pub type lxb_ns_prefix_data_t = php_lexbor_layout::LxbNsPrefixData<lexbor_hash_entry_t, lxb_ns_prefix_id_t>;
    pub type lxb_selectors_cb_f = php_zend_layout::LxbSelectorsCbF<c_void, c_void, c_void>;
    pub type lxb_selectors_t = c_void;
    pub type lxb_status_t = ::core::ffi::c_uint;
    pub type lxb_tag_data_t = php_lexbor_layout::LxbTagData<lexbor_hash_entry_t, lxb_tag_id_t>;
    pub type lxb_tag_id_t = usize;
    pub type lxb_unicode_form_t = c_void;
    pub type lxb_unicode_idna_entry_t = c_void;
    pub type lxb_unicode_idna_flag_t = c_void;
    pub type lxb_unicode_idna_t = php_lexbor_layout::LxbUnicodeIdna<lxb_unicode_normalizer_t>;
    pub type lxb_unicode_idna_type_t = c_void;
    pub type lxb_unicode_normalizer_t = php_lexbor_layout::LxbUnicodeNormalizer<c_void, c_void, c_void, c_void, c_void>;
    pub type lxb_url_host_t = c_void;
    pub type lxb_url_parser_t = c_void;
    pub type lxb_url_t = c_void;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type xmlNsPtr = *mut c_void;
    pub type php_libxml_private_data_header = c_void;
    pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
    pub type uintptr_t = usize;
    pub type xmlDocPtr = c_void;
    pub type xmlNode = c_void;
    pub type xmlNodePtr = c_void;
    pub type lexbor_action_t = ::core::ffi::c_uint;
    pub type lexbor_hash_cmp_f = php_zend_layout::LexborHashCmpF<lxb_char_t>;
    pub type lexbor_hash_copy_f = php_zend_layout::LexborHashCopyF<lexbor_hash_t, lexbor_hash_entry_t, lxb_char_t, lxb_status_t>;
    pub type lexbor_hash_entry_t = php_lexbor_layout::LexborHashEntry;
    pub type lexbor_hash_id_f = php_zend_layout::LexborHashIdF<lxb_char_t>;
    pub type lexbor_sbst_entry_static_t = php_lexbor_layout::LexborSbstEntryStatic;
    pub type lxb_css_log_type_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_attribute_t = php_lexbor_layout::LxbCssSelectorAttribute<lxb_css_selector_match_t, lxb_css_selector_modifier_t, lexbor_str_t>;
    pub type lxb_css_selector_combinator_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_match_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_modifier_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_pseudo_t = php_lexbor_layout::LxbCssSelectorPseudo;
    pub type lxb_css_selector_u = php_lexbor_layout::LxbCssSelectorU<lxb_css_selector_attribute_t, lxb_css_selector_pseudo_t>;
    pub type lxb_css_style_create_f = php_zend_layout::LxbCssStyleCreateF<lxb_css_memory_t>;
    pub type lxb_css_style_destroy_f = php_zend_layout::LxbCssStyleDestroyF<lxb_css_memory_t>;
    pub type lxb_css_style_serialize_f = php_zend_layout::LxbCssStyleSerializeF<lexbor_serialize_cb_f, lxb_status_t>;
    pub type lxb_css_syntax_begin_at_rule_f = php_zend_layout::LxbCssSyntaxBeginAtRuleF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_at_rule_t>;
    pub type lxb_css_syntax_begin_block_f = php_zend_layout::LxbCssSyntaxBeginBlockF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_block_t>;
    pub type lxb_css_syntax_begin_qualified_rule_f = php_zend_layout::LxbCssSyntaxBeginQualifiedRuleF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_qualified_rule_t>;
    pub type lxb_css_syntax_cb_base_t = php_lexbor_layout::LxbCssSyntaxCbBase<lxb_css_parser_state_f, lxb_css_syntax_cb_done_f>;
    pub type lxb_css_syntax_cb_done_f = php_zend_layout::LxbCssSyntaxCbDoneF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_status_t>;
    pub type lxb_css_syntax_declaration_end_f = php_zend_layout::LxbCssSyntaxDeclarationEndF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_declaration_offset_t, lxb_status_t>;
    pub type lxb_css_syntax_declaration_name_f = php_zend_layout::LxbCssSyntaxDeclarationNameF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_parser_state_f>;
    pub type lxb_css_syntax_declaration_offset_t = php_lexbor_layout::LxbCssSyntaxDeclarationOffset;
    pub type lxb_css_syntax_token_at_keyword_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_bad_string_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_bad_url_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_base_t = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
    pub type lxb_css_syntax_token_cdc_t = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
    pub type lxb_css_syntax_token_comment_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_delim_t = php_lexbor_layout::LxbCssSyntaxTokenDelim<lxb_css_syntax_token_base_t, lxb_codepoint_t>;
    pub type lxb_css_syntax_token_dimension_t = php_lexbor_layout::LxbCssSyntaxTokenDimension<lxb_css_syntax_token_number_t, lxb_css_syntax_token_string_t>;
    pub type lxb_css_syntax_token_function_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_hash_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_ident_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_l_parenthesis_t = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
    pub type lxb_css_syntax_token_number_t = php_lexbor_layout::LxbCssSyntaxTokenNumber<lxb_css_syntax_token_base_t>;
    pub type lxb_css_syntax_token_percentage_t = php_lexbor_layout::LxbCssSyntaxTokenNumber<lxb_css_syntax_token_base_t>;
    pub type lxb_css_syntax_token_r_parenthesis_t = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
    pub type lxb_css_syntax_token_string_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_terminated_t = php_lexbor_layout::LxbCssSyntaxTokenBase<lxb_char_t, uintptr_t>;
    pub type lxb_css_syntax_token_u = php_lexbor_layout::LxbCssSyntaxTokenU<lxb_css_syntax_token_base_t, lxb_css_syntax_token_comment_t, lxb_css_syntax_token_number_t, lxb_css_syntax_token_dimension_t, lxb_css_syntax_token_percentage_t, lxb_css_syntax_token_hash_t, lxb_css_syntax_token_string_t, lxb_css_syntax_token_bad_string_t, lxb_css_syntax_token_delim_t, lxb_css_syntax_token_unicode_range_t, lxb_css_syntax_token_l_parenthesis_t, lxb_css_syntax_token_r_parenthesis_t, lxb_css_syntax_token_cdc_t, lxb_css_syntax_token_function_t, lxb_css_syntax_token_ident_t, lxb_css_syntax_token_url_t, lxb_css_syntax_token_bad_url_t, lxb_css_syntax_token_at_keyword_t, lxb_css_syntax_token_whitespace_t, lxb_css_syntax_token_terminated_t>;
    pub type lxb_css_syntax_token_unicode_range_t = php_lexbor_layout::LxbCssSyntaxTokenUnicodeRange<lxb_css_syntax_token_base_t, lxb_codepoint_t>;
    pub type lxb_css_syntax_token_url_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_syntax_token_whitespace_t = php_lexbor_layout::LxbCssSyntaxTokenString<lxb_css_syntax_token_base_t, lxb_char_t>;
    pub type lxb_css_value_integer_t = php_lexbor_layout::LxbCssValueInteger;
    pub type lxb_css_value_number_t = php_lexbor_layout::LxbCssValuePercentage;
    pub type lxb_dom_document_css_t = php_lexbor_layout::LxbDomDocumentCssOpaque;
    pub type lxb_html_document_parse_cb_t = php_lexbor_layout::LxbHtmlDocumentParseCb<lxb_html_tree_t, lxb_dom_node_t>;
    pub type lxb_html_parser_state_t = ::core::ffi::c_uint;
    pub type lxb_ns_prefix_id_t = usize;
    pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
    extern "C" {
        pub fn lexbor_array_delete(array: *mut lexbor_array_t, begin: size_t, length: size_t);
        pub fn lexbor_array_obj_create() -> *mut lexbor_array_obj_t;
        pub fn lexbor_array_obj_destroy( array: *mut lexbor_array_obj_t, self_destroy: bool, ) -> *mut lexbor_array_obj_t;
        pub fn lexbor_array_obj_init( array: *mut lexbor_array_obj_t, size: size_t, struct_size: size_t, ) -> lxb_status_t;
        pub fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut c_void;
        pub fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut c_void;
        pub fn lexbor_array_pop(array: *mut lexbor_array_t) -> *mut c_void;
        pub fn lexbor_array_push( array: *mut lexbor_array_t, value: *mut c_void, ) -> lxb_status_t;
        pub fn lexbor_calloc(num: size_t, size: size_t) -> *mut c_void;
        pub fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut c_void;
        pub fn lexbor_dobject_free( dobject: *mut lexbor_dobject_t, data: *mut c_void, ) -> *mut c_void;
        pub fn lexbor_free(dst: *mut c_void) -> *mut c_void;
        pub fn lexbor_hash_insert( hash: *mut lexbor_hash_t, insert: *const lexbor_hash_insert_t, key: *const lxb_char_t, length: size_t, ) -> *mut c_void;
        pub fn lexbor_hash_search( hash: *mut lexbor_hash_t, search: *const lexbor_hash_search_t, key: *const lxb_char_t, length: size_t, ) -> *mut c_void;
        pub fn lexbor_libxml2_bridge_convert_document( document: *mut lxb_html_document_t, doc_out: *mut xmlDocPtr, compact_text_nodes: bool, create_default_ns: bool, private_data: *mut php_dom_private_data, ) -> lexbor_libxml2_bridge_status;
        pub fn lexbor_libxml2_bridge_convert_fragment( start_node: *mut lxb_dom_node_t, lxml_doc: xmlDocPtr, fragment_out: *mut xmlNodePtr, compact_text_nodes: bool, create_default_ns: bool, in_template_contents: bool, private_data: *mut php_dom_private_data, ) -> lexbor_libxml2_bridge_status;
        pub fn lexbor_libxml2_bridge_copy_observations( tree: *mut lxb_html_tree_t, observations: *mut lexbor_libxml2_bridge_extracted_observations, );
        pub fn lexbor_libxml2_bridge_parse_context_init( ctx: *mut lexbor_libxml2_bridge_parse_context, );
        pub fn lexbor_libxml2_bridge_parse_set_error_callbacks( ctx: *mut lexbor_libxml2_bridge_parse_context, tokenizer_error_reporter: lexbor_libxml2_bridge_tokenizer_error_reporter, tree_error_reporter: lexbor_libxml2_bridge_tree_error_reporter, );
        pub fn lexbor_libxml2_bridge_report_errors( ctx: *const lexbor_libxml2_bridge_parse_context, parser: *mut lxb_html_parser_t, input_html: *const lxb_char_t, chunk_offset: size_t, error_index_offset_tokenizer: *mut size_t, error_index_offset_tree: *mut size_t, );
        pub fn lexbor_malloc(size: size_t) -> *mut c_void;
        pub fn lexbor_mraw_alloc( mraw: *mut lexbor_mraw_t, size: size_t, ) -> *mut c_void;
        pub fn lexbor_mraw_calloc( mraw: *mut lexbor_mraw_t, size: size_t, ) -> *mut c_void;
        pub fn lexbor_mraw_free( mraw: *mut lexbor_mraw_t, data: *mut c_void, ) -> *mut c_void;
        pub fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
        pub fn lexbor_plog_destroy( plog: *mut lexbor_plog_t, self_destroy: bool, ) -> *mut lexbor_plog_t;
        pub fn lexbor_realloc( dst: *mut c_void, size: size_t, ) -> *mut c_void;
        pub fn lexbor_shs_entry_get_lower_static( root: *const lexbor_shs_entry_t, key: *const lxb_char_t, key_len: size_t, ) -> *const lexbor_shs_entry_t;
        pub fn lexbor_shs_entry_get_static( tree: *const lexbor_shs_entry_t, key: *const lxb_char_t, size: size_t, ) -> *const lexbor_shs_entry_t;
        pub fn lexbor_str_append( str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, data: *const lxb_char_t, length: size_t, ) -> *mut lxb_char_t;
        pub fn lexbor_str_data_casecmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
        pub fn lexbor_str_data_cmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
        pub fn lexbor_str_data_ncasecmp( first: *const lxb_char_t, sec: *const lxb_char_t, size: size_t, ) -> bool;
        pub fn lexbor_str_data_ncasecmp_first( first: *const lxb_char_t, sec: *const lxb_char_t, sec_size: size_t, ) -> *const lxb_char_t;
        pub fn lexbor_str_data_ncmp( first: *const lxb_char_t, sec: *const lxb_char_t, size: size_t, ) -> bool;
        pub fn lexbor_str_destroy( str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, destroy_obj: bool, ) -> *mut lexbor_str_t;
        pub fn lexbor_str_init( str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, size: size_t, ) -> *mut lxb_char_t;
        pub fn lexbor_str_realloc( str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, new_size: size_t, ) -> *mut lxb_char_t;
        pub fn lexbor_str_strip_collapse_whitespace(target: *mut lexbor_str_t);
        pub fn lxb_css_at_rule__custom_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_at_rule__custom_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule__custom_prelude( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule__custom_prelude_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule__custom_prelude_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule__undef_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_at_rule__undef_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule__undef_prelude( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule__undef_prelude_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule__undef_prelude_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_convert_to_undef( parser: *mut lxb_css_parser_t, at: *mut lxb_css_rule_at_t, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_create( parser: *mut lxb_css_parser_t, name: *const lxb_char_t, length: size_t, out_entry: *mut *const lxb_css_entry_at_rule_data_t, ) -> *mut lxb_css_rule_at_t;
        pub fn lxb_css_at_rule_font_face_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_at_rule_font_face_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_font_face_prelude( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_font_face_prelude_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_font_face_prelude_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_media_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_at_rule_media_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_media_prelude( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_media_prelude_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_media_prelude_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_namespace_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_at_rule_namespace_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_namespace_prelude( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_at_rule_namespace_prelude_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_at_rule_namespace_prelude_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_declaration_create( parser: *mut lxb_css_parser_t, name: *const lxb_char_t, length: size_t, out_entry: *mut *const lxb_css_entry_data_t, ) -> *mut lxb_css_rule_declaration_t;
        pub fn lxb_css_make_data( parser: *mut lxb_css_parser_t, str: *mut lexbor_str_t, begin: size_t, end: size_t, ) -> lxb_status_t;
        pub fn lxb_css_parser_clean(parser: *mut lxb_css_parser_t);
        pub fn lxb_css_parser_destroy( parser: *mut lxb_css_parser_t, self_destroy: bool, ) -> *mut lxb_css_parser_t;
        pub fn lxb_css_parser_fail(parser: *mut lxb_css_parser_t, status: lxb_status_t) -> bool;
        pub fn lxb_css_parser_failed(parser: *mut lxb_css_parser_t) -> bool;
        pub fn lxb_css_parser_init( parser: *mut lxb_css_parser_t, tkz: *mut lxb_css_syntax_tokenizer_t, ) -> lxb_status_t;
        pub fn lxb_css_parser_memory_fail(parser: *mut lxb_css_parser_t) -> bool;
        pub fn lxb_css_parser_memory_fail_null( parser: *mut lxb_css_parser_t, ) -> *mut c_void;
        pub fn lxb_css_parser_memory_fail_status(parser: *mut lxb_css_parser_t) -> lxb_status_t;
        pub fn lxb_css_parser_states_next( parser: *mut lxb_css_parser_t, next: lxb_css_parser_state_f, back: lxb_css_parser_state_f, ctx: *mut c_void, root: bool, ) -> *mut lxb_css_parser_state_t;
        pub fn lxb_css_parser_stop(parser: *mut lxb_css_parser_t) -> bool;
        pub fn lxb_css_parser_success(parser: *mut lxb_css_parser_t) -> bool;
        pub fn lxb_css_parser_types_push( parser: *mut lxb_css_parser_t, type_0: lxb_css_syntax_token_type_t, ) -> lxb_status_t;
        pub fn lxb_css_parser_unexpected(parser: *mut lxb_css_parser_t) -> bool;
        pub fn lxb_css_parser_unexpected_data( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ) -> bool;
        pub fn lxb_css_parser_unexpected_status(parser: *mut lxb_css_parser_t) -> lxb_status_t;
        pub fn lxb_css_property__undef_create( memory: *mut lxb_css_memory_t, ) -> *mut c_void;
        pub fn lxb_css_property_by_id(id: uintptr_t) -> *const lxb_css_entry_data_t;
        pub fn lxb_css_property_by_name( name: *const lxb_char_t, length: size_t, ) -> *const lxb_css_entry_data_t;
        pub fn lxb_css_property_state__custom( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state__undef( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_align_content( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_align_items( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_align_self( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_alignment_baseline( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_background_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_baseline_shift( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_baseline_source( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_bottom( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_bottom_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_left( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_left_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_right( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_right_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_top( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_border_top_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_bottom( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_box_sizing( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_clear( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_direction( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_display( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_dominant_baseline( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_basis( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_direction( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_flow( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_grow( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_shrink( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_flex_wrap( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_float( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_float_defer( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_float_offset( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_float_reference( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_font_family( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_font_size( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_font_stretch( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_font_style( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_font_weight( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_hanging_punctuation( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_height( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_hyphens( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_inset_block_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_inset_block_start( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_inset_inline_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_inset_inline_start( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_justify_content( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_left( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_letter_spacing( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_line_break( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_line_height( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_margin( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_margin_bottom( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_margin_left( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_margin_right( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_margin_top( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_max_height( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_max_width( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_min_height( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_min_width( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_opacity( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_order( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_overflow_block( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_overflow_inline( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_overflow_wrap( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_overflow_x( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_overflow_y( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_padding( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_padding_bottom( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_padding_left( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_padding_right( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_padding_top( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_position( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_right( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_tab_size( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_align( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_align_all( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_align_last( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_combine_upright( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_decoration( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_decoration_color( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_decoration_line( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_decoration_style( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_indent( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_justify( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_orientation( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_overflow( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_text_transform( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_top( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_unicode_bidi( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_vertical_align( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_visibility( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_white_space( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_width( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_word_break( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_word_spacing( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_word_wrap( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_wrap_flow( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_wrap_through( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_writing_mode( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_property_state_z_index( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_rule_at_destroy( at: *mut lxb_css_rule_at_t, self_destroy: bool, ) -> *mut lxb_css_rule_at_t;
        pub fn lxb_css_rule_declaration_destroy( declr: *mut lxb_css_rule_declaration_t, self_destroy: bool, ) -> *mut lxb_css_rule_declaration_t;
        pub fn lxb_css_rule_declaration_list_destroy( list: *mut lxb_css_rule_declaration_list_t, self_destroy: bool, ) -> *mut lxb_css_rule_declaration_list_t;
        pub fn lxb_css_rule_destroy( node: *mut lxb_css_rule_t, self_destroy: bool, ) -> *mut c_void;
        pub fn lxb_css_rule_list_destroy( list: *mut lxb_css_rule_list_t, self_destroy: bool, ) -> *mut lxb_css_rule_list_t;
        pub fn lxb_css_rule_list_serialize( list: *const lxb_css_rule_list_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_rule_style_destroy( style: *mut lxb_css_rule_style_t, self_destroy: bool, ) -> *mut lxb_css_rule_style_t;
        pub fn lxb_css_selector_create( list: *mut lxb_css_selector_list_t, ) -> *mut lxb_css_selector_t;
        pub fn lxb_css_selector_destroy(selector: *mut lxb_css_selector_t);
        pub fn lxb_css_selector_list_create( mem: *mut lxb_css_memory_t, ) -> *mut lxb_css_selector_list_t;
        pub fn lxb_css_selector_list_destroy(list: *mut lxb_css_selector_list_t);
        pub fn lxb_css_selector_list_destroy_chain(list: *mut lxb_css_selector_list_t);
        pub fn lxb_css_selector_list_destroy_memory(list: *mut lxb_css_selector_list_t);
        pub fn lxb_css_selector_list_selectors_remove( selectors: *mut lxb_css_selectors_t, list: *mut lxb_css_selector_list_t, );
        pub fn lxb_css_selector_pseudo_class_function_by_id( id: c_uint, ) -> *const lxb_css_selectors_pseudo_data_func_t;
        pub fn lxb_css_selector_pseudo_class_function_by_name( name: *const lxb_char_t, length: size_t, ) -> *const lxb_css_selectors_pseudo_data_func_t;
        pub fn lxb_css_selector_pseudo_element_function_by_id( id: c_uint, ) -> *const lxb_css_selectors_pseudo_data_func_t;
        pub fn lxb_css_selector_pseudo_element_function_by_name( name: *const lxb_char_t, length: size_t, ) -> *const lxb_css_selectors_pseudo_data_func_t;
        pub fn lxb_css_selector_pseudo_function_by_id( id: c_uint, is_class: bool, ) -> *const lxb_css_selectors_pseudo_data_func_t;
        pub fn lxb_css_selector_serialize_list_chain( list: *mut lxb_css_selector_list_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_selectors_clean(selectors: *mut lxb_css_selectors_t);
        pub fn lxb_css_selectors_create() -> *mut lxb_css_selectors_t;
        pub fn lxb_css_selectors_destroy( selectors: *mut lxb_css_selectors_t, self_destroy: bool, ) -> *mut lxb_css_selectors_t;
        pub fn lxb_css_selectors_init(selectors: *mut lxb_css_selectors_t) -> lxb_status_t;
        pub fn lxb_css_selectors_parse( parser: *mut lxb_css_parser_t, data: *const lxb_char_t, length: size_t, ) -> *mut lxb_css_selector_list_t;
        pub fn lxb_css_selectors_state_complex( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_complex_list( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_compound( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_compound_list( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_function_end( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_selectors_state_function_forgiving( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_selectors_state_function_forgiving_relative( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, failed: bool, ) -> lxb_status_t;
        pub fn lxb_css_selectors_state_pseudo_class_function__undef( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_current( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_dir( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_has( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_is( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_lang( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_lexbor_contains( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_not( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_child( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_col( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_last_child( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_last_col( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_last_of_type( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_nth_of_type( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_class_function_where( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_pseudo_element_function__undef( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_relative( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_relative_list( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_simple( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_selectors_state_simple_list( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_state_at_rule_block_begin( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, out_rule: *mut *mut c_void, ) -> *const lxb_css_syntax_cb_block_t;
        pub fn lxb_css_state_blank( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_state_cb_declarations() -> *const lxb_css_syntax_cb_declarations_t;
        pub fn lxb_css_state_cb_list_rules() -> *const lxb_css_syntax_cb_list_rules_t;
        pub fn lxb_css_state_failed( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_state_stop( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_state_success( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, ctx: *mut c_void, ) -> bool;
        pub fn lxb_css_syntax_anb_handler( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, anb: *mut lxb_css_syntax_anb_t, ) -> lxb_status_t;
        pub fn lxb_css_syntax_consume_function( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, func: *const lxb_css_syntax_cb_function_t, back: lxb_css_parser_state_f, ctx: *mut c_void, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parse_declarations( parser: *mut lxb_css_parser_t, cb: *const lxb_css_syntax_cb_declarations_t, data: *const lxb_char_t, length: size_t, ) -> *mut lxb_css_rule_declaration_list_t;
        pub fn lxb_css_syntax_parse_list_rules( parser: *mut lxb_css_parser_t, cb: *const lxb_css_syntax_cb_list_rules_t, data: *const lxb_char_t, length: size_t, ) -> *mut lxb_css_rule_list_t;
        pub fn lxb_css_syntax_parser_at_rule_push( parser: *mut lxb_css_parser_t, at_rule: *const lxb_css_syntax_cb_at_rule_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, nested: bool, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_block_push( parser: *mut lxb_css_parser_t, block: *const lxb_css_syntax_cb_block_t, back: lxb_css_parser_state_f, ctx: *mut c_void, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_components_push( parser: *mut lxb_css_parser_t, comp: *const lxb_css_syntax_cb_components_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_consume(parser: *mut lxb_css_parser_t);
        pub fn lxb_css_syntax_parser_declarations_push( parser: *mut lxb_css_parser_t, declr: *const lxb_css_syntax_cb_declarations_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, name_validate: bool, nested: bool, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_function_push( parser: *mut lxb_css_parser_t, func: *const lxb_css_syntax_cb_function_t, back: lxb_css_parser_state_f, ctx: *mut c_void, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_list_rules_push( parser: *mut lxb_css_parser_t, list_rules: *const lxb_css_syntax_cb_list_rules_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_pipe_push( parser: *mut lxb_css_parser_t, pipe: *const lxb_css_syntax_cb_pipe_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_qualified_push( parser: *mut lxb_css_parser_t, qualified: *const lxb_css_syntax_cb_qualified_rule_t, back: lxb_css_parser_state_f, ctx: *mut c_void, stop: lxb_css_syntax_token_type_t, nested: bool, ) -> *mut lxb_css_syntax_rule_t;
        pub fn lxb_css_syntax_parser_run(parser: *mut lxb_css_parser_t) -> lxb_status_t;
        pub fn lxb_css_syntax_parser_token( parser: *mut lxb_css_parser_t, ) -> *const lxb_css_syntax_token_t;
        pub fn lxb_css_syntax_parser_token_wo_ws( parser: *mut lxb_css_parser_t, ) -> *const lxb_css_syntax_token_t;
        pub fn lxb_css_syntax_stack_expand( parser: *mut lxb_css_parser_t, count: size_t, ) -> lxb_status_t;
        pub fn lxb_css_syntax_token( tkz: *mut lxb_css_syntax_tokenizer_t, ) -> *mut lxb_css_syntax_token_t;
        pub fn lxb_css_syntax_token_consume(tkz: *mut lxb_css_syntax_tokenizer_t);
        pub fn lxb_css_syntax_token_error( parser: *mut lxb_css_parser_t, token: *const lxb_css_syntax_token_t, module_name: *const c_char, ) -> *mut lxb_css_log_message_t;
        pub fn lxb_css_syntax_token_next( tkz: *mut lxb_css_syntax_tokenizer_t, ) -> *mut lxb_css_syntax_token_t;
        pub fn lxb_css_value_by_name( name: *const lxb_char_t, length: size_t, ) -> lxb_css_value_type_t;
        pub fn lxb_css_value_color_serialize( color: *const lxb_css_value_color_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_integer_type_sr( num: *const lxb_css_value_integer_type_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_length_percentage_sr( lp: *const lxb_css_value_length_percentage_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_length_percentage_type_sr( lpt: *const lxb_css_value_length_percentage_type_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_number_length_percentage_type_sr( nlp: *const lxb_css_value_number_length_percentage_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_number_length_sr( nl: *const lxb_css_value_number_length_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_number_percentage_sr( np: *const lxb_css_value_number_percentage_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_css_value_number_type_sr( num: *const lxb_css_value_number_type_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_dom_attr_clone_name_value( attr_from: *mut lxb_dom_attr_t, attr_to: *mut lxb_dom_attr_t, ) -> lxb_status_t;
        pub fn lxb_dom_attr_data_by_id( hash: *mut lexbor_hash_t, attr_id: lxb_dom_attr_id_t, ) -> *const lxb_dom_attr_data_t;
        pub fn lxb_dom_attr_data_by_local_name( hash: *mut lexbor_hash_t, name: *const lxb_char_t, length: size_t, ) -> *const lxb_dom_attr_data_t;
        pub fn lxb_dom_attr_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_attr_t;
        pub fn lxb_dom_attr_interface_destroy(attr: *mut lxb_dom_attr_t) -> *mut lxb_dom_attr_t;
        pub fn lxb_dom_attr_local_name_append( hash: *mut lexbor_hash_t, name: *const lxb_char_t, length: size_t, ) -> *mut lxb_dom_attr_data_t;
        pub fn lxb_dom_attr_qualified_name( attr: *mut lxb_dom_attr_t, len: *mut size_t, ) -> *const lxb_char_t;
        pub fn lxb_dom_attr_qualified_name_append( hash: *mut lexbor_hash_t, name: *const lxb_char_t, length: size_t, ) -> *mut lxb_dom_attr_data_t;
        pub fn lxb_dom_attr_set_existing_value( attr: *mut lxb_dom_attr_t, value: *const lxb_char_t, value_len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_attr_set_value_wo_copy( attr: *mut lxb_dom_attr_t, value: *mut lxb_char_t, value_len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_cdata_section_interface_destroy( cdata_section: *mut lxb_dom_cdata_section_t, ) -> *mut lxb_dom_cdata_section_t;
        pub fn lxb_dom_character_data_replace( ch_data: *mut lxb_dom_character_data_t, data: *const lxb_char_t, len: size_t, offset: size_t, count: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_comment_interface_clone( document: *mut lxb_dom_document_t, text: *const lxb_dom_comment_t, ) -> *mut lxb_dom_comment_t;
        pub fn lxb_dom_comment_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_comment_t;
        pub fn lxb_dom_comment_interface_destroy( comment: *mut lxb_dom_comment_t, ) -> *mut lxb_dom_comment_t;
        pub fn lxb_dom_document_attach_doctype( document: *mut lxb_dom_document_t, doctype: *mut lxb_dom_document_type_t, );
        pub fn lxb_dom_document_attach_element( document: *mut lxb_dom_document_t, element: *mut lxb_dom_element_t, );
        pub fn lxb_dom_document_clean(document: *mut lxb_dom_document_t) -> lxb_status_t;
        pub fn lxb_dom_document_create_element( document: *mut lxb_dom_document_t, local_name: *const lxb_char_t, lname_len: size_t, reserved_for_opt: *mut c_void, ) -> *mut lxb_dom_element_t;
        pub fn lxb_dom_document_create_text_node( document: *mut lxb_dom_document_t, data: *const lxb_char_t, len: size_t, ) -> *mut lxb_dom_text_t;
        pub fn lxb_dom_document_destroy( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_document_t;
        pub fn lxb_dom_document_destroy_element( element: *mut lxb_dom_element_t, ) -> *mut lxb_dom_element_t;
        pub fn lxb_dom_document_fragment_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_document_fragment_t;
        pub fn lxb_dom_document_fragment_interface_destroy( document_fragment: *mut lxb_dom_document_fragment_t, ) -> *mut lxb_dom_document_fragment_t;
        pub fn lxb_dom_document_import_node( doc: *mut lxb_dom_document_t, node: *mut lxb_dom_node_t, deep: bool, ) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_document_init( document: *mut lxb_dom_document_t, owner: *mut lxb_dom_document_t, create_interface: lxb_dom_interface_create_f, clone_interface: lxb_dom_interface_clone_f, destroy_interface: lxb_dom_interface_destroy_f, type_0: lxb_dom_document_dtype_t, ns: c_uint, ) -> lxb_status_t;
        pub fn lxb_dom_document_interface_clone( document: *mut lxb_dom_document_t, doc: *const lxb_dom_document_t, ) -> *mut lxb_dom_document_t;
        pub fn lxb_dom_document_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_document_t;
        pub fn lxb_dom_document_interface_destroy( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_document_t;
        pub fn lxb_dom_document_type_interface_clone( document: *mut lxb_dom_document_t, dtype: *const lxb_dom_document_type_t, ) -> *mut lxb_dom_document_type_t;
        pub fn lxb_dom_document_type_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_document_type_t;
        pub fn lxb_dom_document_type_interface_destroy( document_type: *mut lxb_dom_document_type_t, ) -> *mut lxb_dom_document_type_t;
        pub fn lxb_dom_element_attr_append( element: *mut lxb_dom_element_t, attr: *mut lxb_dom_attr_t, ) -> lxb_status_t;
        pub fn lxb_dom_element_attr_by_id( element: *mut lxb_dom_element_t, attr_id: lxb_dom_attr_id_t, ) -> *mut lxb_dom_attr_t;
        pub fn lxb_dom_element_attr_by_local_name_data( element: *mut lxb_dom_element_t, data: *const lxb_dom_attr_data_t, ) -> *mut lxb_dom_attr_t;
        pub fn lxb_dom_element_attr_is_exist( element: *mut lxb_dom_element_t, qualified_name: *const lxb_char_t, length: size_t, ) -> *mut lxb_dom_attr_t;
        pub fn lxb_dom_element_compare( first: *mut lxb_dom_element_t, second: *mut lxb_dom_element_t, ) -> bool;
        pub fn lxb_dom_element_interface_clone( document: *mut lxb_dom_document_t, element: *const lxb_dom_element_t, ) -> *mut lxb_dom_element_t;
        pub fn lxb_dom_element_interface_copy( dst: *mut lxb_dom_element_t, src: *const lxb_dom_element_t, ) -> lxb_status_t;
        pub fn lxb_dom_element_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_element_t;
        pub fn lxb_dom_element_interface_destroy( element: *mut lxb_dom_element_t, ) -> *mut lxb_dom_element_t;
        pub fn lxb_dom_element_qualified_name( element: *mut lxb_dom_element_t, len: *mut size_t, ) -> *const lxb_char_t;
        pub fn lxb_dom_element_qualified_name_set( element: *mut lxb_dom_element_t, prefix: *const lxb_char_t, prefix_len: size_t, lname: *const lxb_char_t, lname_len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_element_tag_name( element: *mut lxb_dom_element_t, len: *mut size_t, ) -> *const lxb_char_t;
        pub fn lxb_dom_interface_clone( document: *mut lxb_dom_document_t, intrfc: *const c_void, ) -> *mut c_void;
        pub fn lxb_dom_interface_create( document: *mut lxb_dom_document_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, ) -> *mut c_void;
        pub fn lxb_dom_node_by_attr( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, qualified_name: *const lxb_char_t, qname_len: size_t, value: *const lxb_char_t, value_len: size_t, case_insensitive: bool, ) -> lxb_status_t;
        pub fn lxb_dom_node_by_attr_begin( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, qualified_name: *const lxb_char_t, qname_len: size_t, value: *const lxb_char_t, value_len: size_t, case_insensitive: bool, ) -> lxb_status_t;
        pub fn lxb_dom_node_by_attr_contain( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, qualified_name: *const lxb_char_t, qname_len: size_t, value: *const lxb_char_t, value_len: size_t, case_insensitive: bool, ) -> lxb_status_t;
        pub fn lxb_dom_node_by_attr_end( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, qualified_name: *const lxb_char_t, qname_len: size_t, value: *const lxb_char_t, value_len: size_t, case_insensitive: bool, ) -> lxb_status_t;
        pub fn lxb_dom_node_by_class_name( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, class_name: *const lxb_char_t, len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_node_by_id( root: *mut lxb_dom_node_t, qualified_name: *const lxb_char_t, len: size_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_by_tag_name( root: *mut lxb_dom_node_t, collection: *mut lxb_dom_collection_t, qualified_name: *const lxb_char_t, len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_node_clone(node: *mut lxb_dom_node_t, deep: bool) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_destroy_deep(root: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_insert_before_wo_events( to: *mut lxb_dom_node_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_dom_node_insert_child(to: *mut lxb_dom_node_t, node: *mut lxb_dom_node_t);
        pub fn lxb_dom_node_insert_child_wo_events( to: *mut lxb_dom_node_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_dom_node_interface_clone( document: *mut lxb_dom_document_t, node: *const lxb_dom_node_t, is_attr: bool, ) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_interface_copy( dst: *mut lxb_dom_node_t, src: *const lxb_dom_node_t, is_attr: bool, ) -> lxb_status_t;
        pub fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
        pub fn lxb_dom_node_remove(node: *mut lxb_dom_node_t);
        pub fn lxb_dom_node_remove_wo_events(node: *mut lxb_dom_node_t);
        pub fn lxb_dom_node_replace_all_spec( parent: *mut lxb_dom_node_t, node: *mut lxb_dom_node_t, ) -> lxb_dom_exception_code_t;
        pub fn lxb_dom_node_simple_walk( root: *mut lxb_dom_node_t, walker_cb: lxb_dom_node_simple_walker_f, ctx: *mut c_void, );
        pub fn lxb_dom_node_text_content_set( node: *mut lxb_dom_node_t, content: *const lxb_char_t, len: size_t, ) -> lxb_status_t;
        pub fn lxb_dom_processing_instruction_interface_clone( document: *mut lxb_dom_document_t, processing_instruction: *const lxb_dom_processing_instruction_t, ) -> *mut lxb_dom_processing_instruction_t;
        pub fn lxb_dom_processing_instruction_interface_destroy( processing_instruction: *mut lxb_dom_processing_instruction_t, ) -> *mut lxb_dom_processing_instruction_t;
        pub fn lxb_dom_text_interface_clone( document: *mut lxb_dom_document_t, text: *const lxb_dom_text_t, ) -> *mut lxb_dom_text_t;
        pub fn lxb_dom_text_interface_create( document: *mut lxb_dom_document_t, ) -> *mut lxb_dom_text_t;
        pub fn lxb_dom_text_interface_destroy(text: *mut lxb_dom_text_t) -> *mut lxb_dom_text_t;
        pub fn lxb_encoding_data(encoding: lxb_encoding_t) -> *const lxb_encoding_data_t;
        pub fn lxb_encoding_data_by_name( name: *const lxb_char_t, length: size_t, ) -> *const lxb_encoding_data_t;
        pub fn lxb_encoding_data_by_pre_name( name: *const lxb_char_t, length: size_t, ) -> *const lxb_encoding_data_t;
        pub fn lxb_encoding_decode_auto( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_auto_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_big5( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_big5_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_default( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_default_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_euc_jp( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_euc_jp_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_euc_kr( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_euc_kr_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_gb18030( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_gb18030_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_gbk( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_gbk_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_ibm866( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_ibm866_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_2022_jp( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_2022_jp_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_10( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_10_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_13( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_13_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_14( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_14_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_15( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_15_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_16( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_16_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_2( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_2_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_3( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_3_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_4( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_4_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_5( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_5_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_6( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_6_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_7( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_7_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_8( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_8_i( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_iso_8859_8_i_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_iso_8859_8_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_koi8_r( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_koi8_r_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_koi8_u( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_koi8_u_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_macintosh( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_macintosh_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_replacement( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_replacement_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_shift_jis( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_shift_jis_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_undefined( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_undefined_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_utf_16be( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_utf_16be_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_utf_16le( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_utf_16le_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_utf_8( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_utf_8_length(data: lxb_char_t) -> uint8_t;
        pub fn lxb_encoding_decode_utf_8_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_valid_utf_8_single( data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1250( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1250_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1251( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1251_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1252( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1252_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1253( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1253_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1254( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1254_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1255( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1255_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1256( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1256_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1257( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1257_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_1258( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_1258_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_windows_874( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_windows_874_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_x_mac_cyrillic( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_x_mac_cyrillic_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_decode_x_user_defined( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_encoding_decode_x_user_defined_single( ctx: *mut lxb_encoding_decode_t, data: *mut *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_codepoint_t;
        pub fn lxb_encoding_encode_auto( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_auto_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_big5( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_big5_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_default( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_default_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_euc_jp( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_euc_jp_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_euc_kr( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_euc_kr_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_gb18030( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_gb18030_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_gbk( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_gbk_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_ibm866( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_ibm866_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_2022_jp( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_2022_jp_eof( ctx: *mut lxb_encoding_encode_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_2022_jp_eof_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_2022_jp_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_10( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_10_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_13( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_13_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_14( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_14_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_15( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_15_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_16( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_16_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_2( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_2_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_3( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_3_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_4( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_4_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_5( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_5_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_6( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_6_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_7( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_7_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_8( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_8_i( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_iso_8859_8_i_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_iso_8859_8_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_koi8_r( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_koi8_r_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_koi8_u( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_koi8_u_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_macintosh( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_macintosh_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_replacement( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_replacement_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_shift_jis( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_shift_jis_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_undefined( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_undefined_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_utf_16be( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_utf_16be_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_utf_16le( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_utf_16le_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_utf_8( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_utf_8_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1250( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1250_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1251( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1251_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1252( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1252_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1253( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1253_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1254( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1254_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1255( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1255_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1256( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1256_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1257( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1257_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_1258( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_1258_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_windows_874( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_windows_874_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_x_mac_cyrillic( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_x_mac_cyrillic_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_encoding_encode_x_user_defined( ctx: *mut lxb_encoding_encode_t, cp: *mut *const lxb_codepoint_t, end: *const lxb_codepoint_t, ) -> lxb_status_t;
        pub fn lxb_encoding_encode_x_user_defined_single( ctx: *mut lxb_encoding_encode_t, data: *mut *mut lxb_char_t, end: *const lxb_char_t, cp: lxb_codepoint_t, ) -> int8_t;
        pub fn lxb_html_anchor_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_anchor_element_t;
        pub fn lxb_html_anchor_element_interface_destroy( anchor_element: *mut lxb_html_anchor_element_t, ) -> *mut lxb_html_anchor_element_t;
        pub fn lxb_html_area_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_area_element_t;
        pub fn lxb_html_area_element_interface_destroy( area_element: *mut lxb_html_area_element_t, ) -> *mut lxb_html_area_element_t;
        pub fn lxb_html_audio_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_audio_element_t;
        pub fn lxb_html_audio_element_interface_destroy( audio_element: *mut lxb_html_audio_element_t, ) -> *mut lxb_html_audio_element_t;
        pub fn lxb_html_base_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_base_element_t;
        pub fn lxb_html_base_element_interface_destroy( base_element: *mut lxb_html_base_element_t, ) -> *mut lxb_html_base_element_t;
        pub fn lxb_html_body_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_body_element_t;
        pub fn lxb_html_body_element_interface_destroy( body_element: *mut lxb_html_body_element_t, ) -> *mut lxb_html_body_element_t;
        pub fn lxb_html_br_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_br_element_t;
        pub fn lxb_html_br_element_interface_destroy( br_element: *mut lxb_html_br_element_t, ) -> *mut lxb_html_br_element_t;
        pub fn lxb_html_button_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_button_element_t;
        pub fn lxb_html_button_element_interface_destroy( button_element: *mut lxb_html_button_element_t, ) -> *mut lxb_html_button_element_t;
        pub fn lxb_html_canvas_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_canvas_element_t;
        pub fn lxb_html_canvas_element_interface_destroy( canvas_element: *mut lxb_html_canvas_element_t, ) -> *mut lxb_html_canvas_element_t;
        pub fn lxb_html_d_list_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_d_list_element_t;
        pub fn lxb_html_d_list_element_interface_destroy( d_list_element: *mut lxb_html_d_list_element_t, ) -> *mut lxb_html_d_list_element_t;
        pub fn lxb_html_data_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_data_element_t;
        pub fn lxb_html_data_element_interface_destroy( data_element: *mut lxb_html_data_element_t, ) -> *mut lxb_html_data_element_t;
        pub fn lxb_html_data_list_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_data_list_element_t;
        pub fn lxb_html_data_list_element_interface_destroy( data_list_element: *mut lxb_html_data_list_element_t, ) -> *mut lxb_html_data_list_element_t;
        pub fn lxb_html_details_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_details_element_t;
        pub fn lxb_html_details_element_interface_destroy( details_element: *mut lxb_html_details_element_t, ) -> *mut lxb_html_details_element_t;
        pub fn lxb_html_dialog_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_dialog_element_t;
        pub fn lxb_html_dialog_element_interface_destroy( dialog_element: *mut lxb_html_dialog_element_t, ) -> *mut lxb_html_dialog_element_t;
        pub fn lxb_html_directory_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_directory_element_t;
        pub fn lxb_html_directory_element_interface_destroy( directory_element: *mut lxb_html_directory_element_t, ) -> *mut lxb_html_directory_element_t;
        pub fn lxb_html_div_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_div_element_t;
        pub fn lxb_html_div_element_interface_destroy( div_element: *mut lxb_html_div_element_t, ) -> *mut lxb_html_div_element_t;
        pub fn lxb_html_document_create() -> *mut lxb_html_document_t;
        pub fn lxb_html_document_destroy( document: *mut lxb_html_document_t, ) -> *mut lxb_html_document_t;
        pub fn lxb_html_document_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_document_t;
        pub fn lxb_html_document_interface_destroy( document: *mut lxb_html_document_t, ) -> *mut lxb_html_document_t;
        pub fn lxb_html_document_parse_chunk( document: *mut lxb_html_document_t, html: *const lxb_char_t, size: size_t, ) -> lxb_status_t;
        pub fn lxb_html_document_parse_chunk_begin( document: *mut lxb_html_document_t, ) -> lxb_status_t;
        pub fn lxb_html_document_parse_chunk_end( document: *mut lxb_html_document_t, ) -> lxb_status_t;
        pub fn lxb_html_document_parse_fragment( document: *mut lxb_html_document_t, element: *mut lxb_dom_element_t, html: *const lxb_char_t, size: size_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_document_parse_fragment_chunk( document: *mut lxb_html_document_t, html: *const lxb_char_t, size: size_t, ) -> lxb_status_t;
        pub fn lxb_html_document_parse_fragment_chunk_begin( document: *mut lxb_html_document_t, element: *mut lxb_dom_element_t, ) -> lxb_status_t;
        pub fn lxb_html_document_parse_fragment_chunk_end( document: *mut lxb_html_document_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_element_interface_destroy( element: *mut lxb_html_element_t, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_embed_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_embed_element_t;
        pub fn lxb_html_embed_element_interface_destroy( embed_element: *mut lxb_html_embed_element_t, ) -> *mut lxb_html_embed_element_t;
        pub fn lxb_html_encoding_destroy( em: *mut lxb_html_encoding_t, self_destroy: bool, ) -> *mut lxb_html_encoding_t;
        pub fn lxb_html_encoding_determine( em: *mut lxb_html_encoding_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> lxb_status_t;
        pub fn lxb_html_encoding_init(em: *mut lxb_html_encoding_t) -> lxb_status_t;
        pub fn lxb_html_field_set_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_field_set_element_t;
        pub fn lxb_html_field_set_element_interface_destroy( field_set_element: *mut lxb_html_field_set_element_t, ) -> *mut lxb_html_field_set_element_t;
        pub fn lxb_html_font_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_font_element_t;
        pub fn lxb_html_font_element_interface_destroy( font_element: *mut lxb_html_font_element_t, ) -> *mut lxb_html_font_element_t;
        pub fn lxb_html_form_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_form_element_t;
        pub fn lxb_html_form_element_interface_destroy( form_element: *mut lxb_html_form_element_t, ) -> *mut lxb_html_form_element_t;
        pub fn lxb_html_frame_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_frame_element_t;
        pub fn lxb_html_frame_element_interface_destroy( frame_element: *mut lxb_html_frame_element_t, ) -> *mut lxb_html_frame_element_t;
        pub fn lxb_html_frame_set_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_frame_set_element_t;
        pub fn lxb_html_frame_set_element_interface_destroy( frame_set_element: *mut lxb_html_frame_set_element_t, ) -> *mut lxb_html_frame_set_element_t;
        pub fn lxb_html_head_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_head_element_t;
        pub fn lxb_html_head_element_interface_destroy( head_element: *mut lxb_html_head_element_t, ) -> *mut lxb_html_head_element_t;
        pub fn lxb_html_heading_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_heading_element_t;
        pub fn lxb_html_heading_element_interface_destroy( heading_element: *mut lxb_html_heading_element_t, ) -> *mut lxb_html_heading_element_t;
        pub fn lxb_html_hr_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_hr_element_t;
        pub fn lxb_html_hr_element_interface_destroy( hr_element: *mut lxb_html_hr_element_t, ) -> *mut lxb_html_hr_element_t;
        pub fn lxb_html_html_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_html_element_t;
        pub fn lxb_html_html_element_interface_destroy( html_element: *mut lxb_html_html_element_t, ) -> *mut lxb_html_html_element_t;
        pub fn lxb_html_iframe_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_iframe_element_t;
        pub fn lxb_html_iframe_element_interface_destroy( iframe_element: *mut lxb_html_iframe_element_t, ) -> *mut lxb_html_iframe_element_t;
        pub fn lxb_html_image_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_image_element_t;
        pub fn lxb_html_image_element_interface_destroy( image_element: *mut lxb_html_image_element_t, ) -> *mut lxb_html_image_element_t;
        pub fn lxb_html_input_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_input_element_t;
        pub fn lxb_html_input_element_interface_destroy( input_element: *mut lxb_html_input_element_t, ) -> *mut lxb_html_input_element_t;
        pub fn lxb_html_interface_clone( document: *mut lxb_dom_document_t, intrfc: *const c_void, ) -> *mut c_void;
        pub fn lxb_html_interface_create( document: *mut lxb_html_document_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, ) -> *mut c_void;
        pub fn lxb_html_interface_destroy( intrfc: *mut c_void, ) -> *mut c_void;
        pub fn lxb_html_label_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_label_element_t;
        pub fn lxb_html_label_element_interface_destroy( label_element: *mut lxb_html_label_element_t, ) -> *mut lxb_html_label_element_t;
        pub fn lxb_html_legend_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_legend_element_t;
        pub fn lxb_html_legend_element_interface_destroy( legend_element: *mut lxb_html_legend_element_t, ) -> *mut lxb_html_legend_element_t;
        pub fn lxb_html_li_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_li_element_t;
        pub fn lxb_html_li_element_interface_destroy( li_element: *mut lxb_html_li_element_t, ) -> *mut lxb_html_li_element_t;
        pub fn lxb_html_link_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_link_element_t;
        pub fn lxb_html_link_element_interface_destroy( link_element: *mut lxb_html_link_element_t, ) -> *mut lxb_html_link_element_t;
        pub fn lxb_html_map_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_map_element_t;
        pub fn lxb_html_map_element_interface_destroy( map_element: *mut lxb_html_map_element_t, ) -> *mut lxb_html_map_element_t;
        pub fn lxb_html_marquee_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_marquee_element_t;
        pub fn lxb_html_marquee_element_interface_destroy( marquee_element: *mut lxb_html_marquee_element_t, ) -> *mut lxb_html_marquee_element_t;
        pub fn lxb_html_menu_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_menu_element_t;
        pub fn lxb_html_menu_element_interface_destroy( menu_element: *mut lxb_html_menu_element_t, ) -> *mut lxb_html_menu_element_t;
        pub fn lxb_html_meta_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_meta_element_t;
        pub fn lxb_html_meta_element_interface_destroy( meta_element: *mut lxb_html_meta_element_t, ) -> *mut lxb_html_meta_element_t;
        pub fn lxb_html_meter_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_meter_element_t;
        pub fn lxb_html_meter_element_interface_destroy( meter_element: *mut lxb_html_meter_element_t, ) -> *mut lxb_html_meter_element_t;
        pub fn lxb_html_mod_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_mod_element_t;
        pub fn lxb_html_mod_element_interface_destroy( mod_element: *mut lxb_html_mod_element_t, ) -> *mut lxb_html_mod_element_t;
        pub fn lxb_html_o_list_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_o_list_element_t;
        pub fn lxb_html_o_list_element_interface_destroy( o_list_element: *mut lxb_html_o_list_element_t, ) -> *mut lxb_html_o_list_element_t;
        pub fn lxb_html_object_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_object_element_t;
        pub fn lxb_html_object_element_interface_destroy( object_element: *mut lxb_html_object_element_t, ) -> *mut lxb_html_object_element_t;
        pub fn lxb_html_opt_group_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_opt_group_element_t;
        pub fn lxb_html_opt_group_element_interface_destroy( opt_group_element: *mut lxb_html_opt_group_element_t, ) -> *mut lxb_html_opt_group_element_t;
        pub fn lxb_html_option_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_option_element_t;
        pub fn lxb_html_option_element_interface_destroy( option_element: *mut lxb_html_option_element_t, ) -> *mut lxb_html_option_element_t;
        pub fn lxb_html_option_maybe_clone_to_selectedcontent( option: *mut lxb_html_option_element_t, ) -> lxb_dom_exception_code_t;
        pub fn lxb_html_output_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_output_element_t;
        pub fn lxb_html_output_element_interface_destroy( output_element: *mut lxb_html_output_element_t, ) -> *mut lxb_html_output_element_t;
        pub fn lxb_html_paragraph_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_paragraph_element_t;
        pub fn lxb_html_paragraph_element_interface_destroy( paragraph_element: *mut lxb_html_paragraph_element_t, ) -> *mut lxb_html_paragraph_element_t;
        pub fn lxb_html_param_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_param_element_t;
        pub fn lxb_html_param_element_interface_destroy( param_element: *mut lxb_html_param_element_t, ) -> *mut lxb_html_param_element_t;
        pub fn lxb_html_parse_chunk_end(parser: *mut lxb_html_parser_t) -> lxb_status_t;
        pub fn lxb_html_parse_chunk_prepare( parser: *mut lxb_html_parser_t, document: *mut lxb_html_document_t, ) -> lxb_status_t;
        pub fn lxb_html_parse_chunk_process( parser: *mut lxb_html_parser_t, html: *const lxb_char_t, size: size_t, ) -> lxb_status_t;
        pub fn lxb_html_parse_fragment_chunk_begin( parser: *mut lxb_html_parser_t, document: *mut lxb_html_document_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, ) -> lxb_status_t;
        pub fn lxb_html_parse_fragment_chunk_end( parser: *mut lxb_html_parser_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_parse_fragment_chunk_process( parser: *mut lxb_html_parser_t, html: *const lxb_char_t, size: size_t, ) -> lxb_status_t;
        pub fn lxb_html_parser_clean(parser: *mut lxb_html_parser_t);
        pub fn lxb_html_parser_create() -> *mut lxb_html_parser_t;
        pub fn lxb_html_parser_destroy(parser: *mut lxb_html_parser_t) -> *mut lxb_html_parser_t;
        pub fn lxb_html_parser_init(parser: *mut lxb_html_parser_t) -> lxb_status_t;
        pub fn lxb_html_parser_unref(parser: *mut lxb_html_parser_t) -> *mut lxb_html_parser_t;
        pub fn lxb_html_picture_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_picture_element_t;
        pub fn lxb_html_picture_element_interface_destroy( picture_element: *mut lxb_html_picture_element_t, ) -> *mut lxb_html_picture_element_t;
        pub fn lxb_html_pre_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_pre_element_t;
        pub fn lxb_html_pre_element_interface_destroy( pre_element: *mut lxb_html_pre_element_t, ) -> *mut lxb_html_pre_element_t;
        pub fn lxb_html_progress_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_progress_element_t;
        pub fn lxb_html_progress_element_interface_destroy( progress_element: *mut lxb_html_progress_element_t, ) -> *mut lxb_html_progress_element_t;
        pub fn lxb_html_quote_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_quote_element_t;
        pub fn lxb_html_quote_element_interface_destroy( quote_element: *mut lxb_html_quote_element_t, ) -> *mut lxb_html_quote_element_t;
        pub fn lxb_html_script_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_script_element_t;
        pub fn lxb_html_script_element_interface_destroy( script_element: *mut lxb_html_script_element_t, ) -> *mut lxb_html_script_element_t;
        pub fn lxb_html_search_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_search_element_t;
        pub fn lxb_html_search_element_interface_destroy( search_element: *mut lxb_html_search_element_t, ) -> *mut lxb_html_search_element_t;
        pub fn lxb_html_select_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_select_element_t;
        pub fn lxb_html_select_element_interface_destroy( select_element: *mut lxb_html_select_element_t, ) -> *mut lxb_html_select_element_t;
        pub fn lxb_html_select_get_enabled_selectedcontent( el: *mut lxb_html_select_element_t, ) -> *mut lxb_html_selectedcontent_element_t;
        pub fn lxb_html_selectedcontent_clone_option( sc: *mut lxb_html_selectedcontent_element_t, option: *mut lxb_html_option_element_t, ) -> lxb_dom_exception_code_t;
        pub fn lxb_html_selectedcontent_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_selectedcontent_element_t;
        pub fn lxb_html_selectedcontent_element_interface_destroy( selectedcontent_element: *mut lxb_html_selectedcontent_element_t, ) -> *mut lxb_html_selectedcontent_element_t;
        pub fn lxb_html_slot_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_slot_element_t;
        pub fn lxb_html_slot_element_interface_destroy( slot_element: *mut lxb_html_slot_element_t, ) -> *mut lxb_html_slot_element_t;
        pub fn lxb_html_source_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_source_element_t;
        pub fn lxb_html_source_element_interface_destroy( source_element: *mut lxb_html_source_element_t, ) -> *mut lxb_html_source_element_t;
        pub fn lxb_html_span_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_span_element_t;
        pub fn lxb_html_span_element_interface_destroy( span_element: *mut lxb_html_span_element_t, ) -> *mut lxb_html_span_element_t;
        pub fn lxb_html_style_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_style_element_t;
        pub fn lxb_html_style_element_interface_destroy( style_element: *mut lxb_html_style_element_t, ) -> *mut lxb_html_style_element_t;
        pub fn lxb_html_table_caption_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_caption_element_t;
        pub fn lxb_html_table_caption_element_interface_destroy( table_caption_element: *mut lxb_html_table_caption_element_t, ) -> *mut lxb_html_table_caption_element_t;
        pub fn lxb_html_table_cell_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_cell_element_t;
        pub fn lxb_html_table_cell_element_interface_destroy( table_cell_element: *mut lxb_html_table_cell_element_t, ) -> *mut lxb_html_table_cell_element_t;
        pub fn lxb_html_table_col_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_col_element_t;
        pub fn lxb_html_table_col_element_interface_destroy( table_col_element: *mut lxb_html_table_col_element_t, ) -> *mut lxb_html_table_col_element_t;
        pub fn lxb_html_table_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_element_t;
        pub fn lxb_html_table_element_interface_destroy( table_element: *mut lxb_html_table_element_t, ) -> *mut lxb_html_table_element_t;
        pub fn lxb_html_table_row_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_row_element_t;
        pub fn lxb_html_table_row_element_interface_destroy( table_row_element: *mut lxb_html_table_row_element_t, ) -> *mut lxb_html_table_row_element_t;
        pub fn lxb_html_table_section_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_table_section_element_t;
        pub fn lxb_html_table_section_element_interface_destroy( table_section_element: *mut lxb_html_table_section_element_t, ) -> *mut lxb_html_table_section_element_t;
        pub fn lxb_html_tag_fixname_svg(tag_id: lxb_tag_id_t) -> *const lxb_html_tag_fixname_t;
        pub fn lxb_html_tag_is_category( tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, cat: lxb_html_tag_category_t, ) -> bool;
        pub fn lxb_html_template_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_template_element_t;
        pub fn lxb_html_template_element_interface_destroy( template_element: *mut lxb_html_template_element_t, ) -> *mut lxb_html_template_element_t;
        pub fn lxb_html_text_area_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_text_area_element_t;
        pub fn lxb_html_text_area_element_interface_destroy( text_area_element: *mut lxb_html_text_area_element_t, ) -> *mut lxb_html_text_area_element_t;
        pub fn lxb_html_time_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_time_element_t;
        pub fn lxb_html_time_element_interface_destroy( time_element: *mut lxb_html_time_element_t, ) -> *mut lxb_html_time_element_t;
        pub fn lxb_html_title_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_title_element_t;
        pub fn lxb_html_title_element_interface_destroy( title_element: *mut lxb_html_title_element_t, ) -> *mut lxb_html_title_element_t;
        pub fn lxb_html_token_attr_append( token: *mut lxb_html_token_t, dobj: *mut lexbor_dobject_t, ) -> *mut lxb_html_token_attr_t;
        pub fn lxb_html_token_data_skip_one_newline_begin( token: *mut lxb_html_token_t, ) -> lxb_status_t;
        pub fn lxb_html_token_data_skip_ws_begin(token: *mut lxb_html_token_t) -> lxb_status_t;
        pub fn lxb_html_token_data_split_ws_begin( token: *mut lxb_html_token_t, ws_token: *mut lxb_html_token_t, ) -> lxb_status_t;
        pub fn lxb_html_token_doctype_parse( token: *mut lxb_html_token_t, doc_type: *mut lxb_dom_document_type_t, ) -> lxb_status_t;
        pub fn lxb_html_token_make_text( token: *mut lxb_html_token_t, str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, ) -> lxb_status_t;
        pub fn lxb_html_token_make_text_drop_null( token: *mut lxb_html_token_t, str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, ) -> lxb_status_t;
        pub fn lxb_html_token_make_text_replace_null( token: *mut lxb_html_token_t, str: *mut lexbor_str_t, mraw: *mut lexbor_mraw_t, ) -> lxb_status_t;
        pub fn lxb_html_tokenizer_attr_last_duplicate(tkz: *mut lxb_html_tokenizer_t);
        pub fn lxb_html_tokenizer_begin(tkz: *mut lxb_html_tokenizer_t) -> lxb_status_t;
        pub fn lxb_html_tokenizer_chunk( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, size: size_t, ) -> lxb_status_t;
        pub fn lxb_html_tokenizer_clean(tkz: *mut lxb_html_tokenizer_t);
        pub fn lxb_html_tokenizer_create() -> *mut lxb_html_tokenizer_t;
        pub fn lxb_html_tokenizer_current_namespace( tkz: *mut lxb_html_tokenizer_t, ) -> lxb_ns_id_t;
        pub fn lxb_html_tokenizer_destroy( tkz: *mut lxb_html_tokenizer_t, ) -> *mut lxb_html_tokenizer_t;
        pub fn lxb_html_tokenizer_end(tkz: *mut lxb_html_tokenizer_t) -> lxb_status_t;
        pub fn lxb_html_tokenizer_error_add( parse_errors: *mut lexbor_array_obj_t, pos: *const lxb_char_t, id: lxb_html_tokenizer_error_id_t, ) -> *mut lxb_html_tokenizer_error_t;
        pub fn lxb_html_tokenizer_init(tkz: *mut lxb_html_tokenizer_t) -> lxb_status_t;
        pub fn lxb_html_tokenizer_ref( tkz: *mut lxb_html_tokenizer_t, ) -> *mut lxb_html_tokenizer_t;
        pub fn lxb_html_tokenizer_set_state_by_tag( tkz: *mut lxb_html_tokenizer_t, scripting: bool, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, );
        pub fn lxb_html_tokenizer_state_data_before( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> *const lxb_char_t;
        pub fn lxb_html_tokenizer_state_plaintext_before( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> *const lxb_char_t;
        pub fn lxb_html_tokenizer_state_rawtext_before( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> *const lxb_char_t;
        pub fn lxb_html_tokenizer_state_rcdata_before( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> *const lxb_char_t;
        pub fn lxb_html_tokenizer_state_script_data_before( tkz: *mut lxb_html_tokenizer_t, data: *const lxb_char_t, end: *const lxb_char_t, ) -> *const lxb_char_t;
        pub fn lxb_html_tokenizer_unref( tkz: *mut lxb_html_tokenizer_t, ) -> *mut lxb_html_tokenizer_t;
        pub fn lxb_html_tokenizer_validate_close_tag(tkz: *mut lxb_html_tokenizer_t);
        pub fn lxb_html_track_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_track_element_t;
        pub fn lxb_html_track_element_interface_destroy( track_element: *mut lxb_html_track_element_t, ) -> *mut lxb_html_track_element_t;
        pub fn lxb_html_tree_active_formatting_between_last_marker( tree: *mut lxb_html_tree_t, tag_idx: lxb_tag_id_t, return_idx: *mut size_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_active_formatting_find_by_node_reverse( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, return_pos: *mut size_t, ) -> bool;
        pub fn lxb_html_tree_active_formatting_marker() -> *mut lxb_html_element_t;
        pub fn lxb_html_tree_active_formatting_push_with_check_dupl( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_html_tree_active_formatting_reconstruct_elements( tree: *mut lxb_html_tree_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_active_formatting_remove_by_node( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_html_tree_active_formatting_up_to_last_marker(tree: *mut lxb_html_tree_t);
        pub fn lxb_html_tree_adjust_attributes_mathml( tree: *mut lxb_html_tree_t, attr: *mut lxb_dom_attr_t, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_html_tree_adjust_attributes_svg( tree: *mut lxb_html_tree_t, attr: *mut lxb_dom_attr_t, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_html_tree_adoption_agency_algorithm( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, status: *mut lxb_status_t, ) -> bool;
        pub fn lxb_html_tree_append_attributes( tree: *mut lxb_html_tree_t, element: *mut lxb_dom_element_t, token: *mut lxb_html_token_t, ns: lxb_ns_id_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_appropriate_place_inserting_node( tree: *mut lxb_html_tree_t, override_target: *mut lxb_dom_node_t, ipos: *mut lxb_html_tree_insertion_position_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_check_scope_element(tree: *mut lxb_html_tree_t) -> bool;
        pub fn lxb_html_tree_clean(tree: *mut lxb_html_tree_t);
        pub fn lxb_html_tree_close_p_element( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, );
        pub fn lxb_html_tree_create() -> *mut lxb_html_tree_t;
        pub fn lxb_html_tree_create_document_type_from_token( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> *mut lxb_dom_document_type_t;
        pub fn lxb_html_tree_create_element_for_token( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ns: lxb_ns_id_t, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_tree_destroy(tree: *mut lxb_html_tree_t) -> *mut lxb_html_tree_t;
        pub fn lxb_html_tree_element_in_scope( tree: *mut lxb_html_tree_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, ct: lxb_html_tag_category_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_element_in_scope_by_node( tree: *mut lxb_html_tree_t, by_node: *mut lxb_dom_node_t, ct: lxb_html_tag_category_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_element_in_scope_h123456( tree: *mut lxb_html_tree_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_element_in_scope_option_optgroup( tree: *mut lxb_html_tree_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_element_in_scope_tbody_thead_tfoot( tree: *mut lxb_html_tree_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_element_in_scope_td_th( tree: *mut lxb_html_tree_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_generate_all_implied_end_tags_thoroughly( tree: *mut lxb_html_tree_t, ex_tag: lxb_tag_id_t, ex_ns: lxb_ns_id_t, );
        pub fn lxb_html_tree_generate_implied_end_tags( tree: *mut lxb_html_tree_t, ex_tag: lxb_tag_id_t, ex_ns: lxb_ns_id_t, );
        pub fn lxb_html_tree_generic_rawtext_parsing( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_tree_generic_rcdata_parsing( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_tree_html_integration_point(node: *mut lxb_dom_node_t) -> bool;
        pub fn lxb_html_tree_init( tree: *mut lxb_html_tree_t, tkz: *mut lxb_html_tokenizer_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_insert_character( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ret_node: *mut *mut lxb_dom_node_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_insert_character_for_data( tree: *mut lxb_html_tree_t, str: *mut lexbor_str_t, ret_node: *mut *mut lxb_dom_node_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_insert_comment( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, pos: *mut lxb_dom_node_t, ) -> *mut lxb_dom_comment_t;
        pub fn lxb_html_tree_insert_foreign_element( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ns: lxb_ns_id_t, only_add_stack: bool, ) -> *mut lxb_html_element_t;
        pub fn lxb_html_tree_insertion_mode_after_after_body( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_after_after_frameset( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_after_body( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_after_frameset( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_after_head( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_before_head( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_before_html( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_foreign_content( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_body( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_body_text_append( tree: *mut lxb_html_tree_t, str: *mut lexbor_str_t, ) -> lxb_status_t;
        pub fn lxb_html_tree_insertion_mode_in_caption( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_cell( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_column_group( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_frameset( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_head( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_head_noscript( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_row( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_table( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_table_body( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_table_text( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_in_template( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_initial( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_insertion_mode_text( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, ) -> bool;
        pub fn lxb_html_tree_node_delete_deep( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_html_tree_open_elements_find( tree: *mut lxb_html_tree_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, return_index: *mut size_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_open_elements_find_by_node( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, return_pos: *mut size_t, ) -> bool;
        pub fn lxb_html_tree_open_elements_find_by_node_reverse( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, return_pos: *mut size_t, ) -> bool;
        pub fn lxb_html_tree_open_elements_find_reverse( tree: *mut lxb_html_tree_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, return_index: *mut size_t, ) -> *mut lxb_dom_node_t;
        pub fn lxb_html_tree_open_elements_pop_until_h123456(tree: *mut lxb_html_tree_t);
        pub fn lxb_html_tree_open_elements_pop_until_node( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, exclude: bool, );
        pub fn lxb_html_tree_open_elements_pop_until_tag_id( tree: *mut lxb_html_tree_t, tag_id: lxb_tag_id_t, ns: lxb_ns_id_t, exclude: bool, );
        pub fn lxb_html_tree_open_elements_pop_until_td_th(tree: *mut lxb_html_tree_t);
        pub fn lxb_html_tree_open_elements_remove_by_node( tree: *mut lxb_html_tree_t, node: *mut lxb_dom_node_t, );
        pub fn lxb_html_tree_parse_error( tree: *mut lxb_html_tree_t, token: *mut lxb_html_token_t, id: lxb_html_tree_error_id_t, );
        pub fn lxb_html_tree_process_abort(tree: *mut lxb_html_tree_t) -> bool;
        pub fn lxb_html_tree_reset_insertion_mode_appropriately(tree: *mut lxb_html_tree_t);
        pub fn lxb_html_tree_stop_parsing(tree: *mut lxb_html_tree_t) -> lxb_status_t;
        pub fn lxb_html_tree_unref(tree: *mut lxb_html_tree_t) -> *mut lxb_html_tree_t;
        pub fn lxb_html_u_list_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_u_list_element_t;
        pub fn lxb_html_u_list_element_interface_destroy( u_list_element: *mut lxb_html_u_list_element_t, ) -> *mut lxb_html_u_list_element_t;
        pub fn lxb_html_unknown_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_unknown_element_t;
        pub fn lxb_html_unknown_element_interface_destroy( unknown_element: *mut lxb_html_unknown_element_t, ) -> *mut lxb_html_unknown_element_t;
        pub fn lxb_html_video_element_interface_create( document: *mut lxb_html_document_t, ) -> *mut lxb_html_video_element_t;
        pub fn lxb_html_video_element_interface_destroy( video_element: *mut lxb_html_video_element_t, ) -> *mut lxb_html_video_element_t;
        pub fn lxb_ns_prefix_append( hash: *mut lexbor_hash_t, prefix: *const lxb_char_t, length: size_t, ) -> *const lxb_ns_prefix_data_t;
        pub fn lxb_selectors_destroy(selectors: *mut lxb_selectors_t);
        pub fn lxb_selectors_find( selectors: *mut lxb_selectors_t, root: *const xmlNode, list: *const lxb_css_selector_list_t, cb: lxb_selectors_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_selectors_init(selectors: *mut lxb_selectors_t) -> lxb_status_t;
        pub fn lxb_selectors_match_node( selectors: *mut lxb_selectors_t, node: *const xmlNode, list: *const lxb_css_selector_list_t, cb: lxb_selectors_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_tag_append_lower( hash: *mut lexbor_hash_t, name: *const lxb_char_t, length: size_t, ) -> *const lxb_tag_data_t;
        pub fn lxb_unicode_idna_clean(idna: *mut lxb_unicode_idna_t);
        pub fn lxb_unicode_idna_create() -> *mut lxb_unicode_idna_t;
        pub fn lxb_unicode_idna_destroy( idna: *mut lxb_unicode_idna_t, self_destroy: bool, ) -> *mut lxb_unicode_idna_t;
        pub fn lxb_unicode_idna_entry_by_cp( cp: lxb_codepoint_t, ) -> *const lxb_unicode_idna_entry_t;
        pub fn lxb_unicode_idna_init(idna: *mut lxb_unicode_idna_t) -> lxb_status_t;
        pub fn lxb_unicode_idna_map( entry: *const lxb_unicode_idna_entry_t, out_length: *mut size_t, ) -> *const lxb_codepoint_t;
        pub fn lxb_unicode_idna_to_ascii( idna: *mut lxb_unicode_idna_t, data: *const lxb_char_t, length: size_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, flags: lxb_unicode_idna_flag_t, ) -> lxb_status_t;
        pub fn lxb_unicode_idna_to_unicode( idna: *mut lxb_unicode_idna_t, data: *const lxb_char_t, length: size_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, flags: lxb_unicode_idna_flag_t, ) -> lxb_status_t;
        pub fn lxb_unicode_idna_type(cp: lxb_codepoint_t) -> lxb_unicode_idna_type_t;
        pub fn lxb_unicode_normalize_cp( uc: *mut lxb_unicode_normalizer_t, cps: *const lxb_codepoint_t, length: size_t, cb: lexbor_serialize_cb_cp_f, ctx: *mut c_void, is_last: bool, ) -> lxb_status_t;
        pub fn lxb_unicode_normalizer_clean(uc: *mut lxb_unicode_normalizer_t);
        pub fn lxb_unicode_normalizer_destroy( uc: *mut lxb_unicode_normalizer_t, self_destroy: bool, ) -> *mut lxb_unicode_normalizer_t;
        pub fn lxb_unicode_normalizer_init( uc: *mut lxb_unicode_normalizer_t, form: lxb_unicode_form_t, ) -> lxb_status_t;
        pub fn lxb_unicode_quick_check_cp( uc: *mut lxb_unicode_normalizer_t, cps: *const lxb_codepoint_t, length: size_t, is_last: bool, ) -> bool;
        pub fn lxb_url_api_hash_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, hash: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_hostname_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, hostname: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_password_set( url: *mut lxb_url_t, password: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_pathname_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, pathname: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_port_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, port: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_protocol_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, protocol: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_search_set( url: *mut lxb_url_t, parser: *mut lxb_url_parser_t, search: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_api_username_set( url: *mut lxb_url_t, username: *const lxb_char_t, length: size_t, ) -> lxb_status_t;
        pub fn lxb_url_clone(mraw: *mut lexbor_mraw_t, url: *const lxb_url_t) -> *mut lxb_url_t;
        pub fn lxb_url_destroy(url: *mut lxb_url_t) -> *mut lxb_url_t;
        pub fn lxb_url_parse( parser: *mut lxb_url_parser_t, base_url: *const lxb_url_t, data: *const lxb_char_t, length: size_t, ) -> *mut lxb_url_t;
        pub fn lxb_url_parser_clean(parser: *mut lxb_url_parser_t);
        pub fn lxb_url_parser_destroy( parser: *mut lxb_url_parser_t, destroy_self: bool, ) -> *mut lxb_url_parser_t;
        pub fn lxb_url_parser_init(parser: *mut lxb_url_parser_t, mraw: *mut lexbor_mraw_t) -> lxb_status_t;
        pub fn lxb_url_serialize( url: *const lxb_url_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, exclude_fragment: bool, ) -> lxb_status_t;
        pub fn lxb_url_serialize_host_unicode( idna: *mut lxb_unicode_idna_t, host: *const lxb_url_host_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, ) -> lxb_status_t;
        pub fn lxb_url_serialize_idna( idna: *mut lxb_unicode_idna_t, url: *const lxb_url_t, cb: lexbor_serialize_cb_f, ctx: *mut c_void, exclude_fragment: bool, ) -> lxb_status_t;
    }
}
