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
pub struct lxb_dom_document_type {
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
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_html_interface_create(
        document: *mut lxb_html_document_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_html_interface_clone(
        document: *mut lxb_dom_document_t,
        intrfc: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_html_interface_destroy(
        intrfc: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_dom_node_insert_child(to: *mut lxb_dom_node_t, node: *mut lxb_dom_node_t);
    fn lxb_dom_node_simple_walk(
        root: *mut lxb_dom_node_t,
        walker_cb: lxb_dom_node_simple_walker_f,
        ctx: *mut ::core::ffi::c_void,
    );
    fn lxb_dom_node_text_content_set(
        node: *mut lxb_dom_node_t,
        content: *const lxb_char_t,
        len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_document_init(
        document: *mut lxb_dom_document_t,
        owner: *mut lxb_dom_document_t,
        create_interface: lxb_dom_interface_create_f,
        clone_interface: lxb_dom_interface_clone_f,
        destroy_interface: lxb_dom_interface_destroy_f,
        type_0: lxb_dom_document_dtype_t,
        ns: ::core::ffi::c_uint,
    ) -> lxb_status_t;
    fn lxb_dom_document_clean(document: *mut lxb_dom_document_t) -> lxb_status_t;
    fn lxb_dom_document_destroy(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    fn lxb_dom_document_create_element(
        document: *mut lxb_dom_document_t,
        local_name: *const lxb_char_t,
        lname_len: size_t,
        reserved_for_opt: *mut ::core::ffi::c_void,
    ) -> *mut lxb_dom_element_t;
    fn lxb_dom_document_destroy_element(
        element: *mut lxb_dom_element_t,
    ) -> *mut lxb_dom_element_t;
    fn lxb_dom_document_import_node(
        doc: *mut lxb_dom_document_t,
        node: *mut lxb_dom_node_t,
        deep: bool,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_title_element_text(
        title: *mut lxb_html_title_element_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
    fn lxb_html_title_element_strict_text(
        title: *mut lxb_html_title_element_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
    fn lxb_html_parser_create() -> *mut lxb_html_parser_t;
    fn lxb_html_parser_init(parser: *mut lxb_html_parser_t) -> lxb_status_t;
    fn lxb_html_parser_clean(parser: *mut lxb_html_parser_t);
    fn lxb_html_parser_destroy(parser: *mut lxb_html_parser_t) -> *mut lxb_html_parser_t;
    fn lxb_html_parser_unref(parser: *mut lxb_html_parser_t) -> *mut lxb_html_parser_t;
    fn lxb_html_parse_chunk_process(
        parser: *mut lxb_html_parser_t,
        html: *const lxb_char_t,
        size: size_t,
    ) -> lxb_status_t;
    fn lxb_html_parse_chunk_end(parser: *mut lxb_html_parser_t) -> lxb_status_t;
    fn lxb_html_parse_fragment_chunk_begin(
        parser: *mut lxb_html_parser_t,
        document: *mut lxb_html_document_t,
        tag_id: lxb_tag_id_t,
        ns: lxb_ns_id_t,
    ) -> lxb_status_t;
    fn lxb_html_parse_fragment_chunk_process(
        parser: *mut lxb_html_parser_t,
        html: *const lxb_char_t,
        size: size_t,
    ) -> lxb_status_t;
    fn lxb_html_parse_fragment_chunk_end(
        parser: *mut lxb_html_parser_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_html_parse_chunk_prepare(
        parser: *mut lxb_html_parser_t,
        document: *mut lxb_html_document_t,
    ) -> lxb_status_t;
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
pub type lexbor_action_t = ::core::ffi::c_uint;
pub const LEXBOR_ACTION_NEXT: lexbor_action_t = 2;
pub const LEXBOR_ACTION_STOP: lexbor_action_t = 1;
pub const LEXBOR_ACTION_OK: lexbor_action_t = 0;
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
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_node_t = lxb_dom_node;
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
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
pub type lxb_dom_event_target_t = lxb_dom_event_target;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_event_target {
    pub events: *mut ::core::ffi::c_void,
}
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
pub struct lxb_dom_attr_data_t {
    pub entry: lexbor_hash_entry_t,
    pub attr_id: lxb_dom_attr_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_title_element {
    pub element: lxb_html_element_t,
    pub strict_text: *mut lexbor_str_t,
}
pub type lxb_html_title_element_t = lxb_html_title_element;
pub type lxb_dom_node_simple_walker_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_node_t,
        *mut ::core::ffi::c_void,
    ) -> lexbor_action_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_parser_t {
    pub tkz: *mut lxb_html_tokenizer_t,
    pub tree: *mut lxb_html_tree_t,
    pub original_tree: *mut lxb_html_tree_t,
    pub root: *mut lxb_dom_node_t,
    pub form: *mut lxb_dom_node_t,
    pub state: lxb_html_parser_state_t,
    pub status: lxb_status_t,
    pub ref_count: size_t,
}
pub type lxb_html_parser_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_PARSER_STATE_ERROR: lxb_html_parser_state_t = 4;
pub const LXB_HTML_PARSER_STATE_FRAGMENT_PROCESS: lxb_html_parser_state_t = 3;
pub const LXB_HTML_PARSER_STATE_END: lxb_html_parser_state_t = 2;
pub const LXB_HTML_PARSER_STATE_PROCESS: lxb_html_parser_state_t = 1;
pub const LXB_HTML_PARSER_STATE_BEGIN: lxb_html_parser_state_t = 0;
pub const LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE: C2RustUnnamed_3 = 16;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT: C2RustUnnamed_3 = 8;
pub const LXB_HTML_TOKENIZER_OPT_UNDEF: C2RustUnnamed_3 = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_html_document_head_element(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_head_element_t {
    return (*document).head;
}
#[inline]
unsafe extern "C" fn lxb_html_document_body_element(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_body_element_t {
    return (*document).body;
}
#[inline]
unsafe extern "C" fn lxb_html_document_original_ref(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_document_t {
    if (*(document as *mut lxb_dom_node_t)).owner_document
        != &raw mut (*document).dom_document
    {
        return (*(document as *mut lxb_dom_node_t)).owner_document;
    }
    return document as *mut lxb_dom_document_t;
}
#[inline]
unsafe extern "C" fn lxb_html_document_is_original(
    mut document: *mut lxb_html_document_t,
) -> bool {
    return (*(document as *mut lxb_dom_node_t)).owner_document
        == &raw mut (*document).dom_document;
}
#[inline]
unsafe extern "C" fn lxb_html_document_mraw(
    mut document: *mut lxb_html_document_t,
) -> *mut lexbor_mraw_t {
    return (*(document as *mut lxb_dom_document_t)).mraw;
}
#[inline]
unsafe extern "C" fn lxb_html_document_mraw_text(
    mut document: *mut lxb_html_document_t,
) -> *mut lexbor_mraw_t {
    return (*(document as *mut lxb_dom_document_t)).text;
}
#[inline]
unsafe extern "C" fn lxb_html_document_opt_set(
    mut document: *mut lxb_html_document_t,
    mut opt: lxb_html_document_opt_t,
) {
    (*document).opt = opt;
}
#[inline]
unsafe extern "C" fn lxb_html_document_opt(
    mut document: *mut lxb_html_document_t,
) -> lxb_html_document_opt_t {
    return (*document).opt;
}
#[inline]
unsafe extern "C" fn lxb_html_document_create_struct(
    mut document: *mut lxb_html_document_t,
    mut struct_size: size_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*(document as *mut lxb_dom_document_t)).mraw,
        struct_size,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_document_destroy_struct(
    mut document: *mut lxb_html_document_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_free((*(document as *mut lxb_dom_document_t)).mraw, data);
}
#[inline]
unsafe extern "C" fn lxb_html_document_create_element(
    mut document: *mut lxb_html_document_t,
    mut local_name: *const lxb_char_t,
    mut lname_len: size_t,
    mut reserved_for_opt: *mut ::core::ffi::c_void,
) -> *mut lxb_html_element_t {
    return lxb_dom_document_create_element(
        &raw mut (*document).dom_document,
        local_name,
        lname_len,
        reserved_for_opt,
    ) as *mut lxb_html_element_t;
}
#[inline]
unsafe extern "C" fn lxb_html_document_destroy_element(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    return lxb_dom_document_destroy_element(element);
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_keep_duplicate_set(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut keep: bool,
) {
    if keep {
        (*tkz).opt
            |= LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                as lxb_html_tokenizer_opt_t;
    } else {
        (*tkz).opt
            &= !(LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int)
                as lxb_html_tokenizer_opt_t;
    };
}
#[inline]
unsafe extern "C" fn lxb_html_parser_state(
    mut parser: *mut lxb_html_parser_t,
) -> lxb_status_t {
    return (*parser).state as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_html_document_interface_create_handler(
    mut document: *mut lxb_dom_document_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> *mut ::core::ffi::c_void {
    return lxb_html_interface_create(document as *mut lxb_html_document_t, tag_id, ns);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_interface_create(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_document_t {
    let mut status: lxb_status_t = 0;
    let mut doc: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    if php_zend_type_core::ptr_is_present(document.is_null()) {
        doc = lexbor_mraw_calloc(
            lxb_html_document_mraw(document),
            ::core::mem::size_of::<lxb_html_document_t>() as size_t,
        ) as *mut lxb_dom_document_t;
    } else {
        doc = lexbor_calloc(
            1 as size_t,
            ::core::mem::size_of::<lxb_html_document_t>() as size_t,
        ) as *mut lxb_dom_document_t;
    }
    if php_zend_type_core::ptr_is_absent(doc.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_document_t>();
    }
    status = lxb_dom_document_init(
        doc,
        document as *mut lxb_dom_document_t,
        Some(
            lxb_html_document_interface_create_handler
                as unsafe extern "C" fn(
                    *mut lxb_dom_document_t,
                    lxb_tag_id_t,
                    lxb_ns_id_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        Some(
            lxb_html_interface_clone
                as unsafe extern "C" fn(
                    *mut lxb_dom_document_t,
                    *const ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_void,
        ),
        Some(
            lxb_html_interface_destroy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_void,
        ),
        LXB_DOM_DOCUMENT_DTYPE_HTML,
        LXB_NS_HTML as ::core::ffi::c_int as ::core::ffi::c_uint,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_dom_document_destroy(doc);
        return ::core::ptr::null_mut::<lxb_html_document_t>();
    }
    return doc as *mut lxb_html_document_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_interface_destroy(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_document_t {
    let mut doc: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    if php_zend_type_core::ptr_is_absent(document.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_document_t>();
    }
    doc = document as *mut lxb_dom_document_t;
    if (*doc).node.owner_document == doc {
        lxb_html_parser_unref((*doc).parser as *mut lxb_html_parser_t);
    }
    lxb_dom_document_destroy(doc);
    return ::core::ptr::null_mut::<lxb_html_document_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_create() -> *mut lxb_html_document_t {
    return lxb_html_document_interface_create(
        ::core::ptr::null_mut::<lxb_html_document_t>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_clean(
    mut document: *mut lxb_html_document_t,
) {
    (*document).body = ::core::ptr::null_mut::<lxb_html_body_element_t>();
    (*document).head = ::core::ptr::null_mut::<lxb_html_head_element_t>();
    (*document).iframe_srcdoc = NULL;
    (*document).ready_state = LXB_HTML_DOCUMENT_READY_STATE_UNDEF;
    lxb_dom_document_clean(document as *mut lxb_dom_document_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_destroy(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_document_t {
    return lxb_html_document_interface_destroy(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse(
    mut document: *mut lxb_html_document_t,
    mut html: *const lxb_char_t,
    mut size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut doc: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    let mut opt: lxb_html_document_opt_t = 0;
    if (*document).ready_state as ::core::ffi::c_uint
        != LXB_HTML_DOCUMENT_READY_STATE_UNDEF as ::core::ffi::c_int
            as ::core::ffi::c_uint
        && (*document).ready_state as ::core::ffi::c_uint
            != LXB_HTML_DOCUMENT_READY_STATE_LOADING as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        lxb_html_document_clean(document);
    }
    opt = (*document).opt;
    doc = document as *mut lxb_dom_document_t;
    status = lxb_html_document_parser_prepare(document);
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        status = lxb_html_parse_chunk_prepare(
            (*doc).parser as *mut lxb_html_parser_t,
            document,
        );
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            status = lxb_html_parse_chunk_process(
                (*doc).parser as *mut lxb_html_parser_t,
                html,
                size,
            );
            if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                (*document).opt = opt;
                return lxb_html_parse_chunk_end((*doc).parser as *mut lxb_html_parser_t);
            }
        }
    }
    (*document).opt = opt;
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_chunk_begin(
    mut document: *mut lxb_html_document_t,
) -> lxb_status_t {
    if (*document).ready_state as ::core::ffi::c_uint
        != LXB_HTML_DOCUMENT_READY_STATE_UNDEF as ::core::ffi::c_int
            as ::core::ffi::c_uint
        && (*document).ready_state as ::core::ffi::c_uint
            != LXB_HTML_DOCUMENT_READY_STATE_LOADING as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        lxb_html_document_clean(document);
    }
    let mut status: lxb_status_t = lxb_html_document_parser_prepare(document);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lxb_html_parse_chunk_prepare(
        (*document).dom_document.parser as *mut lxb_html_parser_t,
        document,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_chunk(
    mut document: *mut lxb_html_document_t,
    mut html: *const lxb_char_t,
    mut size: size_t,
) -> lxb_status_t {
    return lxb_html_parse_chunk_process(
        (*document).dom_document.parser as *mut lxb_html_parser_t,
        html,
        size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_chunk_end(
    mut document: *mut lxb_html_document_t,
) -> lxb_status_t {
    return lxb_html_parse_chunk_end(
        (*document).dom_document.parser as *mut lxb_html_parser_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_fragment(
    mut document: *mut lxb_html_document_t,
    mut element: *mut lxb_dom_element_t,
    mut html: *const lxb_char_t,
    mut size: size_t,
) -> *mut lxb_dom_node_t {
    let mut status: lxb_status_t = 0;
    let mut parser: *mut lxb_html_parser_t = ::core::ptr::null_mut::<
        lxb_html_parser_t,
    >();
    let mut opt: lxb_html_document_opt_t = (*document).opt;
    status = lxb_html_document_parser_prepare(document);
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        parser = (*document).dom_document.parser as *mut lxb_html_parser_t;
        status = lxb_html_parse_fragment_chunk_begin(
            parser,
            document,
            (*element).node.local_name as lxb_tag_id_t,
            (*element).node.ns as lxb_ns_id_t,
        );
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            status = lxb_html_parse_fragment_chunk_process(parser, html, size);
            if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                (*document).opt = opt;
                return lxb_html_parse_fragment_chunk_end(parser);
            }
        }
    }
    (*document).opt = opt;
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_fragment_chunk_begin(
    mut document: *mut lxb_html_document_t,
    mut element: *mut lxb_dom_element_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut parser: *mut lxb_html_parser_t = ::core::ptr::null_mut::<
        lxb_html_parser_t,
    >();
    status = lxb_html_document_parser_prepare(document);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    parser = (*document).dom_document.parser as *mut lxb_html_parser_t;
    return lxb_html_parse_fragment_chunk_begin(
        parser,
        document,
        (*element).node.local_name as lxb_tag_id_t,
        (*element).node.ns as lxb_ns_id_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_fragment_chunk(
    mut document: *mut lxb_html_document_t,
    mut html: *const lxb_char_t,
    mut size: size_t,
) -> lxb_status_t {
    return lxb_html_parse_fragment_chunk_process(
        (*document).dom_document.parser as *mut lxb_html_parser_t,
        html,
        size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_parse_fragment_chunk_end(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_node_t {
    return lxb_html_parse_fragment_chunk_end(
        (*document).dom_document.parser as *mut lxb_html_parser_t,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_document_parser_prepare(
    mut document: *mut lxb_html_document_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut doc: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    let mut parser: *mut lxb_html_parser_t = ::core::ptr::null_mut::<
        lxb_html_parser_t,
    >();
    doc = document as *mut lxb_dom_document_t;
    if php_zend_type_core::ptr_is_absent((*doc).parser.is_null()) {
        (*doc).parser = lxb_html_parser_create() as *mut ::core::ffi::c_void;
        status = lxb_html_parser_init((*doc).parser as *mut lxb_html_parser_t);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            (*doc).parser = lxb_html_parser_destroy(
                (*doc).parser as *mut lxb_html_parser_t,
            ) as *mut ::core::ffi::c_void;
            return status;
        }
        parser = (*doc).parser as *mut lxb_html_parser_t;
        lxb_html_tokenizer_keep_duplicate_set((*parser).tkz, true_0 != 0);
    } else if lxb_html_parser_state((*doc).parser as *mut lxb_html_parser_t)
        != LXB_HTML_PARSER_STATE_BEGIN as ::core::ffi::c_int as lxb_status_t
    {
        lxb_html_parser_clean((*doc).parser as *mut lxb_html_parser_t);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_title(
    mut document: *mut lxb_html_document_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut title: *mut lxb_html_title_element_t = ::core::ptr::null_mut::<
        lxb_html_title_element_t,
    >();
    lxb_dom_node_simple_walk(
        document as *mut lxb_dom_node_t,
        Some(
            lxb_html_document_title_walker
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut title as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_absent(title.is_null()) {
        return ::core::ptr::null::<lxb_char_t>();
    }
    return lxb_html_title_element_strict_text(title, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_title_set(
    mut document: *mut lxb_html_document_t,
    mut title: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent((*document).head.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    let mut el_title: *mut lxb_html_title_element_t = ::core::ptr::null_mut::<
        lxb_html_title_element_t,
    >();
    lxb_dom_node_simple_walk(
        document as *mut lxb_dom_node_t,
        Some(
            lxb_html_document_title_walker
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut el_title as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_absent(el_title.is_null()) {
        el_title = lxb_html_document_create_element(
            document,
            b"title\0" as *const u8 as *const ::core::ffi::c_char as *const lxb_char_t,
            5 as size_t,
            NULL,
        ) as *mut ::core::ffi::c_void as *mut lxb_html_title_element_t;
        if php_zend_type_core::ptr_is_absent(el_title.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        lxb_dom_node_insert_child(
            (*document).head as *mut lxb_dom_node_t,
            el_title as *mut lxb_dom_node_t,
        );
    }
    status = lxb_dom_node_text_content_set(el_title as *mut lxb_dom_node_t, title, len);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_html_document_destroy_element(&raw mut (*el_title).element.element);
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_title_raw(
    mut document: *mut lxb_html_document_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut title: *mut lxb_html_title_element_t = ::core::ptr::null_mut::<
        lxb_html_title_element_t,
    >();
    lxb_dom_node_simple_walk(
        document as *mut lxb_dom_node_t,
        Some(
            lxb_html_document_title_walker
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut title as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_absent(title.is_null()) {
        return ::core::ptr::null::<lxb_char_t>();
    }
    return lxb_html_title_element_text(title, len);
}
unsafe extern "C" fn lxb_html_document_title_walker(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).local_name == LXB_TAG_TITLE as ::core::ffi::c_int as uintptr_t
        && (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
    {
        let ref mut fresh0 = *(ctx as *mut *mut ::core::ffi::c_void);
        *fresh0 = node as *mut ::core::ffi::c_void;
        return LEXBOR_ACTION_STOP;
    }
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_import_node(
    mut doc: *mut lxb_html_document_t,
    mut node: *mut lxb_dom_node_t,
    mut deep: bool,
) -> *mut lxb_dom_node_t {
    return lxb_dom_document_import_node(&raw mut (*doc).dom_document, node, deep);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_head_element_noi(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_head_element_t {
    return lxb_html_document_head_element(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_body_element_noi(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_body_element_t {
    return lxb_html_document_body_element(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_original_ref_noi(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_dom_document_t {
    return lxb_html_document_original_ref(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_is_original_noi(
    mut document: *mut lxb_html_document_t,
) -> bool {
    return lxb_html_document_is_original(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_mraw_noi(
    mut document: *mut lxb_html_document_t,
) -> *mut lexbor_mraw_t {
    return lxb_html_document_mraw(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_mraw_text_noi(
    mut document: *mut lxb_html_document_t,
) -> *mut lexbor_mraw_t {
    return lxb_html_document_mraw_text(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_opt_set_noi(
    mut document: *mut lxb_html_document_t,
    mut opt: lxb_html_document_opt_t,
) {
    lxb_html_document_opt_set(document, opt);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_opt_noi(
    mut document: *mut lxb_html_document_t,
) -> lxb_html_document_opt_t {
    return lxb_html_document_opt(document);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_create_struct_noi(
    mut document: *mut lxb_html_document_t,
    mut struct_size: size_t,
) -> *mut ::core::ffi::c_void {
    return lxb_html_document_create_struct(document, struct_size);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_destroy_struct_noi(
    mut document: *mut lxb_html_document_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return lxb_html_document_destroy_struct(document, data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_create_element_noi(
    mut document: *mut lxb_html_document_t,
    mut local_name: *const lxb_char_t,
    mut lname_len: size_t,
    mut reserved_for_opt: *mut ::core::ffi::c_void,
) -> *mut lxb_html_element_t {
    return lxb_html_document_create_element(
        document,
        local_name,
        lname_len,
        reserved_for_opt,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_document_destroy_element_noi(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    return lxb_html_document_destroy_element(element);
}
