#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct lxb_dom_document_css {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_form_element {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_body_element {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_html_head_element {
    pub _unused: [u8; 0],
}
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_array_create() -> *mut lexbor_array_t;
    fn lexbor_array_init(array: *mut lexbor_array_t, size: size_t) -> lxb_status_t;
    fn lexbor_array_clean(array: *mut lexbor_array_t);
    fn lexbor_array_destroy(
        array: *mut lexbor_array_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_t;
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_pop(array: *mut lexbor_array_t) -> *mut ::core::ffi::c_void;
    fn lexbor_array_insert(
        array: *mut lexbor_array_t,
        idx: size_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_delete(array: *mut lexbor_array_t, begin: size_t, length: size_t);
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_data_casecmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
    fn lexbor_str_data_cmp(first: *const lxb_char_t, sec: *const lxb_char_t) -> bool;
    fn lxb_dom_node_insert_child_wo_events(
        to: *mut lxb_dom_node_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_dom_node_insert_before_wo_events(
        to: *mut lxb_dom_node_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_dom_node_remove_wo_events(node: *mut lxb_dom_node_t);
    fn lxb_dom_node_remove(node: *mut lxb_dom_node_t);
    fn lxb_ns_prefix_append(
        hash: *mut lexbor_hash_t,
        prefix: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_prefix_data_t;
    fn lxb_dom_attr_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_dom_attr_set_value_wo_copy(
        attr: *mut lxb_dom_attr_t,
        value: *mut lxb_char_t,
        value_len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_attr_clone_name_value(
        attr_from: *mut lxb_dom_attr_t,
        attr_to: *mut lxb_dom_attr_t,
    ) -> lxb_status_t;
    fn lxb_dom_attr_data_by_id(
        hash: *mut lexbor_hash_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_document_type_interface_destroy(
        document_type: *mut lxb_dom_document_type_t,
    ) -> *mut lxb_dom_document_type_t;
    fn lexbor_array_obj_create() -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lxb_html_token_make_text(
        token: *mut lxb_html_token_t,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
    ) -> lxb_status_t;
    fn lxb_html_token_doctype_parse(
        token: *mut lxb_html_token_t,
        doc_type: *mut lxb_dom_document_type_t,
    ) -> lxb_status_t;
    fn lxb_html_tokenizer_ref(
        tkz: *mut lxb_html_tokenizer_t,
    ) -> *mut lxb_html_tokenizer_t;
    fn lxb_html_tokenizer_unref(
        tkz: *mut lxb_html_tokenizer_t,
    ) -> *mut lxb_html_tokenizer_t;
    fn lxb_html_interface_create(
        document: *mut lxb_html_document_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_html_interface_destroy(
        intrfc: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_html_tag_is_category(
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        cat: lxb_html_tag_category_t,
    ) -> bool;
    fn lxb_html_tree_error_add(
        parse_errors: *mut lexbor_array_obj_t,
        token: *mut lxb_html_token_t,
        id: lxb_html_tree_error_id_t,
    ) -> *mut lxb_html_tree_error_t;
    fn lxb_html_tree_insertion_mode_initial(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_before_head(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_head(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_after_head(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_body(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_text(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_table(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_caption(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_column_group(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_table_body(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_row(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_cell(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_in_frameset(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_insertion_mode_foreign_content(
        tree: *mut lxb_html_tree_t,
        token: *mut lxb_html_token_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_remove_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_tree_open_elements_pop_until_tag_id(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        exclude: bool,
    );
    fn lxb_html_tree_open_elements_pop_until_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        exclude: bool,
    );
    fn lxb_html_tree_open_elements_find_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        return_pos: *mut size_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_find_by_node_reverse(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        return_pos: *mut size_t,
    ) -> bool;
    fn lxb_html_tree_open_elements_find_reverse(
        tree: *mut lxb_html_tree_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
        return_index: *mut size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_tree_active_formatting_marker() -> *mut lxb_html_element_t;
    fn lxb_html_tree_active_formatting_remove_by_node(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
    );
    fn lxb_html_tree_active_formatting_find_by_node_reverse(
        tree: *mut lxb_html_tree_t,
        node: *mut lxb_dom_node_t,
        return_pos: *mut size_t,
    ) -> bool;
    fn lxb_dom_element_attr_append(
        element: *mut lxb_dom_element_t,
        attr: *mut lxb_dom_attr_t,
    ) -> lxb_status_t;
    fn lxb_dom_element_attr_by_local_name_data(
        element: *mut lxb_dom_element_t,
        data: *const lxb_dom_attr_data_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_dom_element_attr_is_exist(
        element: *mut lxb_dom_element_t,
        qualified_name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_html_tokenizer_state_rawtext_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_html_tokenizer_state_rcdata_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_dom_attr_local_name_append(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_data_t;
    fn lxb_dom_attr_qualified_name_append(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_data_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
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
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed_0,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
pub type lexbor_hash_t = lexbor_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash {
    pub entries: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub table: *mut *mut lexbor_hash_entry_t,
    pub table_size: size_t,
    pub struct_size: size_t,
}
pub type lxb_tag_id_t = uintptr_t;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_1 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_1 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_1 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_1 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_1 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_1 = 193;
pub const LXB_TAG_U: C2RustUnnamed_1 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_1 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_1 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_1 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_1 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_1 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_1 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_1 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_1 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_1 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_1 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_1 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_1 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_1 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_1 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_1 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_1 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_1 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_1 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_1 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_1 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_1 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_1 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_1 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_1 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_1 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_1 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_1 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_1 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_1 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_1 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_1 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_1 = 160;
pub const LXB_TAG_S: C2RustUnnamed_1 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_1 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_1 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_1 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_1 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_1 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_1 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_1 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_1 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_1 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_1 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_1 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_1 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_1 = 146;
pub const LXB_TAG_P: C2RustUnnamed_1 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_1 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_1 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_1 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_1 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_1 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_1 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_1 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_1 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_1 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_1 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_1 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_1 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_1 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_1 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_1 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_1 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_1 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_1 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_1 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_1 = 125;
pub const LXB_TAG_META: C2RustUnnamed_1 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_1 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_1 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_1 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_1 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_1 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_1 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_1 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_1 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_1 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_1 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_1 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_1 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_1 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_1 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_1 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_1 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_1 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_1 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_1 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_1 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_1 = 103;
pub const LXB_TAG_I: C2RustUnnamed_1 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_1 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_1 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_1 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_1 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_1 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_1 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_1 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_1 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_1 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_1 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_1 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_1 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_1 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_1 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_1 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_1 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_1 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_1 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_1 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_1 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_1 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_1 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_1 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_1 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_1 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_1 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_1 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_1 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_1 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_1 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_1 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_1 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_1 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_1 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_1 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_1 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_1 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_1 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_1 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_1 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_1 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_1 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_1 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_1 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_1 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_1 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_1 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_1 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_1 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_1 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_1 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_1 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_1 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_1 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_1 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_1 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_1 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_1 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_1 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_1 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_1 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_1 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_1 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_1 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_1 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_1 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_1 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_1 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_1 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_1 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_1 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_1 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_1 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_1 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_1 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_1 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_1 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_1 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_1 = 23;
pub const LXB_TAG_B: C2RustUnnamed_1 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_1 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_1 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_1 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_1 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_1 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_1 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_1 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_1 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_1 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_1 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_1 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_1 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_1 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_1 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_1 = 7;
pub const LXB_TAG_A: C2RustUnnamed_1 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_1 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_1 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_1 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_1 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_1 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_1 = 0;
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_ns_prefix_id_t = uintptr_t;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_2 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_2 = 7;
pub const LXB_NS_XML: C2RustUnnamed_2 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_2 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_2 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_2 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_2 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_2 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_2 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node {
    pub event_target: lxb_dom_event_target_t,
    pub local_name: uintptr_t,
    pub prefix: uintptr_t,
    pub ns: uintptr_t,
    pub owner_document: *mut lxb_dom_document_t,
    pub next: *mut lxb_dom_node_t,
    pub prev: *mut lxb_dom_node_t,
    pub parent: *mut lxb_dom_node_t,
    pub first_child: *mut lxb_dom_node_t,
    pub last_child: *mut lxb_dom_node_t,
    pub user: *mut ::core::ffi::c_void,
    pub type_0: lxb_dom_node_type_t,
    pub line: size_t,
}
pub type lxb_dom_node_type_t = ::core::ffi::c_uint;
pub const LXB_DOM_NODE_TYPE_LAST_ENTRY: lxb_dom_node_type_t = 15;
pub const LXB_DOM_NODE_TYPE_SHADOW_ROOT: lxb_dom_node_type_t = 14;
pub const LXB_DOM_NODE_TYPE_CHARACTER_DATA: lxb_dom_node_type_t = 13;
pub const LXB_DOM_NODE_TYPE_NOTATION: lxb_dom_node_type_t = 12;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT: lxb_dom_node_type_t = 11;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_TYPE: lxb_dom_node_type_t = 10;
pub const LXB_DOM_NODE_TYPE_DOCUMENT: lxb_dom_node_type_t = 9;
pub const LXB_DOM_NODE_TYPE_COMMENT: lxb_dom_node_type_t = 8;
pub const LXB_DOM_NODE_TYPE_PROCESSING_INSTRUCTION: lxb_dom_node_type_t = 7;
pub const LXB_DOM_NODE_TYPE_ENTITY: lxb_dom_node_type_t = 6;
pub const LXB_DOM_NODE_TYPE_ENTITY_REFERENCE: lxb_dom_node_type_t = 5;
pub const LXB_DOM_NODE_TYPE_CDATA_SECTION: lxb_dom_node_type_t = 4;
pub const LXB_DOM_NODE_TYPE_TEXT: lxb_dom_node_type_t = 3;
pub const LXB_DOM_NODE_TYPE_ATTRIBUTE: lxb_dom_node_type_t = 2;
pub const LXB_DOM_NODE_TYPE_ELEMENT: lxb_dom_node_type_t = 1;
pub const LXB_DOM_NODE_TYPE_UNDEF: lxb_dom_node_type_t = 0;
pub type lxb_dom_node_t = lxb_dom_node;
pub type lxb_dom_document_t = lxb_dom_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document {
    pub node: lxb_dom_node_t,
    pub compat_mode: lxb_dom_document_cmode_t,
    pub type_0: lxb_dom_document_dtype_t,
    pub doctype: *mut lxb_dom_document_type_t,
    pub element: *mut lxb_dom_element_t,
    pub create_interface: lxb_dom_interface_create_f,
    pub clone_interface: lxb_dom_interface_clone_f,
    pub destroy_interface: lxb_dom_interface_destroy_f,
    pub node_cb: *const lxb_dom_document_node_cb_t,
    pub mraw: *mut lexbor_mraw_t,
    pub text: *mut lexbor_mraw_t,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub prefix: *mut lexbor_hash_t,
    pub ns: *mut lexbor_hash_t,
    pub parser: *mut ::core::ffi::c_void,
    pub user: *mut ::core::ffi::c_void,
    pub css: *mut lxb_dom_document_css_t,
    pub tags_inherited: bool,
    pub ns_inherited: bool,
    pub scripting: bool,
}
pub type lxb_dom_document_css_t = lxb_dom_document_css;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_node_cb_t {
    pub insert: lxb_dom_node_cb_insert_f,
    pub remove: lxb_dom_node_cb_remove_f,
    pub destroy: lxb_dom_node_cb_destroy_f,
    pub set_value: lxb_dom_node_cb_set_value_f,
}
pub type lxb_dom_node_cb_set_value_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t, *const lxb_char_t, size_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_destroy_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_remove_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_node_cb_insert_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_dom_interface_destroy_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_t = ();
pub type lxb_dom_interface_clone_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_interface_create_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_document_t,
        lxb_tag_id_t,
        lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lxb_dom_element_t = lxb_dom_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_element {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub is_value: *mut lexbor_str_t,
    pub first_attr: *mut lxb_dom_attr_t,
    pub last_attr: *mut lxb_dom_attr_t,
    pub attr_id: *mut lxb_dom_attr_t,
    pub attr_class: *mut lxb_dom_attr_t,
    pub style: *mut lexbor_avl_node_t,
    pub list: *mut ::core::ffi::c_void,
    pub custom_state: lxb_dom_element_custom_state_t,
}
pub type lxb_dom_element_custom_state_t = ::core::ffi::c_uint;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM: lxb_dom_element_custom_state_t = 3;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED: lxb_dom_element_custom_state_t = 2;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_FAILED: lxb_dom_element_custom_state_t = 1;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED: lxb_dom_element_custom_state_t = 0;
pub type lexbor_avl_node_t = lexbor_avl_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl_node {
    pub type_0: size_t,
    pub height: ::core::ffi::c_short,
    pub value: *mut ::core::ffi::c_void,
    pub left: *mut lexbor_avl_node_t,
    pub right: *mut lexbor_avl_node_t,
    pub parent: *mut lexbor_avl_node_t,
}
pub type lxb_dom_attr_t = lxb_dom_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr {
    pub node: lxb_dom_node_t,
    pub upper_name: lxb_dom_attr_id_t,
    pub qualified_name: lxb_dom_attr_id_t,
    pub value: *mut lexbor_str_t,
    pub owner: *mut lxb_dom_element_t,
    pub next: *mut lxb_dom_attr_t,
    pub prev: *mut lxb_dom_attr_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_type {
    pub node: lxb_dom_node_t,
    pub name: lxb_dom_attr_id_t,
    pub public_id: lexbor_str_t,
    pub system_id: lexbor_str_t,
}
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_document_fragment {
    pub node: lxb_dom_node_t,
    pub host: *mut lxb_dom_element_t,
}
pub type lxb_dom_document_fragment_t = lxb_dom_document_fragment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_character_data {
    pub node: lxb_dom_node_t,
    pub data: lexbor_str_t,
}
pub type lxb_dom_character_data_t = lxb_dom_character_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_text {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_text_t = lxb_dom_text;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_comment {
    pub char_data: lxb_dom_character_data_t,
}
pub type lxb_dom_comment_t = lxb_dom_comment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_prefix_data_t {
    pub entry: lexbor_hash_entry_t,
    pub prefix_id: lxb_ns_prefix_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer {
    pub state: lxb_html_tokenizer_state_f,
    pub state_return: lxb_html_tokenizer_state_f,
    pub callback_token_done: lxb_html_tokenizer_token_f,
    pub callback_token_ctx: *mut ::core::ffi::c_void,
    pub tags: *mut lexbor_hash_t,
    pub attrs: *mut lexbor_hash_t,
    pub attrs_mraw: *mut lexbor_mraw_t,
    pub mraw: *mut lexbor_mraw_t,
    pub token: *mut lxb_html_token_t,
    pub dobj_token: *mut lexbor_dobject_t,
    pub dobj_token_attr: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub tree: *mut lxb_html_tree_t,
    pub markup: *const lxb_char_t,
    pub temp: *const lxb_char_t,
    pub tmp_tag_id: lxb_tag_id_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub begin: *const lxb_char_t,
    pub last: *const lxb_char_t,
    pub current_line: size_t,
    pub current_column: size_t,
    pub entity: *const lexbor_sbst_entry_static_t,
    pub entity_match: *const lexbor_sbst_entry_static_t,
    pub entity_start: uintptr_t,
    pub entity_end: uintptr_t,
    pub entity_length: uint32_t,
    pub entity_number: uint32_t,
    pub is_attribute: bool,
    pub opt: lxb_html_tokenizer_opt_t,
    pub status: lxb_status_t,
    pub is_eof: bool,
    pub utf8_buf: [lxb_char_t; 4],
    pub utf8_buf_len: ::core::ffi::c_uint,
    pub base: *mut lxb_html_tokenizer_t,
    pub ref_count: size_t,
}
pub type lxb_html_tokenizer_t = lxb_html_tokenizer;
pub type lxb_html_tokenizer_opt_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
}
pub type lxb_html_tree_t = lxb_html_tree;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree {
    pub tkz_ref: *mut lxb_html_tokenizer_t,
    pub document: *mut lxb_html_document_t,
    pub fragment: *mut lxb_dom_node_t,
    pub form: *mut lxb_html_form_element_t,
    pub open_elements: *mut lexbor_array_t,
    pub active_formatting: *mut lexbor_array_t,
    pub template_insertion_modes: *mut lexbor_array_obj_t,
    pub pending_table: lxb_html_tree_pending_table_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub foster_parenting: bool,
    pub frameset_ok: bool,
    pub scripting: bool,
    pub has_explicit_html_tag: bool,
    pub has_explicit_head_tag: bool,
    pub has_explicit_body_tag: bool,
    pub mode: lxb_html_tree_insertion_mode_f,
    pub original_mode: lxb_html_tree_insertion_mode_f,
    pub before_append_attr: lxb_html_tree_append_attr_f,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lxb_html_tree_append_attr_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tree_t,
        *mut lxb_dom_attr_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_html_tree_insertion_mode_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_t {
    pub begin: *const lxb_char_t,
    pub end: *const lxb_char_t,
    pub line: size_t,
    pub column: size_t,
    pub text_start: *const lxb_char_t,
    pub text_end: *const lxb_char_t,
    pub attr_first: *mut lxb_html_token_attr_t,
    pub attr_last: *mut lxb_html_token_attr_t,
    pub base_element: *mut ::core::ffi::c_void,
    pub null_count: size_t,
    pub tag_id: lxb_tag_id_t,
    pub type_0: lxb_html_token_type_t,
}
pub type lxb_html_token_type_t = ::core::ffi::c_int;
pub type lxb_html_token_attr_t = lxb_html_token_attr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_token_attr {
    pub name_begin: *const lxb_char_t,
    pub name_end: *const lxb_char_t,
    pub value_begin: *const lxb_char_t,
    pub value_end: *const lxb_char_t,
    pub name: *const lxb_dom_attr_data_t,
    pub value: *mut lxb_char_t,
    pub value_size: size_t,
    pub next: *mut lxb_html_token_attr_t,
    pub prev: *mut lxb_html_token_attr_t,
    pub type_0: lxb_html_token_attr_type_t,
}
pub type lxb_html_token_attr_type_t = ::core::ffi::c_int;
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
pub struct lxb_html_tree_pending_table_t {
    pub text_list: *mut lexbor_array_obj_t,
    pub have_non_ws: bool,
}
pub type lxb_html_form_element_t = lxb_html_form_element;
pub type lxb_html_document_t = lxb_html_document;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document {
    pub dom_document: lxb_dom_document_t,
    pub iframe_srcdoc: *mut ::core::ffi::c_void,
    pub head: *mut lxb_html_head_element_t,
    pub body: *mut lxb_html_body_element_t,
    pub parse_cb: *const lxb_html_document_parse_cb_t,
    pub done: lxb_html_document_done_cb_f,
    pub ready_state: lxb_html_document_ready_state_t,
    pub opt: lxb_html_document_opt_t,
}
pub type lxb_html_document_opt_t = ::core::ffi::c_uint;
pub type lxb_html_document_ready_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_DOCUMENT_READY_STATE_COMPLETE: lxb_html_document_ready_state_t = 3;
pub const LXB_HTML_DOCUMENT_READY_STATE_INTERACTIVE: lxb_html_document_ready_state_t = 2;
pub const LXB_HTML_DOCUMENT_READY_STATE_LOADING: lxb_html_document_ready_state_t = 1;
pub const LXB_HTML_DOCUMENT_READY_STATE_UNDEF: lxb_html_document_ready_state_t = 0;
pub type lxb_html_document_done_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_document_t) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_document_parse_cb_t {
    pub script: lxb_html_document_parse_cb_f,
    pub style: lxb_html_document_parse_cb_f,
}
pub type lxb_html_document_parse_cb_f = Option<
    unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_dom_node_t) -> lxb_status_t,
>;
pub type lxb_html_body_element_t = lxb_html_body_element;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_tokenizer_token_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *mut lxb_html_token_t,
        *mut ::core::ffi::c_void,
    ) -> *mut lxb_html_token_t,
>;
pub type lxb_html_tokenizer_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_html_tokenizer_t,
        *const lxb_char_t,
        *const lxb_char_t,
    ) -> *const lxb_char_t,
>;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_HTML_STATUS_OK: C2RustUnnamed_3 = 0;
pub type lxb_html_token_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_TYPE_DONE: lxb_html_token_type = 8;
pub const LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS: lxb_html_token_type = 4;
pub const LXB_HTML_TOKEN_TYPE_CLOSE_SELF: lxb_html_token_type = 2;
pub const LXB_HTML_TOKEN_TYPE_CLOSE: lxb_html_token_type = 1;
pub const LXB_HTML_TOKEN_TYPE_OPEN: lxb_html_token_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_template_element {
    pub element: lxb_html_element_t,
    pub content: *mut lxb_dom_document_fragment_t,
}
pub type lxb_html_template_element_t = lxb_html_template_element;
pub type lxb_html_tag_category_t = ::core::ffi::c_int;
pub type lxb_html_tag_category = ::core::ffi::c_uint;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_TABLE: lxb_html_tag_category = 64;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON: lxb_html_tag_category = 32;
pub const LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM: lxb_html_tag_category = 16;
pub const LXB_HTML_TAG_CATEGORY_SCOPE: lxb_html_tag_category = 8;
pub const LXB_HTML_TAG_CATEGORY_FORMATTING: lxb_html_tag_category = 4;
pub const LXB_HTML_TAG_CATEGORY_SPECIAL: lxb_html_tag_category = 2;
pub const LXB_HTML_TAG_CATEGORY_ORDINARY: lxb_html_tag_category = 1;
pub const LXB_HTML_TAG_CATEGORY__UNDEF: lxb_html_tag_category = 0;
pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_RULES_ERROR_LAST_ENTRY: lxb_html_tree_error_id_t = 42;
pub const LXB_HTML_RULES_ERROR_OPPAOPOPINSC: lxb_html_tree_error_id_t = 41;
pub const LXB_HTML_RULES_ERROR_OPPAOPINSC: lxb_html_tree_error_id_t = 40;
pub const LXB_HTML_RULES_ERROR_HRPASEOPOPINSC: lxb_html_tree_error_id_t = 39;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPASE: lxb_html_tree_error_id_t = 38;
pub const LXB_HTML_RULES_ERROR_FRPASEINCOPAIN: lxb_html_tree_error_id_t = 37;
pub const LXB_HTML_RULES_ERROR_SEINSC: lxb_html_tree_error_id_t = 36;
pub const LXB_HTML_RULES_ERROR_DOTOFOCOMO: lxb_html_tree_error_id_t = 35;
pub const LXB_HTML_RULES_ERROR_DOTOAFFRMO: lxb_html_tree_error_id_t = 34;
pub const LXB_HTML_RULES_ERROR_DOTOINFRMO: lxb_html_tree_error_id_t = 33;
pub const LXB_HTML_RULES_ERROR_DOTOAFBOMO: lxb_html_tree_error_id_t = 32;
pub const LXB_HTML_RULES_ERROR_DOTOINSEMO: lxb_html_tree_error_id_t = 31;
pub const LXB_HTML_RULES_ERROR_DOTOINTAMO: lxb_html_tree_error_id_t = 30;
pub const LXB_HTML_RULES_ERROR_CHINTATE: lxb_html_tree_error_id_t = 29;
pub const LXB_HTML_RULES_ERROR_UNENOFFI: lxb_html_tree_error_id_t = 28;
pub const LXB_HTML_RULES_ERROR_UNELINACFOST: lxb_html_tree_error_id_t = 27;
pub const LXB_HTML_RULES_ERROR_UNELINSC: lxb_html_tree_error_id_t = 26;
pub const LXB_HTML_RULES_ERROR_MIELINSC: lxb_html_tree_error_id_t = 25;
pub const LXB_HTML_RULES_ERROR_NOBOELINSC: lxb_html_tree_error_id_t = 24;
pub const LXB_HTML_RULES_ERROR_MIELINOPELST: lxb_html_tree_error_id_t = 23;
pub const LXB_HTML_RULES_ERROR_UNELINOPELST: lxb_html_tree_error_id_t = 22;
pub const LXB_HTML_RULES_ERROR_OPELISWR: lxb_html_tree_error_id_t = 21;
pub const LXB_HTML_RULES_ERROR_BAENOPELISWR: lxb_html_tree_error_id_t = 20;
pub const LXB_HTML_RULES_ERROR_DOTOINBOMO: lxb_html_tree_error_id_t = 19;
pub const LXB_HTML_RULES_ERROR_HETOAFHEMO: lxb_html_tree_error_id_t = 18;
pub const LXB_HTML_RULES_ERROR_DOTOAFHEMO: lxb_html_tree_error_id_t = 17;
pub const LXB_HTML_RULES_ERROR_DOTOINHENOMO: lxb_html_tree_error_id_t = 16;
pub const LXB_HTML_RULES_ERROR_TEELISNOCUINHEMO: lxb_html_tree_error_id_t = 15;
pub const LXB_HTML_RULES_ERROR_TECLTOWIOPINHEMO: lxb_html_tree_error_id_t = 14;
pub const LXB_HTML_RULES_ERROR_UNCLTOINHEMO: lxb_html_tree_error_id_t = 13;
pub const LXB_HTML_RULES_ERROR_HETOINHEMO: lxb_html_tree_error_id_t = 12;
pub const LXB_HTML_RULES_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tree_error_id_t = 11;
pub const LXB_HTML_RULES_ERROR_DOTOINHEMO: lxb_html_tree_error_id_t = 10;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHEMO: lxb_html_tree_error_id_t = 9;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHEMO: lxb_html_tree_error_id_t = 8;
pub const LXB_HTML_RULES_ERROR_UNCLTOINBEHTMO: lxb_html_tree_error_id_t = 7;
pub const LXB_HTML_RULES_ERROR_DOTOINBEHTMO: lxb_html_tree_error_id_t = 6;
pub const LXB_HTML_RULES_ERROR_BADOTOININMO: lxb_html_tree_error_id_t = 5;
pub const LXB_HTML_RULES_ERROR_UNTOININMO: lxb_html_tree_error_id_t = 4;
pub const LXB_HTML_RULES_ERROR_UNCHTO: lxb_html_tree_error_id_t = 3;
pub const LXB_HTML_RULES_ERROR_NUCH: lxb_html_tree_error_id_t = 2;
pub const LXB_HTML_RULES_ERROR_UNCLTO: lxb_html_tree_error_id_t = 1;
pub const LXB_HTML_RULES_ERROR_UNTO: lxb_html_tree_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_error_t {
    pub id: lxb_html_tree_error_id_t,
    pub line: size_t,
    pub column: size_t,
    pub length: size_t,
}
pub type lxb_html_tree_insertion_position_t = ::core::ffi::c_uint;
pub const LXB_HTML_TREE_INSERTION_POSITION_BEFORE: lxb_html_tree_insertion_position_t = 1;
pub const LXB_HTML_TREE_INSERTION_POSITION_CHILD: lxb_html_tree_insertion_position_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_template_insertion_t {
    pub mode: lxb_html_tree_insertion_mode_f,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_res_attr_adjust_t {
    pub from: *const ::core::ffi::c_char,
    pub to: *const ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tree_res_attr_adjust_foreign_t {
    pub name: *const ::core::ffi::c_char,
    pub prefix: *const ::core::ffi::c_char,
    pub local_name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub prefix_len: size_t,
    pub ns: lxb_ns_id_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_array_get(
    mut array: *mut lexbor_array_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return *(*array).list.offset(idx as isize);
}
#[inline]
unsafe extern "C" fn lexbor_array_length(mut array: *mut lexbor_array_t) -> size_t {
    return (*array).length;
}
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_last(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::value_is_zero((*array).length) {
        return NULL;
    }
    return (*array)
        .list
        .offset(
            (*array).length.wrapping_sub(1 as size_t).wrapping_mul((*array).struct_size)
                as isize,
        ) as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_callback_token_done_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut call_func: lxb_html_tokenizer_token_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    (*tkz).callback_token_done = call_func;
    (*tkz).callback_token_ctx = ctx;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_state_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut state: lxb_html_tokenizer_state_f,
) {
    (*tkz).state = state;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_tmp_tag_id_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut tag_id: lxb_tag_id_t,
) {
    (*tkz).tmp_tag_id = tag_id;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_create_node(
    mut tree: *mut lxb_html_tree_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> *mut lxb_dom_node_t {
    return lxb_html_interface_create((*tree).document, tag_id, ns)
        as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_node_is(
    mut node: *const lxb_dom_node_t,
    mut tag_id: lxb_tag_id_t,
) -> bool {
    return (*node).local_name == tag_id
        && (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_current_node(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    if (*(*tree).open_elements).length == 0 as size_t {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    return *(*(*tree).open_elements)
        .list
        .offset((*(*tree).open_elements).length.wrapping_sub(1 as size_t) as isize)
        as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_adjusted_current_node(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    if php_zend_type_core::ptr_is_present((*tree).fragment.is_null()) && (*(*tree).open_elements).length == 1 as size_t {
        return (*tree).fragment;
    }
    return lxb_html_tree_current_node(tree);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insert_html_element(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> *mut lxb_html_element_t {
    return lxb_html_tree_insert_foreign_element(
        tree,
        token,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        false_0 != 0,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_insert_node(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut ipos: lxb_html_tree_insertion_position_t,
) {
    if ipos as ::core::ffi::c_uint
        == LXB_HTML_TREE_INSERTION_POSITION_BEFORE as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        lxb_dom_node_insert_before_wo_events(to, node);
        return;
    }
    lxb_dom_node_insert_child_wo_events(to, node);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_mathml_text_integration_point(
    mut node: *mut lxb_dom_node_t,
) -> bool {
    if (*node).ns == LXB_NS_MATH as ::core::ffi::c_int as uintptr_t {
        match (*node).local_name {
            128 | 130 | 129 | 131 | 132 => return true_0 != 0,
            _ => {}
        }
    }
    return false_0 != 0;
}
static mut lxb_html_tree_res_attr_adjust_svg_map: [lxb_html_tree_res_attr_adjust_t; 58] = [
    lxb_html_tree_res_attr_adjust_t {
        from: b"attributename\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"attributeName\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"attributetype\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"attributeType\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"basefrequency\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"baseFrequency\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"baseprofile\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"baseProfile\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"calcmode\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"calcMode\0" as *const u8 as *const ::core::ffi::c_char,
        len: 8 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"clippathunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"clipPathUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"diffuseconstant\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"diffuseConstant\0" as *const u8 as *const ::core::ffi::c_char,
        len: 15 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"edgemode\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"edgeMode\0" as *const u8 as *const ::core::ffi::c_char,
        len: 8 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"filterunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"filterUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"glyphref\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"glyphRef\0" as *const u8 as *const ::core::ffi::c_char,
        len: 8 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"gradienttransform\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"gradientTransform\0" as *const u8 as *const ::core::ffi::c_char,
        len: 17 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"gradientunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"gradientUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"kernelmatrix\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"kernelMatrix\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"kernelunitlength\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"kernelUnitLength\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"keypoints\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"keyPoints\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"keysplines\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"keySplines\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"keytimes\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"keyTimes\0" as *const u8 as *const ::core::ffi::c_char,
        len: 8 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"lengthadjust\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"lengthAdjust\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"limitingconeangle\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"limitingConeAngle\0" as *const u8 as *const ::core::ffi::c_char,
        len: 17 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"markerheight\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"markerHeight\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"markerunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"markerUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"markerwidth\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"markerWidth\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"maskcontentunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"maskContentUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"maskunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"maskUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"numoctaves\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"numOctaves\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"pathlength\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"pathLength\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"patterncontentunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"patternContentUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 19 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"patterntransform\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"patternTransform\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"patternunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"patternUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"pointsatx\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"pointsAtX\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"pointsaty\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"pointsAtY\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"pointsatz\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"pointsAtZ\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"preservealpha\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"preserveAlpha\0" as *const u8 as *const ::core::ffi::c_char,
        len: 13 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"preserveaspectratio\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"preserveAspectRatio\0" as *const u8 as *const ::core::ffi::c_char,
        len: 19 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"primitiveunits\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"primitiveUnits\0" as *const u8 as *const ::core::ffi::c_char,
        len: 14 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"refx\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"refX\0" as *const u8 as *const ::core::ffi::c_char,
        len: 4 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"refy\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"refY\0" as *const u8 as *const ::core::ffi::c_char,
        len: 4 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"repeatcount\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"repeatCount\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"repeatdur\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"repeatDur\0" as *const u8 as *const ::core::ffi::c_char,
        len: 9 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"requiredextensions\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"requiredExtensions\0" as *const u8 as *const ::core::ffi::c_char,
        len: 18 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"requiredfeatures\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"requiredFeatures\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"specularconstant\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"specularConstant\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"specularexponent\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"specularExponent\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"spreadmethod\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"spreadMethod\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"startoffset\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"startOffset\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"stddeviation\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"stdDeviation\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"stitchtiles\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"stitchTiles\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"surfacescale\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"surfaceScale\0" as *const u8 as *const ::core::ffi::c_char,
        len: 12 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"systemlanguage\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"systemLanguage\0" as *const u8 as *const ::core::ffi::c_char,
        len: 14 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"tablevalues\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"tableValues\0" as *const u8 as *const ::core::ffi::c_char,
        len: 11 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"targetx\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"targetX\0" as *const u8 as *const ::core::ffi::c_char,
        len: 7 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"targety\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"targetY\0" as *const u8 as *const ::core::ffi::c_char,
        len: 7 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"textlength\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"textLength\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"viewbox\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"viewBox\0" as *const u8 as *const ::core::ffi::c_char,
        len: 7 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"viewtarget\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"viewTarget\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"xchannelselector\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"xChannelSelector\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"ychannelselector\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"yChannelSelector\0" as *const u8 as *const ::core::ffi::c_char,
        len: 16 as size_t,
    },
    lxb_html_tree_res_attr_adjust_t {
        from: b"zoomandpan\0" as *const u8 as *const ::core::ffi::c_char,
        to: b"zoomAndPan\0" as *const u8 as *const ::core::ffi::c_char,
        len: 10 as size_t,
    },
];
static mut lxb_html_tree_res_attr_adjust_foreign_map: [lxb_html_tree_res_attr_adjust_foreign_t; 11] = [
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:actuate\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"actuate\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 13 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:arcrole\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"arcrole\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 13 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:href\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"href\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 10 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:role\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"role\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 10 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:show\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"show\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 10 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:title\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"title\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 11 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xlink:type\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 10 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xml:lang\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xml\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"lang\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 8 as size_t,
        prefix_len: 3 as size_t,
        ns: LXB_NS_XML as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xml:space\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xml\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"space\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 9 as size_t,
        prefix_len: 3 as size_t,
        ns: LXB_NS_XML as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 5 as size_t,
        prefix_len: 0 as size_t,
        ns: LXB_NS_XMLNS as ::core::ffi::c_int as lxb_ns_id_t,
    },
    lxb_html_tree_res_attr_adjust_foreign_t {
        name: b"xmlns:xlink\0" as *const u8 as *const ::core::ffi::c_char,
        prefix: b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
        local_name: b"xlink\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: 11 as size_t,
        prefix_len: 5 as size_t,
        ns: LXB_NS_XMLNS as ::core::ffi::c_int as lxb_ns_id_t,
    },
];
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_first(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_get((*tree).open_elements, 0 as size_t) as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_get(
    mut tree: *mut lxb_html_tree_t,
    mut idx: size_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_get((*tree).open_elements, idx) as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_push(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_status_t {
    return lexbor_array_push((*tree).open_elements, node as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_pop(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    return lexbor_array_pop((*tree).open_elements) as *mut lxb_dom_node_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tree_open_elements_insert_after(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
    mut idx: size_t,
) -> lxb_status_t {
    return lexbor_array_insert(
        (*tree).open_elements,
        idx.wrapping_add(1 as size_t),
        node as *mut ::core::ffi::c_void,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_active_formatting_insert(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
    mut idx: size_t,
) -> lxb_status_t {
    return lexbor_array_insert(
        (*tree).active_formatting,
        idx,
        node as *mut ::core::ffi::c_void,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tree_active_formatting_remove(
    mut tree: *mut lxb_html_tree_t,
    mut idx: size_t,
) {
    lexbor_array_delete((*tree).active_formatting, idx, 1 as size_t);
}
#[inline]
unsafe extern "C" fn lxb_html_tree_template_insertion_current(
    mut tree: *mut lxb_html_tree_t,
) -> lxb_html_tree_insertion_mode_f {
    if lexbor_array_obj_length((*tree).template_insertion_modes) == 0 as size_t {
        return None;
    }
    let mut tmp_ins: *mut lxb_html_tree_template_insertion_t = ::core::ptr::null_mut::<
        lxb_html_tree_template_insertion_t,
    >();
    tmp_ins = lexbor_array_obj_last((*tree).template_insertion_modes)
        as *mut lxb_html_tree_template_insertion_t;
    return (*tmp_ins).mode;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_create() -> *mut lxb_html_tree_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_html_tree_t>() as size_t,
    ) as *mut lxb_html_tree_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_init(
    mut tree: *mut lxb_html_tree_t,
    mut tkz: *mut lxb_html_tokenizer_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(tree.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent(tkz.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    let mut status: lxb_status_t = 0;
    (*tree).open_elements = lexbor_array_create();
    status = lexbor_array_init((*tree).open_elements, 128 as size_t);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tree).active_formatting = lexbor_array_create();
    status = lexbor_array_init((*tree).active_formatting, 128 as size_t);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tree).template_insertion_modes = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tree).template_insertion_modes,
        64 as size_t,
        ::core::mem::size_of::<lxb_html_tree_template_insertion_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tree).pending_table.text_list = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tree).pending_table.text_list,
        16 as size_t,
        ::core::mem::size_of::<lexbor_str_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tree).parse_errors = lexbor_array_obj_create();
    status = lexbor_array_obj_init(
        (*tree).parse_errors,
        16 as size_t,
        ::core::mem::size_of::<lxb_html_tree_error_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*tree).tkz_ref = lxb_html_tokenizer_ref(tkz);
    (*tree).document = ::core::ptr::null_mut::<lxb_html_document_t>();
    (*tree).fragment = ::core::ptr::null_mut::<lxb_dom_node_t>();
    (*tree).form = ::core::ptr::null_mut::<lxb_html_form_element_t>();
    (*tree).foster_parenting = false_0 != 0;
    (*tree).frameset_ok = true_0 != 0;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_initial
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    (*tree).before_append_attr = None;
    (*tree).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    (*tree).ref_count = 1 as size_t;
    lxb_html_tokenizer_callback_token_done_set(
        tkz,
        Some(
            lxb_html_tree_token_callback
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *mut lxb_html_token_t,
                    *mut ::core::ffi::c_void,
                ) -> *mut lxb_html_token_t,
        ),
        tree as *mut ::core::ffi::c_void,
    );
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_ref(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_html_tree_t {
    if php_zend_type_core::ptr_is_absent(tree.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tree_t>();
    }
    (*tree).ref_count = (*tree).ref_count.wrapping_add(1);
    return tree;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_unref(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_html_tree_t {
    if php_zend_type_core::ptr_is_absent(tree.is_null()) || php_zend_type_core::value_is_zero((*tree).ref_count) {
        return ::core::ptr::null_mut::<lxb_html_tree_t>();
    }
    (*tree).ref_count = (*tree).ref_count.wrapping_sub(1);
    if php_zend_type_core::value_is_zero((*tree).ref_count) {
        lxb_html_tree_destroy(tree);
    }
    return ::core::ptr::null_mut::<lxb_html_tree_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_clean(mut tree: *mut lxb_html_tree_t) {
    lexbor_array_clean((*tree).open_elements);
    lexbor_array_clean((*tree).active_formatting);
    lexbor_array_obj_clean((*tree).template_insertion_modes);
    lexbor_array_obj_clean((*tree).pending_table.text_list);
    lexbor_array_obj_clean((*tree).parse_errors);
    (*tree).document = ::core::ptr::null_mut::<lxb_html_document_t>();
    (*tree).fragment = ::core::ptr::null_mut::<lxb_dom_node_t>();
    (*tree).form = ::core::ptr::null_mut::<lxb_html_form_element_t>();
    (*tree).foster_parenting = false_0 != 0;
    (*tree).frameset_ok = true_0 != 0;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_initial
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    (*tree).before_append_attr = None;
    (*tree).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_destroy(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_html_tree_t {
    if php_zend_type_core::ptr_is_absent(tree.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_tree_t>();
    }
    (*tree).open_elements = lexbor_array_destroy((*tree).open_elements, true_0 != 0);
    (*tree).active_formatting = lexbor_array_destroy(
        (*tree).active_formatting,
        true_0 != 0,
    );
    (*tree).template_insertion_modes = lexbor_array_obj_destroy(
        (*tree).template_insertion_modes,
        true_0 != 0,
    );
    (*tree).pending_table.text_list = lexbor_array_obj_destroy(
        (*tree).pending_table.text_list,
        true_0 != 0,
    );
    (*tree).parse_errors = lexbor_array_obj_destroy((*tree).parse_errors, true_0 != 0);
    (*tree).tkz_ref = lxb_html_tokenizer_unref((*tree).tkz_ref);
    return lexbor_free(tree as *mut ::core::ffi::c_void) as *mut lxb_html_tree_t;
}
unsafe extern "C" fn lxb_html_tree_token_callback(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut token: *mut lxb_html_token_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> *mut lxb_html_token_t {
    let mut status: lxb_status_t = 0;
    status = lxb_html_tree_insertion_mode(ctx as *mut lxb_html_tree_t, token);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*tkz).status = status;
        return ::core::ptr::null_mut::<lxb_html_token_t>();
    }
    return token;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_stop_parsing(
    mut tree: *mut lxb_html_tree_t,
) -> lxb_status_t {
    (*(*tree).document).ready_state = LXB_HTML_DOCUMENT_READY_STATE_COMPLETE;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_process_abort(
    mut tree: *mut lxb_html_tree_t,
) -> bool {
    if (*tree).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*tree).status = LXB_STATUS_ABORTED as ::core::ffi::c_int as lxb_status_t;
    }
    (*(*tree).open_elements).length = 0 as size_t;
    (*(*tree).document).ready_state = LXB_HTML_DOCUMENT_READY_STATE_COMPLETE;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_parse_error(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut id: lxb_html_tree_error_id_t,
) {
    lxb_html_tree_error_add((*tree).parse_errors, token, id);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_construction_dispatcher(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> bool {
    let mut adjusted: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    adjusted = lxb_html_tree_adjusted_current_node(tree);
    if php_zend_type_core::ptr_is_absent(adjusted.is_null())
        || (*adjusted).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
    {
        return (*tree).mode.expect("non-null function pointer")(tree, token);
    }
    if lxb_html_tree_mathml_text_integration_point(adjusted) {
        if (*token).type_0 as ::core::ffi::c_int
            & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && (*token).tag_id != LXB_TAG_MGLYPH as ::core::ffi::c_int as lxb_tag_id_t
            && (*token).tag_id
                != LXB_TAG_MALIGNMARK as ::core::ffi::c_int as lxb_tag_id_t
        {
            return (*tree).mode.expect("non-null function pointer")(tree, token);
        }
        if (*token).tag_id == LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t {
            return (*tree).mode.expect("non-null function pointer")(tree, token);
        }
    }
    if (*adjusted).local_name
        == LXB_TAG_ANNOTATION_XML as ::core::ffi::c_int as uintptr_t
        && (*adjusted).ns == LXB_NS_MATH as ::core::ffi::c_int as uintptr_t
        && (*token).type_0 as ::core::ffi::c_int
            & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && (*token).tag_id == LXB_TAG_SVG as ::core::ffi::c_int as lxb_tag_id_t
    {
        return (*tree).mode.expect("non-null function pointer")(tree, token);
    }
    if lxb_html_tree_html_integration_point(adjusted) {
        if (*token).type_0 as ::core::ffi::c_int
            & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            || (*token).tag_id == LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t
        {
            return (*tree).mode.expect("non-null function pointer")(tree, token);
        }
    }
    if (*token).tag_id == LXB_TAG__END_OF_FILE as ::core::ffi::c_int as lxb_tag_id_t {
        return (*tree).mode.expect("non-null function pointer")(tree, token);
    }
    return lxb_html_tree_insertion_mode_foreign_content(tree, token);
}
unsafe extern "C" fn lxb_html_tree_insertion_mode(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> lxb_status_t {
    while lxb_html_tree_construction_dispatcher(tree, token) as ::core::ffi::c_int
        == false_0
    {}
    return (*tree).status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_appropriate_place_inserting_node(
    mut tree: *mut lxb_html_tree_t,
    mut override_target: *mut lxb_dom_node_t,
    mut ipos: *mut lxb_html_tree_insertion_position_t,
) -> *mut lxb_dom_node_t {
    let mut target: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut adjusted_location: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
        lxb_dom_node_t,
    >();
    *ipos = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    if php_zend_type_core::ptr_is_present(override_target.is_null()) {
        target = override_target;
    } else {
        target = lxb_html_tree_current_node(tree);
    }
    if (*tree).foster_parenting as ::core::ffi::c_int != 0
        && (*target).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
        && ((*target).local_name == LXB_TAG_TABLE as ::core::ffi::c_int as uintptr_t
            || (*target).local_name == LXB_TAG_TBODY as ::core::ffi::c_int as uintptr_t
            || (*target).local_name == LXB_TAG_TFOOT as ::core::ffi::c_int as uintptr_t
            || (*target).local_name == LXB_TAG_THEAD as ::core::ffi::c_int as uintptr_t
            || (*target).local_name == LXB_TAG_TR as ::core::ffi::c_int as uintptr_t)
    {
        let mut last_temp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
            lxb_dom_node_t,
        >();
        let mut last_table: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
            lxb_dom_node_t,
        >();
        let mut last_temp_idx: size_t = 0;
        let mut last_table_idx: size_t = 0;
        last_temp = lxb_html_tree_open_elements_find_reverse(
            tree,
            LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            &raw mut last_temp_idx,
        );
        last_table = lxb_html_tree_open_elements_find_reverse(
            tree,
            LXB_TAG_TABLE as ::core::ffi::c_int as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            &raw mut last_table_idx,
        );
        if php_zend_type_core::ptr_is_present(last_temp.is_null())
            && (php_zend_type_core::ptr_is_absent(last_table.is_null()) || last_temp_idx > last_table_idx)
        {
            let mut doc_fragment: *mut lxb_dom_document_fragment_t = ::core::ptr::null_mut::<
                lxb_dom_document_fragment_t,
            >();
            doc_fragment = (*(last_temp as *mut lxb_html_template_element_t)).content;
            return doc_fragment as *mut lxb_dom_node_t;
        } else if php_zend_type_core::ptr_is_absent(last_table.is_null()) {
            adjusted_location = lxb_html_tree_open_elements_first(tree);
        } else if php_zend_type_core::ptr_is_present((*last_table).parent.is_null()) {
            adjusted_location = last_table;
            *ipos = LXB_HTML_TREE_INSERTION_POSITION_BEFORE;
        } else {
            adjusted_location = lxb_html_tree_open_elements_get(
                tree,
                last_table_idx.wrapping_sub(1 as size_t),
            );
        }
    } else {
        adjusted_location = target;
    }
    if php_zend_type_core::ptr_is_absent(adjusted_location.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    if lxb_html_tree_node_is(
        adjusted_location,
        LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
    ) {
        let mut df: *mut lxb_dom_document_fragment_t = ::core::ptr::null_mut::<
            lxb_dom_document_fragment_t,
        >();
        df = (*(adjusted_location as *mut lxb_html_template_element_t)).content;
        adjusted_location = df as *mut lxb_dom_node_t;
    }
    return adjusted_location;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insert_foreign_element(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut ns: lxb_ns_id_t,
    mut only_add_stack: bool,
) -> *mut lxb_html_element_t {
    let mut status: lxb_status_t = 0;
    let mut pos: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut ipos: lxb_html_tree_insertion_position_t = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    pos = lxb_html_tree_appropriate_place_inserting_node(
        tree,
        ::core::ptr::null_mut::<lxb_dom_node_t>(),
        &raw mut ipos,
    );
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_element_t>();
    }
    element = lxb_html_tree_create_element_for_token(tree, token, ns);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_element_t>();
    }
    if only_add_stack as ::core::ffi::c_int == false_0 {
        lxb_html_tree_insert_node(pos, element as *mut lxb_dom_node_t, ipos);
    }
    status = lxb_html_tree_open_elements_push(tree, element as *mut lxb_dom_node_t);
    if status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_interface_destroy(element as *mut ::core::ffi::c_void)
            as *mut lxb_html_element_t;
    }
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_create_element_for_token(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut ns: lxb_ns_id_t,
) -> *mut lxb_html_element_t {
    let mut node: *mut lxb_dom_node_t = lxb_html_tree_create_node(
        tree,
        (*token).tag_id,
        ns,
    );
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_element_t>();
    }
    (*node).line = (*token).line;
    let mut status: lxb_status_t = 0;
    let mut element: *mut lxb_dom_element_t = node as *mut lxb_dom_element_t;
    if php_zend_type_core::ptr_is_absent((*token).base_element.is_null()) {
        status = lxb_html_tree_append_attributes(tree, element, token, ns);
    } else {
        status = lxb_html_tree_append_attributes_from_element(
            tree,
            element,
            (*token).base_element as *mut lxb_dom_element_t,
            ns,
        );
    }
    if status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_html_interface_destroy(element as *mut ::core::ffi::c_void)
            as *mut lxb_html_element_t;
    }
    return node as *mut lxb_html_element_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_append_attributes(
    mut tree: *mut lxb_html_tree_t,
    mut element: *mut lxb_dom_element_t,
    mut token: *mut lxb_html_token_t,
    mut ns: lxb_ns_id_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut doc: *mut lxb_html_document_t = ::core::ptr::null_mut::<
        lxb_html_document_t,
    >();
    let mut token_attr: *mut lxb_html_token_attr_t = (*token).attr_first;
    doc = (*element).node.owner_document as *mut lxb_html_document_t;
    while php_zend_type_core::ptr_is_present(token_attr.is_null()) {
        attr = lxb_dom_element_attr_by_local_name_data(element, (*token_attr).name);
        if php_zend_type_core::ptr_is_present(attr.is_null()) {
            token_attr = (*token_attr).next;
        } else {
            attr = lxb_dom_attr_interface_create(doc as *mut lxb_dom_document_t);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            if php_zend_type_core::ptr_is_present((*token_attr).value_begin.is_null()) {
                status = lxb_dom_attr_set_value_wo_copy(
                    attr,
                    (*token_attr).value,
                    (*token_attr).value_size,
                );
                if status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            (*attr).node.local_name = (*(*token_attr).name).attr_id as uintptr_t;
            (*attr).node.ns = ns as uintptr_t;
            if (*tree).before_append_attr.is_some() {
                status = (*tree)
                    .before_append_attr
                    .expect("non-null function pointer")(tree, attr, NULL);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            lxb_dom_element_attr_append(element, attr);
            token_attr = (*token_attr).next;
        }
    }
    return LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_append_attributes_from_element(
    mut tree: *mut lxb_html_tree_t,
    mut element: *mut lxb_dom_element_t,
    mut from: *mut lxb_dom_element_t,
    mut ns: lxb_ns_id_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut attr: *mut lxb_dom_attr_t = (*from).first_attr;
    let mut new_attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        new_attr = lxb_dom_attr_interface_create((*element).node.owner_document);
        if php_zend_type_core::ptr_is_absent(new_attr.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        status = lxb_dom_attr_clone_name_value(attr, new_attr);
        if status != LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*new_attr).node.ns = (*attr).node.ns;
        if (*tree).before_append_attr.is_some() {
            status = (*tree)
                .before_append_attr
                .expect("non-null function pointer")(tree, new_attr, NULL);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        lxb_dom_element_attr_append(element, new_attr);
        attr = (*attr).next;
    }
    return LXB_HTML_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adjust_mathml_attributes(
    mut tree: *mut lxb_html_tree_t,
    mut attr: *mut lxb_dom_attr_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut attrs: *mut lexbor_hash_t = ::core::ptr::null_mut::<lexbor_hash_t>();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    attrs = (*(*attr).node.owner_document).attrs;
    data = lxb_dom_attr_data_by_id(attrs, (*attr).node.local_name as lxb_dom_attr_id_t);
    if (*data).entry.length == 13 as size_t
        && lexbor_str_data_cmp(
            lexbor_hash_entry_str(&raw const (*data).entry),
            b"definitionurl\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t,
        ) as ::core::ffi::c_int != 0
    {
        data = lxb_dom_attr_qualified_name_append(
            attrs,
            b"definitionURL\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t,
            13 as size_t,
        );
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        (*attr).qualified_name = (*data).attr_id;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adjust_svg_attributes(
    mut tree: *mut lxb_html_tree_t,
    mut attr: *mut lxb_dom_attr_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut attrs: *mut lexbor_hash_t = ::core::ptr::null_mut::<lexbor_hash_t>();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut adjust: *const lxb_html_tree_res_attr_adjust_t = ::core::ptr::null::<
        lxb_html_tree_res_attr_adjust_t,
    >();
    let mut len: size_t = (::core::mem::size_of::<
        [lxb_html_tree_res_attr_adjust_t; 58],
    >() as size_t)
        .wrapping_div(
            ::core::mem::size_of::<lxb_html_tree_res_attr_adjust_t>() as size_t,
        );
    attrs = (*(*attr).node.owner_document).attrs;
    data = lxb_dom_attr_data_by_id(attrs, (*attr).node.local_name as lxb_dom_attr_id_t);
    let mut i: size_t = 0 as size_t;
    while i < len {
        adjust = (&raw const lxb_html_tree_res_attr_adjust_svg_map
            as *const lxb_html_tree_res_attr_adjust_t)
            .offset(i as isize) as *const lxb_html_tree_res_attr_adjust_t;
        if (*data).entry.length == (*adjust).len
            && lexbor_str_data_cmp(
                lexbor_hash_entry_str(&raw const (*data).entry),
                (*adjust).from as *const lxb_char_t,
            ) as ::core::ffi::c_int != 0
        {
            data = lxb_dom_attr_qualified_name_append(
                attrs,
                (*adjust).to as *const lxb_char_t,
                (*adjust).len,
            );
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            (*attr).qualified_name = (*data).attr_id;
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        i = i.wrapping_add(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adjust_foreign_attributes(
    mut tree: *mut lxb_html_tree_t,
    mut attr: *mut lxb_dom_attr_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut lname_length: size_t = 0;
    let mut attrs: *mut lexbor_hash_t = ::core::ptr::null_mut::<lexbor_hash_t>();
    let mut prefix: *mut lexbor_hash_t = ::core::ptr::null_mut::<lexbor_hash_t>();
    let mut attr_data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut prefix_data: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut adjust: *const lxb_html_tree_res_attr_adjust_foreign_t = ::core::ptr::null::<
        lxb_html_tree_res_attr_adjust_foreign_t,
    >();
    let mut len: size_t = (::core::mem::size_of::<
        [lxb_html_tree_res_attr_adjust_foreign_t; 11],
    >() as size_t)
        .wrapping_div(
            ::core::mem::size_of::<lxb_html_tree_res_attr_adjust_foreign_t>() as size_t,
        );
    attrs = (*(*attr).node.owner_document).attrs;
    prefix = (*(*attr).node.owner_document).prefix;
    data = lxb_dom_attr_data_by_id(attrs, (*attr).node.local_name as lxb_dom_attr_id_t);
    let mut i: size_t = 0 as size_t;
    while i < len {
        adjust = (&raw const lxb_html_tree_res_attr_adjust_foreign_map
            as *const lxb_html_tree_res_attr_adjust_foreign_t)
            .offset(i as isize) as *const lxb_html_tree_res_attr_adjust_foreign_t;
        if (*data).entry.length == (*adjust).name_len
            && lexbor_str_data_cmp(
                lexbor_hash_entry_str(&raw const (*data).entry),
                (*adjust).name as *const lxb_char_t,
            ) as ::core::ffi::c_int != 0
        {
            if php_zend_type_core::value_is_nonzero((*adjust).prefix_len) {
                data = lxb_dom_attr_qualified_name_append(
                    attrs,
                    (*adjust).name as *const lxb_char_t,
                    (*adjust).name_len,
                );
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                (*attr).qualified_name = (*data).attr_id;
                lname_length = (*adjust)
                    .name_len
                    .wrapping_sub((*adjust).prefix_len)
                    .wrapping_sub(1 as size_t);
                attr_data = lxb_dom_attr_local_name_append(
                    attrs,
                    (*adjust).local_name as *const lxb_char_t,
                    lname_length,
                );
                if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                (*attr).node.local_name = (*attr_data).attr_id as uintptr_t;
                prefix_data = lxb_ns_prefix_append(
                    prefix,
                    (*adjust).prefix as *const lxb_char_t,
                    (*adjust).prefix_len,
                );
                if php_zend_type_core::ptr_is_absent(prefix_data.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                (*attr).node.prefix = (*prefix_data).prefix_id as uintptr_t;
            }
            (*attr).node.ns = (*adjust).ns as uintptr_t;
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        i = i.wrapping_add(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insert_character(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut ret_node: *mut *mut lxb_dom_node_t,
) -> lxb_status_t {
    let mut size: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    size = (*token).text_end.offset_from((*token).text_start) as ::core::ffi::c_long
        as size_t;
    lexbor_str_init(
        &raw mut str,
        (*(*tree).document).dom_document.text,
        size.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::ptr_is_absent(str.data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        str.data as *mut ::core::ffi::c_void,
        (*token).text_start as *const ::core::ffi::c_void,
        size,
    );
    *str.data.offset(size as isize) = 0 as lxb_char_t;
    str.length = size;
    status = lxb_html_tree_insert_character_for_data(tree, &raw mut str, ret_node);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insert_character_for_data(
    mut tree: *mut lxb_html_tree_t,
    mut str: *mut lexbor_str_t,
    mut ret_node: *mut *mut lxb_dom_node_t,
) -> lxb_status_t {
    let mut text: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut pos: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut chrs: *mut lxb_dom_character_data_t = ::core::ptr::null_mut::<
        lxb_dom_character_data_t,
    >();
    let mut ipos: lxb_html_tree_insertion_position_t = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    if php_zend_type_core::ptr_is_present(ret_node.is_null()) {
        *ret_node = ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    pos = lxb_html_tree_appropriate_place_inserting_node(
        tree,
        ::core::ptr::null_mut::<lxb_dom_node_t>(),
        &raw mut ipos,
    );
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    if !lxb_html_tree_node_is(
        pos,
        LXB_TAG__DOCUMENT as ::core::ffi::c_int as lxb_tag_id_t,
    ) {
        if ipos as ::core::ffi::c_uint
            == LXB_HTML_TREE_INSERTION_POSITION_BEFORE as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_present((*pos).prev.is_null())
                && (*(*pos).prev).local_name
                    == LXB_TAG__TEXT as ::core::ffi::c_int as uintptr_t
            {
                chrs = (*pos).prev as *mut lxb_dom_character_data_t;
                if php_zend_type_core::ptr_is_present(ret_node.is_null()) {
                    *ret_node = (*pos).prev;
                }
            }
        } else if php_zend_type_core::ptr_is_present((*pos).last_child.is_null())
            && (*(*pos).last_child).local_name
                == LXB_TAG__TEXT as ::core::ffi::c_int as uintptr_t
        {
            chrs = (*pos).last_child as *mut lxb_dom_character_data_t;
            if php_zend_type_core::ptr_is_present(ret_node.is_null()) {
                *ret_node = (*pos).last_child;
            }
        }
        if php_zend_type_core::ptr_is_present(chrs.is_null()) {
            if php_zend_type_core::ptr_is_absent((*chrs).data.data.is_null()) {
                data = lexbor_str_init(
                    &raw mut (*chrs).data,
                    (*(*tree).document).dom_document.text,
                    (*str).length,
                );
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            }
            data = lexbor_str_append(
                &raw mut (*chrs).data,
                (*(*tree).document).dom_document.text,
                (*str).data,
                (*str).length,
            );
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        } else {
            text = lxb_html_tree_create_node(
                tree,
                LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t,
                LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            );
            if php_zend_type_core::ptr_is_absent(text.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            (*(text as *mut lxb_dom_text_t)).char_data.data = *str;
            if php_zend_type_core::ptr_is_present((*tree).tkz_ref.is_null()) {
                (*text).line = (*(*(*tree).tkz_ref).token).line;
            }
            if php_zend_type_core::ptr_is_present(ret_node.is_null()) {
                *ret_node = text;
            }
            lxb_html_tree_insert_node(pos, text, ipos);
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
    }
    lexbor_str_destroy(str, (*(*tree).document).dom_document.text, false_0 != 0);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_insert_comment(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut pos: *mut lxb_dom_node_t,
) -> *mut lxb_dom_comment_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut comment: *mut lxb_dom_comment_t = ::core::ptr::null_mut::<
        lxb_dom_comment_t,
    >();
    let mut ipos: lxb_html_tree_insertion_position_t = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        pos = lxb_html_tree_appropriate_place_inserting_node(
            tree,
            ::core::ptr::null_mut::<lxb_dom_node_t>(),
            &raw mut ipos,
        );
    } else {
        ipos = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
    }
    node = lxb_html_tree_create_node(tree, (*token).tag_id, (*pos).ns as lxb_ns_id_t);
    comment = node as *mut lxb_dom_comment_t;
    if php_zend_type_core::ptr_is_absent(comment.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_comment_t>();
    }
    (*node).line = (*token).line;
    (*tree).status = lxb_html_token_make_text(
        token,
        &raw mut (*comment).char_data.data,
        (*(*tree).document).dom_document.text,
    );
    if (*tree).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return ::core::ptr::null_mut::<lxb_dom_comment_t>();
    }
    lxb_html_tree_insert_node(pos, node, ipos);
    return comment;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_create_document_type_from_token(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> *mut lxb_dom_document_type_t {
    let mut status: lxb_status_t = 0;
    let mut doctype_node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
        lxb_dom_node_t,
    >();
    let mut doc_type: *mut lxb_dom_document_type_t = ::core::ptr::null_mut::<
        lxb_dom_document_type_t,
    >();
    doctype_node = lxb_html_tree_create_node(
        tree,
        (*token).tag_id,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    if php_zend_type_core::ptr_is_absent(doctype_node.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_document_type_t>();
    }
    doc_type = doctype_node as *mut lxb_dom_document_type_t;
    status = lxb_html_token_doctype_parse(token, doc_type);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_dom_document_type_interface_destroy(doc_type);
    }
    return doc_type;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_node_delete_deep(
    mut tree: *mut lxb_html_tree_t,
    mut node: *mut lxb_dom_node_t,
) {
    lxb_dom_node_remove(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_generic_rawtext_parsing(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> *mut lxb_html_element_t {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_element_t>();
    }
    lxb_html_tokenizer_tmp_tag_id_set((*tree).tkz_ref, (*token).tag_id);
    lxb_html_tokenizer_state_set(
        (*tree).tkz_ref,
        Some(
            lxb_html_tokenizer_state_rawtext_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    );
    (*tree).original_mode = (*tree).mode;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_text
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_generic_rcdata_parsing(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) -> *mut lxb_html_element_t {
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    element = lxb_html_tree_insert_html_element(tree, token);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_element_t>();
    }
    lxb_html_tokenizer_tmp_tag_id_set((*tree).tkz_ref, (*token).tag_id);
    lxb_html_tokenizer_state_set(
        (*tree).tkz_ref,
        Some(
            lxb_html_tokenizer_state_rcdata_before
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ),
    );
    (*tree).original_mode = (*tree).mode;
    (*tree).mode = Some(
        lxb_html_tree_insertion_mode_text
            as unsafe extern "C" fn(*mut lxb_html_tree_t, *mut lxb_html_token_t) -> bool,
    ) as lxb_html_tree_insertion_mode_f;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_generate_implied_end_tags(
    mut tree: *mut lxb_html_tree_t,
    mut ex_tag: lxb_tag_id_t,
    mut ex_ns: lxb_ns_id_t,
) {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    while lexbor_array_length((*tree).open_elements) != 0 as size_t {
        node = lxb_html_tree_current_node(tree);
        match (*node).local_name {
            44 | 53 | 113 | 142 | 143 | 145 | 154 | 155 | 156 | 157 => {
                if (*node).local_name == ex_tag && (*node).ns == ex_ns {
                    return;
                }
                lxb_html_tree_open_elements_pop(tree);
            }
            _ => return,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_generate_all_implied_end_tags_thoroughly(
    mut tree: *mut lxb_html_tree_t,
    mut ex_tag: lxb_tag_id_t,
    mut ex_ns: lxb_ns_id_t,
) {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    while lexbor_array_length((*tree).open_elements) != 0 as size_t {
        node = lxb_html_tree_current_node(tree);
        match (*node).local_name {
            35 | 41 | 44 | 53 | 113 | 142 | 143 | 145 | 154 | 155 | 156 | 157 | 179 | 180
            | 184 | 185 | 186 | 189 => {
                if (*node).local_name == ex_tag && (*node).ns == ex_ns {
                    return;
                }
                lxb_html_tree_open_elements_pop(tree);
            }
            _ => return,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_reset_insertion_mode_appropriately(
    mut tree: *mut lxb_html_tree_t,
) {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut last: bool = false_0 != 0;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        if php_zend_type_core::value_is_zero(idx) {
            last = true_0 != 0;
            if php_zend_type_core::ptr_is_present((*tree).fragment.is_null()) {
                node = (*tree).fragment;
            }
        }
        if (*node).ns != LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
            if last {
                (*tree).mode = Some(
                    lxb_html_tree_insertion_mode_in_body
                        as unsafe extern "C" fn(
                            *mut lxb_html_tree_t,
                            *mut lxb_html_token_t,
                        ) -> bool,
                ) as lxb_html_tree_insertion_mode_f;
                return;
            }
        } else {
            match (*node).local_name {
                180 | 185 => {
                    if last as ::core::ffi::c_int == false_0 {
                        (*tree).mode = Some(
                            lxb_html_tree_insertion_mode_in_cell
                                as unsafe extern "C" fn(
                                    *mut lxb_html_tree_t,
                                    *mut lxb_html_token_t,
                                ) -> bool,
                        ) as lxb_html_tree_insertion_mode_f;
                        return;
                    }
                }
                189 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_row
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                179 | 184 | 186 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_table_body
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                35 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_caption
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                41 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_column_group
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                178 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_table
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                181 => {
                    (*tree).mode = lxb_html_tree_template_insertion_current(tree);
                    return;
                }
                97 => {
                    if last as ::core::ffi::c_int == false_0 {
                        (*tree).mode = Some(
                            lxb_html_tree_insertion_mode_in_head
                                as unsafe extern "C" fn(
                                    *mut lxb_html_tree_t,
                                    *mut lxb_html_token_t,
                                ) -> bool,
                        ) as lxb_html_tree_insertion_mode_f;
                        return;
                    }
                }
                31 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_body
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                89 => {
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_in_frameset
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                101 => {
                    if (*(*tree).document).head.is_null() {
                        (*tree).mode = Some(
                            lxb_html_tree_insertion_mode_before_head
                                as unsafe extern "C" fn(
                                    *mut lxb_html_tree_t,
                                    *mut lxb_html_token_t,
                                ) -> bool,
                        ) as lxb_html_tree_insertion_mode_f;
                        return;
                    }
                    (*tree).mode = Some(
                        lxb_html_tree_insertion_mode_after_head
                            as unsafe extern "C" fn(
                                *mut lxb_html_tree_t,
                                *mut lxb_html_token_t,
                            ) -> bool,
                    ) as lxb_html_tree_insertion_mode_f;
                    return;
                }
                _ => {}
            }
            if last {
                (*tree).mode = Some(
                    lxb_html_tree_insertion_mode_in_body
                        as unsafe extern "C" fn(
                            *mut lxb_html_tree_t,
                            *mut lxb_html_token_t,
                        ) -> bool,
                ) as lxb_html_tree_insertion_mode_f;
                return;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope(
    mut tree: *mut lxb_html_tree_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
    mut ct: lxb_html_tag_category_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        if (*node).local_name == tag_id && (*node).ns == ns {
            return node;
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            (*node).ns as lxb_ns_id_t,
            ct,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope_by_node(
    mut tree: *mut lxb_html_tree_t,
    mut by_node: *mut lxb_dom_node_t,
    mut ct: lxb_html_tag_category_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        if node == by_node {
            return node;
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            (*node).ns as lxb_ns_id_t,
            ct,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope_h123456(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        match (*node).local_name {
            91 | 92 | 93 | 94 | 95 | 96 => {
                if (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
                    return node;
                }
            }
            _ => {}
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope_tbody_thead_tfoot(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        match (*node).local_name {
            179 | 186 | 184 => {
                if (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
                    return node;
                }
            }
            _ => {}
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE_TABLE as ::core::ffi::c_int
                as lxb_html_tag_category_t,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope_td_th(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        match (*node).local_name {
            180 | 185 => {
                if (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
                    return node;
                }
            }
            _ => {}
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE_TABLE as ::core::ffi::c_int
                as lxb_html_tag_category_t,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_element_in_scope_option_optgroup(
    mut tree: *mut lxb_html_tree_t,
) -> *mut lxb_dom_node_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut idx: size_t = (*(*tree).open_elements).length;
    let mut list: *mut *mut ::core::ffi::c_void = (*(*tree).open_elements).list;
    while php_zend_type_core::value_is_nonzero(idx) {
        idx = idx.wrapping_sub(1);
        node = *list.offset(idx as isize) as *mut lxb_dom_node_t;
        match (*node).local_name {
            143 | 142 => {
                if (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
                    return node;
                }
            }
            _ => {}
        }
        if lxb_html_tag_is_category(
            (*node).local_name as lxb_tag_id_t,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
        ) {
            return ::core::ptr::null_mut::<lxb_dom_node_t>();
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_check_scope_element(
    mut tree: *mut lxb_html_tree_t,
) -> bool {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut i: size_t = 0 as size_t;
    while i < (*(*tree).open_elements).length {
        node = *(*(*tree).open_elements).list.offset(i as isize) as *mut lxb_dom_node_t;
        match (*node).local_name {
            44 | 53 | 113 | 142 | 143 | 145 | 154 | 155 | 156 | 157 | 179 | 180 | 184
            | 185 | 186 | 189 | 31 | 101 => return true_0 != 0,
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_close_p_element(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
) {
    lxb_html_tree_generate_implied_end_tags(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
    );
    let mut node: *mut lxb_dom_node_t = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t)
        as ::core::ffi::c_int == false_0
    {
        lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
    }
    lxb_html_tree_open_elements_pop_until_tag_id(
        tree,
        LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
        LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        true_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adoption_agency_algorithm(
    mut tree: *mut lxb_html_tree_t,
    mut token: *mut lxb_html_token_t,
    mut status: *mut lxb_status_t,
) -> bool {
    let mut is: bool = false;
    let mut outer_loop: ::core::ffi::c_short = 0;
    let mut element: *mut lxb_html_element_t = ::core::ptr::null_mut::<
        lxb_html_element_t,
    >();
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut marker: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut oel_list: *mut *mut lxb_dom_node_t = ::core::ptr::null_mut::<
        *mut lxb_dom_node_t,
    >();
    let mut afe_list: *mut *mut lxb_dom_node_t = ::core::ptr::null_mut::<
        *mut lxb_dom_node_t,
    >();
    let mut subject: lxb_tag_id_t = (*token).tag_id;
    oel_list = (*(*tree).open_elements).list as *mut *mut lxb_dom_node_t;
    afe_list = (*(*tree).active_formatting).list as *mut *mut lxb_dom_node_t;
    marker = lxb_html_tree_active_formatting_marker() as *mut lxb_dom_node_t;
    *status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    node = lxb_html_tree_current_node(tree);
    if lxb_html_tree_node_is(node, subject) {
        is = lxb_html_tree_active_formatting_find_by_node_reverse(
            tree,
            node,
            ::core::ptr::null_mut::<size_t>(),
        );
        if is as ::core::ffi::c_int == false_0 {
            lxb_html_tree_open_elements_pop(tree);
            return false_0 != 0;
        }
    }
    outer_loop = 0 as ::core::ffi::c_short;
    while (outer_loop as ::core::ffi::c_int) < 8 as ::core::ffi::c_int {
        outer_loop += 1;
        let mut formatting_index: size_t = 0 as size_t;
        let mut idx: size_t = (*(*tree).active_formatting).length;
        let mut formatting_element: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
            lxb_dom_node_t,
        >();
        while php_zend_type_core::value_is_nonzero(idx) {
            idx = idx.wrapping_sub(1);
            if *afe_list.offset(idx as isize) == marker {
                return true_0 != 0
            } else {
                if !((**afe_list.offset(idx as isize)).local_name == subject) {
                    continue;
                }
                formatting_index = idx;
                formatting_element = *afe_list.offset(idx as isize);
                break;
            }
        }
        if php_zend_type_core::ptr_is_absent(formatting_element.is_null()) {
            return true_0 != 0;
        }
        let mut oel_formatting_idx: size_t = 0;
        is = lxb_html_tree_open_elements_find_by_node_reverse(
            tree,
            formatting_element,
            &raw mut oel_formatting_idx,
        );
        if is as ::core::ffi::c_int == false_0 {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_MIELINOPELST);
            lxb_html_tree_active_formatting_remove_by_node(tree, formatting_element);
            return false_0 != 0;
        }
        node = lxb_html_tree_element_in_scope_by_node(
            tree,
            formatting_element,
            LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int as lxb_html_tag_category_t,
        );
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_MIELINSC);
            return false_0 != 0;
        }
        node = lxb_html_tree_current_node(tree);
        if formatting_element != node {
            lxb_html_tree_parse_error(tree, token, LXB_HTML_RULES_ERROR_UNELINOPELST);
        }
        let mut furthest_block: *mut lxb_dom_node_t = ::core::ptr::null_mut::<
            lxb_dom_node_t,
        >();
        let mut furthest_block_idx: size_t = 0 as size_t;
        let mut oel_idx: size_t = (*(*tree).open_elements).length;
        furthest_block_idx = oel_formatting_idx;
        while furthest_block_idx < oel_idx {
            is = lxb_html_tag_is_category(
                (**oel_list.offset(furthest_block_idx as isize)).local_name
                    as lxb_tag_id_t,
                (**oel_list.offset(furthest_block_idx as isize)).ns as lxb_ns_id_t,
                LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int
                    as lxb_html_tag_category_t,
            );
            if is {
                furthest_block = *oel_list.offset(furthest_block_idx as isize);
                break;
            } else {
                furthest_block_idx = furthest_block_idx.wrapping_add(1);
            }
        }
        if php_zend_type_core::ptr_is_absent(furthest_block.is_null()) {
            lxb_html_tree_open_elements_pop_until_node(
                tree,
                formatting_element,
                true_0 != 0,
            );
            lxb_html_tree_active_formatting_remove_by_node(tree, formatting_element);
            return false_0 != 0;
        }
        let mut common_ancestor: *mut lxb_dom_node_t = *oel_list
            .offset(oel_formatting_idx.wrapping_sub(1 as size_t) as isize);
        let mut bookmark: size_t = formatting_index;
        let mut node_0: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
        let mut last: *mut lxb_dom_node_t = furthest_block;
        let mut node_idx: size_t = furthest_block_idx;
        let mut inner_loop_counter: size_t = 0 as size_t;
        loop {
            inner_loop_counter = inner_loop_counter.wrapping_add(1);
            if php_zend_type_core::value_is_zero(node_idx) {
                return false_0 != 0;
            }
            node_idx = node_idx.wrapping_sub(1);
            node_0 = *oel_list.offset(node_idx as isize);
            if node_0 == formatting_element {
                break;
            }
            let mut afe_node_idx: size_t = 0;
            is = lxb_html_tree_active_formatting_find_by_node_reverse(
                tree,
                node_0,
                &raw mut afe_node_idx,
            );
            if inner_loop_counter > 3 as size_t && is as ::core::ffi::c_int != 0 {
                lxb_html_tree_active_formatting_remove_by_node(tree, node_0);
            } else if is as ::core::ffi::c_int == false_0 {
                lxb_html_tree_open_elements_remove_by_node(tree, node_0);
            } else {
                let mut fake_token: lxb_html_token_t = lxb_html_token_t {
                    begin: ::core::ptr::null::<lxb_char_t>(),
                    end: ::core::ptr::null::<lxb_char_t>(),
                    line: 0,
                    column: 0,
                    text_start: ::core::ptr::null::<lxb_char_t>(),
                    text_end: ::core::ptr::null::<lxb_char_t>(),
                    attr_first: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
                    attr_last: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
                    base_element: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    null_count: 0,
                    tag_id: 0,
                    type_0: 0,
                };
                fake_token.tag_id = (*node_0).local_name as lxb_tag_id_t;
                fake_token.base_element = node_0 as *mut ::core::ffi::c_void;
                element = lxb_html_tree_create_element_for_token(
                    tree,
                    &raw mut fake_token,
                    LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
                );
                if php_zend_type_core::ptr_is_absent(element.is_null()) {
                    *status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                    return false_0 != 0;
                }
                node_0 = element as *mut lxb_dom_node_t;
                let ref mut fresh0 = *afe_list.offset(afe_node_idx as isize);
                *fresh0 = node_0;
                let ref mut fresh1 = *oel_list.offset(node_idx as isize);
                *fresh1 = node_0;
                if last == furthest_block {
                    bookmark = afe_node_idx.wrapping_add(1 as size_t);
                }
                if php_zend_type_core::ptr_is_present((*last).parent.is_null()) {
                    lxb_dom_node_remove_wo_events(last);
                }
                lxb_dom_node_insert_child_wo_events(node_0, last);
                last = node_0;
            }
        }
        if php_zend_type_core::ptr_is_present((*last).parent.is_null()) {
            lxb_dom_node_remove_wo_events(last);
        }
        let mut pos: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
        let mut ipos: lxb_html_tree_insertion_position_t = LXB_HTML_TREE_INSERTION_POSITION_CHILD;
        pos = lxb_html_tree_appropriate_place_inserting_node(
            tree,
            common_ancestor,
            &raw mut ipos,
        );
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            return false_0 != 0;
        }
        lxb_html_tree_insert_node(pos, last, ipos);
        let mut fake_token_0: lxb_html_token_t = lxb_html_token_t {
            begin: ::core::ptr::null::<lxb_char_t>(),
            end: ::core::ptr::null::<lxb_char_t>(),
            line: 0,
            column: 0,
            text_start: ::core::ptr::null::<lxb_char_t>(),
            text_end: ::core::ptr::null::<lxb_char_t>(),
            attr_first: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
            attr_last: ::core::ptr::null_mut::<lxb_html_token_attr_t>(),
            base_element: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            null_count: 0,
            tag_id: 0,
            type_0: 0,
        };
        fake_token_0.tag_id = (*formatting_element).local_name as lxb_tag_id_t;
        fake_token_0.base_element = formatting_element as *mut ::core::ffi::c_void;
        element = lxb_html_tree_create_element_for_token(
            tree,
            &raw mut fake_token_0,
            LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
        );
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            *status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
            return false_0 != 0;
        }
        let mut next: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
        node_0 = (*furthest_block).first_child;
        while php_zend_type_core::ptr_is_present(node_0.is_null()) {
            next = (*node_0).next;
            lxb_dom_node_remove_wo_events(node_0);
            lxb_dom_node_insert_child_wo_events(element as *mut lxb_dom_node_t, node_0);
            node_0 = next;
        }
        node_0 = element as *mut lxb_dom_node_t;
        lxb_dom_node_insert_child_wo_events(furthest_block, node_0);
        lxb_html_tree_active_formatting_remove(tree, formatting_index);
        if bookmark > (*(*tree).active_formatting).length {
            bookmark = (*(*tree).active_formatting).length;
        }
        *status = lxb_html_tree_active_formatting_insert(tree, node_0, bookmark);
        if *status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return false_0 != 0;
        }
        lxb_html_tree_open_elements_remove_by_node(tree, formatting_element);
        lxb_html_tree_open_elements_find_by_node(
            tree,
            furthest_block,
            &raw mut furthest_block_idx,
        );
        *status = lxb_html_tree_open_elements_insert_after(
            tree,
            node_0,
            furthest_block_idx,
        );
        if *status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return false_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_html_integration_point(
    mut node: *mut lxb_dom_node_t,
) -> bool {
    if (*node).ns == LXB_NS_MATH as ::core::ffi::c_int as uintptr_t
        && (*node).local_name
            == LXB_TAG_ANNOTATION_XML as ::core::ffi::c_int as uintptr_t
    {
        let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
        attr = lxb_dom_element_attr_is_exist(
            node as *mut lxb_dom_element_t,
            b"encoding\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t,
            8 as size_t,
        );
        if php_zend_type_core::ptr_is_absent(attr.is_null()) || php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
            return false_0 != 0;
        }
        if (*(*attr).value).length == 9 as size_t
            && lexbor_str_data_casecmp(
                (*(*attr).value).data,
                b"text/html\0" as *const u8 as *const ::core::ffi::c_char
                    as *const lxb_char_t,
            ) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
        if (*(*attr).value).length == 21 as size_t
            && lexbor_str_data_casecmp(
                (*(*attr).value).data,
                b"application/xhtml+xml\0" as *const u8 as *const ::core::ffi::c_char
                    as *const lxb_char_t,
            ) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
        return false_0 != 0;
    }
    if (*node).ns == LXB_NS_SVG as ::core::ffi::c_int as uintptr_t
        && ((*node).local_name
            == LXB_TAG_FOREIGNOBJECT as ::core::ffi::c_int as uintptr_t
            || (*node).local_name == LXB_TAG_DESC as ::core::ffi::c_int as uintptr_t
            || (*node).local_name == LXB_TAG_TITLE as ::core::ffi::c_int as uintptr_t)
    {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adjust_attributes_mathml(
    mut tree: *mut lxb_html_tree_t,
    mut attr: *mut lxb_dom_attr_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = lxb_html_tree_adjust_mathml_attributes(tree, attr, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lxb_html_tree_adjust_foreign_attributes(tree, attr, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tree_adjust_attributes_svg(
    mut tree: *mut lxb_html_tree_t,
    mut attr: *mut lxb_dom_attr_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = lxb_html_tree_adjust_svg_attributes(tree, attr, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lxb_html_tree_adjust_foreign_attributes(tree, attr, ctx);
}
