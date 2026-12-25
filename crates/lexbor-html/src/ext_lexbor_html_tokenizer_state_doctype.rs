#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct lxb_html_tree {
    pub _unused: [u8; 0],
}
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
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_data_ncasecmp_first(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        sec_size: size_t,
    ) -> *const lxb_char_t;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lxb_dom_attr_data_by_id(
        hash: *mut lexbor_hash_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_html_token_attr_append(
        token: *mut lxb_html_token_t,
        dobj: *mut lexbor_dobject_t,
    ) -> *mut lxb_html_token_attr_t;
    fn lxb_html_token_attr_delete(
        token: *mut lxb_html_token_t,
        attr: *mut lxb_html_token_attr_t,
        dobj: *mut lexbor_dobject_t,
    );
    fn lxb_html_tokenizer_error_add(
        parse_errors: *mut lexbor_array_obj_t,
        pos: *const lxb_char_t,
        id: lxb_html_tokenizer_error_id_t,
    ) -> *mut lxb_html_tokenizer_error_t;
    fn lxb_html_tokenizer_attr_last_duplicate(tkz: *mut lxb_html_tokenizer_t);
    fn lxb_html_tokenizer_validate_close_tag(tkz: *mut lxb_html_tokenizer_t);
    fn lxb_html_tokenizer_state_data_before(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    fn lxb_html_tokenizer_state_cr(
        tkz: *mut lxb_html_tokenizer_t,
        data: *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> *const lxb_char_t;
    static lexbor_str_res_ansi_replacement_character: [lxb_char_t; 4];
    fn lxb_dom_attr_local_name_append(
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
pub struct lexbor_sbst_entry_static_t {
    pub key: lxb_char_t,
    pub value: [lxb_char_t; 6],
    pub value_len: ::core::ffi::c_uchar,
    pub left: ::core::ffi::c_ushort,
    pub right: ::core::ffi::c_ushort,
    pub next: ::core::ffi::c_ushort,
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
pub type lxb_tag_id_t = uintptr_t;
pub type lxb_html_tree_t = lxb_html_tree;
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
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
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
pub type lxb_dom_attr_id_t = uintptr_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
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
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_2 = 37;
pub const LXB_DOM_ATTR_WIDTH: C2RustUnnamed_2 = 36;
pub const LXB_DOM_ATTR_TYPE: C2RustUnnamed_2 = 35;
pub const LXB_DOM_ATTR_TITLE: C2RustUnnamed_2 = 34;
pub const LXB_DOM_ATTR_SYSTEM: C2RustUnnamed_2 = 33;
pub const LXB_DOM_ATTR_STYLE: C2RustUnnamed_2 = 32;
pub const LXB_DOM_ATTR_SRC: C2RustUnnamed_2 = 31;
pub const LXB_DOM_ATTR_SLOT: C2RustUnnamed_2 = 30;
pub const LXB_DOM_ATTR_SIZE: C2RustUnnamed_2 = 29;
pub const LXB_DOM_ATTR_SELECTED: C2RustUnnamed_2 = 28;
pub const LXB_DOM_ATTR_SCHEME: C2RustUnnamed_2 = 27;
pub const LXB_DOM_ATTR_REQUIRED: C2RustUnnamed_2 = 26;
pub const LXB_DOM_ATTR_READONLY: C2RustUnnamed_2 = 25;
pub const LXB_DOM_ATTR_PUBLIC: C2RustUnnamed_2 = 24;
pub const LXB_DOM_ATTR_POOL: C2RustUnnamed_2 = 23;
pub const LXB_DOM_ATTR_PLACEHOLDER: C2RustUnnamed_2 = 22;
pub const LXB_DOM_ATTR_MULTIPLE: C2RustUnnamed_2 = 21;
pub const LXB_DOM_ATTR_MAXLENGTH: C2RustUnnamed_2 = 20;
pub const LXB_DOM_ATTR_IS: C2RustUnnamed_2 = 19;
pub const LXB_DOM_ATTR_ID: C2RustUnnamed_2 = 18;
pub const LXB_DOM_ATTR_HTTP_EQUIV: C2RustUnnamed_2 = 17;
pub const LXB_DOM_ATTR_HTML: C2RustUnnamed_2 = 16;
pub const LXB_DOM_ATTR_HREF: C2RustUnnamed_2 = 15;
pub const LXB_DOM_ATTR_HOVER: C2RustUnnamed_2 = 14;
pub const LXB_DOM_ATTR_HEIGHT: C2RustUnnamed_2 = 13;
pub const LXB_DOM_ATTR_FOR: C2RustUnnamed_2 = 12;
pub const LXB_DOM_ATTR_FOCUS: C2RustUnnamed_2 = 11;
pub const LXB_DOM_ATTR_FACE: C2RustUnnamed_2 = 10;
pub const LXB_DOM_ATTR_DISABLED: C2RustUnnamed_2 = 9;
pub const LXB_DOM_ATTR_DIR: C2RustUnnamed_2 = 8;
pub const LXB_DOM_ATTR_CONTENT: C2RustUnnamed_2 = 7;
pub const LXB_DOM_ATTR_COLOR: C2RustUnnamed_2 = 6;
pub const LXB_DOM_ATTR_CLASS: C2RustUnnamed_2 = 5;
pub const LXB_DOM_ATTR_CHECKED: C2RustUnnamed_2 = 4;
pub const LXB_DOM_ATTR_CHARSET: C2RustUnnamed_2 = 3;
pub const LXB_DOM_ATTR_ALT: C2RustUnnamed_2 = 2;
pub const LXB_DOM_ATTR_ACTIVE: C2RustUnnamed_2 = 1;
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_2 = 0;
pub type lxb_html_token_attr_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_ATTR_TYPE_VALUE_NULL: lxb_html_token_attr_type = 2;
pub const LXB_HTML_TOKEN_ATTR_TYPE_NAME_NULL: lxb_html_token_attr_type = 1;
pub const LXB_HTML_TOKEN_ATTR_TYPE_UNDEF: lxb_html_token_attr_type = 0;
pub type lxb_html_token_type = ::core::ffi::c_uint;
pub const LXB_HTML_TOKEN_TYPE_DONE: lxb_html_token_type = 8;
pub const LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS: lxb_html_token_type = 4;
pub const LXB_HTML_TOKEN_TYPE_CLOSE_SELF: lxb_html_token_type = 2;
pub const LXB_HTML_TOKEN_TYPE_CLOSE: lxb_html_token_type = 1;
pub const LXB_HTML_TOKEN_TYPE_OPEN: lxb_html_token_type = 0;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE: C2RustUnnamed_3 = 16;
pub const LXB_HTML_TOKENIZER_OPT_VALIDATE_INPUT: C2RustUnnamed_3 = 8;
pub const LXB_HTML_TOKENIZER_OPT_UNDEF: C2RustUnnamed_3 = 0;
pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
pub const LXB_HTML_TOKENIZER_ERROR_LAST_ENTRY: lxb_html_tokenizer_error_id_t = 49;
pub const LXB_HTML_TOKENIZER_ERROR_UNNACHRE: lxb_html_tokenizer_error_id_t = 48;
pub const LXB_HTML_TOKENIZER_ERROR_UNSOINTA: lxb_html_tokenizer_error_id_t = 47;
pub const LXB_HTML_TOKENIZER_ERROR_UNQUMAINOFTANA: lxb_html_tokenizer_error_id_t = 46;
pub const LXB_HTML_TOKENIZER_ERROR_UNNUCH: lxb_html_tokenizer_error_id_t = 45;
pub const LXB_HTML_TOKENIZER_ERROR_UNEQSIBEATNA: lxb_html_tokenizer_error_id_t = 44;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINUNATVA: lxb_html_tokenizer_error_id_t = 43;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHINATNA: lxb_html_tokenizer_error_id_t = 42;
pub const LXB_HTML_TOKENIZER_ERROR_UNCHAFDOSYID: lxb_html_tokenizer_error_id_t = 41;
pub const LXB_HTML_TOKENIZER_ERROR_SUININST: lxb_html_tokenizer_error_id_t = 40;
pub const LXB_HTML_TOKENIZER_ERROR_SUCHRE: lxb_html_tokenizer_error_id_t = 39;
pub const LXB_HTML_TOKENIZER_ERROR_NUCHRE: lxb_html_tokenizer_error_id_t = 38;
pub const LXB_HTML_TOKENIZER_ERROR_NOVOHTELSTTAWITRSO: lxb_html_tokenizer_error_id_t = 37;
pub const LXB_HTML_TOKENIZER_ERROR_NOININST: lxb_html_tokenizer_error_id_t = 36;
pub const LXB_HTML_TOKENIZER_ERROR_NOCHRE: lxb_html_tokenizer_error_id_t = 35;
pub const LXB_HTML_TOKENIZER_ERROR_NECO: lxb_html_tokenizer_error_id_t = 34;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID: lxb_html_tokenizer_error_id_t = 33;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEAT: lxb_html_tokenizer_error_id_t = 32;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHBEDONA: lxb_html_tokenizer_error_id_t = 31;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE: lxb_html_tokenizer_error_id_t = 30;
pub const LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE: lxb_html_tokenizer_error_id_t = 29;
pub const LXB_HTML_TOKENIZER_ERROR_MISEAFCHRE: lxb_html_tokenizer_error_id_t = 28;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID: lxb_html_tokenizer_error_id_t = 27;
pub const LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID: lxb_html_tokenizer_error_id_t = 26;
pub const LXB_HTML_TOKENIZER_ERROR_MIENTANA: lxb_html_tokenizer_error_id_t = 25;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOSYID: lxb_html_tokenizer_error_id_t = 24;
pub const LXB_HTML_TOKENIZER_ERROR_MIDOPUID: lxb_html_tokenizer_error_id_t = 23;
pub const LXB_HTML_TOKENIZER_ERROR_MIDONA: lxb_html_tokenizer_error_id_t = 22;
pub const LXB_HTML_TOKENIZER_ERROR_MIATVA: lxb_html_tokenizer_error_id_t = 21;
pub const LXB_HTML_TOKENIZER_ERROR_INFICHOFTANA: lxb_html_tokenizer_error_id_t = 20;
pub const LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA: lxb_html_tokenizer_error_id_t = 19;
pub const LXB_HTML_TOKENIZER_ERROR_INOPCO: lxb_html_tokenizer_error_id_t = 18;
pub const LXB_HTML_TOKENIZER_ERROR_INCLCO: lxb_html_tokenizer_error_id_t = 17;
pub const LXB_HTML_TOKENIZER_ERROR_EOINTA: lxb_html_tokenizer_error_id_t = 16;
pub const LXB_HTML_TOKENIZER_ERROR_EOINSCHTCOLITE: lxb_html_tokenizer_error_id_t = 15;
pub const LXB_HTML_TOKENIZER_ERROR_EOINDO: lxb_html_tokenizer_error_id_t = 14;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCO: lxb_html_tokenizer_error_id_t = 13;
pub const LXB_HTML_TOKENIZER_ERROR_EOINCD: lxb_html_tokenizer_error_id_t = 12;
pub const LXB_HTML_TOKENIZER_ERROR_EOBETANA: lxb_html_tokenizer_error_id_t = 11;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWITRSO: lxb_html_tokenizer_error_id_t = 10;
pub const LXB_HTML_TOKENIZER_ERROR_DUAT: lxb_html_tokenizer_error_id_t = 9;
pub const LXB_HTML_TOKENIZER_ERROR_ENTAWIAT: lxb_html_tokenizer_error_id_t = 8;
pub const LXB_HTML_TOKENIZER_ERROR_COCHRE: lxb_html_tokenizer_error_id_t = 7;
pub const LXB_HTML_TOKENIZER_ERROR_COCHININST: lxb_html_tokenizer_error_id_t = 6;
pub const LXB_HTML_TOKENIZER_ERROR_CHREOUUNRA: lxb_html_tokenizer_error_id_t = 5;
pub const LXB_HTML_TOKENIZER_ERROR_CDINHTCO: lxb_html_tokenizer_error_id_t = 4;
pub const LXB_HTML_TOKENIZER_ERROR_ABOFDIINNUCHRE: lxb_html_tokenizer_error_id_t = 3;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOSYID: lxb_html_tokenizer_error_id_t = 2;
pub const LXB_HTML_TOKENIZER_ERROR_ABDOPUID: lxb_html_tokenizer_error_id_t = 1;
pub const LXB_HTML_TOKENIZER_ERROR_ABCLOFEMCO: lxb_html_tokenizer_error_id_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tokenizer_error_t {
    pub pos: *const lxb_char_t,
    pub id: lxb_html_tokenizer_error_id_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_html_token_clean(mut token: *mut lxb_html_token_t) {
    memset(
        token as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_html_token_t>() as size_t,
    );
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_temp_realloc(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut size: size_t,
) -> lxb_status_t {
    let mut length: size_t = (*tkz).pos.offset_from((*tkz).start) as ::core::ffi::c_long
        as size_t;
    let mut new_size: size_t = ((*tkz).end.offset_from((*tkz).start)
        as ::core::ffi::c_long as size_t)
        .wrapping_add(size)
        .wrapping_add(4096 as size_t);
    (*tkz).start = lexbor_realloc((*tkz).start as *mut ::core::ffi::c_void, new_size)
        as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*tkz).start.is_null()) {
        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return (*tkz).status;
    }
    (*tkz).pos = (*tkz).start.offset(length as isize);
    (*tkz).end = (*tkz).start.offset(new_size as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_temp_append_data(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
) -> lxb_status_t {
    let mut size: size_t = data.offset_from((*tkz).begin) as ::core::ffi::c_long
        as size_t;
    if (*tkz).pos.offset(size as isize) > (*tkz).end as *mut lxb_char_t {
        if lxb_html_tokenizer_temp_realloc(tkz, size) != 0 {
            return (*tkz).status;
        }
    }
    (*tkz).pos = (memcpy(
        (*tkz).pos as *mut ::core::ffi::c_void,
        (*tkz).begin as *const ::core::ffi::c_void,
        size,
    ) as *mut lxb_char_t)
        .offset(size as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_html_tokenizer_temp_append(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut size: size_t,
) -> lxb_status_t {
    if (*tkz).pos.offset(size as isize) > (*tkz).end as *mut lxb_char_t {
        if lxb_html_tokenizer_temp_realloc(tkz, size) != 0 {
            return (*tkz).status;
        }
    }
    (*tkz).pos = (memcpy(
        (*tkz).pos as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        size,
    ) as *mut lxb_char_t)
        .offset(size as isize);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_tokenizer_state_doctype_before(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if (*tkz).is_eof as ::core::ffi::c_int == false_0 {
        (*(*tkz).token).end = data;
    } else {
        (*(*tkz).token).end = (*tkz).last;
    }
    (*(*tkz).token).tag_id = LXB_TAG__EM_DOCTYPE as ::core::ffi::c_int as lxb_tag_id_t;
    return lxb_html_tokenizer_state_doctype(tkz, data, end);
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block_23: u64;
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => {
            data = data.offset(1);
            current_block_23 = 11042950489265723346;
        }
        62 => {
            current_block_23 = 11042950489265723346;
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
            current_block_23 = 3473396220534792688;
        }
        _ => {
            current_block_23 = 3473396220534792688;
        }
    }
    match current_block_23 {
        3473396220534792688 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHBEDONA,
            );
        }
        _ => {}
    }
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_before_name
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_before_name(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    while data != end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {}
            0 => {
                if (*tkz).is_eof {
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*tkz).last,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
                if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                (*tkz).pos = (*tkz).start;
                (*(*(*tkz).token).attr_last).name_begin = data;
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_NAME_NULL as ::core::ffi::c_int;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_name
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_MIDONA,
                );
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
                if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                (*tkz).pos = (*tkz).start;
                (*(*(*tkz).token).attr_last).name_begin = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_name
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data;
            }
        }
        data = data.offset(1);
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_name(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    (*tkz).begin = data;
    while data != end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut data_0: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
                    lxb_dom_attr_data_t,
                >();
                data_0 = lxb_dom_attr_local_name_append(
                    (*tkz).attrs,
                    (*tkz).start,
                    (*tkz).pos.offset_from((*tkz).start) as ::core::ffi::c_long as size_t,
                );
                if php_zend_type_core::ptr_is_absent(data_0.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                (*(*(*tkz).token).attr_last).name = data_0;
                (*(*(*tkz).token).attr_last).name_end = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_name
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut data_1: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
                    lxb_dom_attr_data_t,
                >();
                data_1 = lxb_dom_attr_local_name_append(
                    (*tkz).attrs,
                    (*tkz).start,
                    (*tkz).pos.offset_from((*tkz).start) as ::core::ffi::c_long as size_t,
                );
                if php_zend_type_core::ptr_is_absent(data_1.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                (*(*(*tkz).token).attr_last).name = data_1;
                (*(*(*tkz).token).attr_last).name_end = data;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            0 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                if (*tkz).is_eof {
                    (*(*(*tkz).token).attr_last).name_end = (*tkz).last;
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*(*(*tkz).token).attr_last).name_end,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    let mut data_2: *mut lxb_dom_attr_data_t = ::core::ptr::null_mut::<
                        lxb_dom_attr_data_t,
                    >();
                    data_2 = lxb_dom_attr_local_name_append(
                        (*tkz).attrs,
                        (*tkz).start,
                        (*tkz).pos.offset_from((*tkz).start) as ::core::ffi::c_long
                            as size_t,
                    );
                    if php_zend_type_core::ptr_is_absent(data_2.is_null()) {
                        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                            as ::core::ffi::c_int as lxb_status_t;
                        return end;
                    }
                    (*(*(*tkz).token).attr_last).name = data_2;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_NAME_NULL as ::core::ffi::c_int;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
        return end;
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_name(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    let mut attr_data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    while data != end {
        's_360: {
            match *data as ::core::ffi::c_int {
                9 | 10 | 12 | 13 | 32 => {
                    break 's_360;
                }
                62 => {
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_data_before
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return data.offset(1 as ::core::ffi::c_int as isize);
                }
                0 => {
                    if (*tkz).is_eof {
                        lxb_html_tokenizer_error_add(
                            (*tkz).parse_errors,
                            (*tkz).last,
                            LXB_HTML_TOKENIZER_ERROR_EOINDO,
                        );
                        (*(*tkz).token).type_0
                            |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                        if (*tkz).opt
                            & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                                as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                        {
                            lxb_html_tokenizer_attr_last_duplicate(tkz);
                        }
                        if (*(*tkz).token).type_0 as ::core::ffi::c_int
                            & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                        {
                            lxb_html_tokenizer_validate_close_tag(tkz);
                        }
                        (*tkz).token = (*tkz)
                            .callback_token_done
                            .expect(
                                "non-null function pointer",
                            )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                        if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                            if (*tkz).status
                                == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            return end;
                        }
                        lxb_html_token_clean((*tkz).token);
                        (*tkz).pos = (*tkz).start;
                        return end;
                    }
                }
                _ => {}
            }
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return end;
            }
            (*tkz).pos = (*tkz).start;
            (*(*(*tkz).token).attr_last).name_begin = data;
            if data.offset(6 as ::core::ffi::c_int as isize) > end {
                if *data as ::core::ffi::c_int == 0x50 as ::core::ffi::c_int
                    || *data as ::core::ffi::c_int == 0x70 as ::core::ffi::c_int
                {
                    (*tkz).markup = b"PUBLIC\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t;
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_doctype_after_name_public
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
                if *data as ::core::ffi::c_int == 0x53 as ::core::ffi::c_int
                    || *data as ::core::ffi::c_int == 0x73 as ::core::ffi::c_int
                {
                    (*tkz).markup = b"SYSTEM\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t;
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_doctype_after_name_system
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
            } else if lexbor_str_data_ncasecmp(
                b"PUBLIC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                data,
                6 as size_t,
            ) {
                (*(*(*tkz).token).attr_last).name_end = data
                    .offset(6 as ::core::ffi::c_int as isize);
                attr_data = lxb_dom_attr_data_by_id(
                    (*tkz).attrs,
                    LXB_DOM_ATTR_PUBLIC as ::core::ffi::c_int as lxb_dom_attr_id_t,
                );
                if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                    return end;
                }
                (*(*(*tkz).token).attr_last).name = attr_data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_public_keyword
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(6 as ::core::ffi::c_int as isize);
            } else if lexbor_str_data_ncasecmp(
                b"SYSTEM\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                data,
                6 as size_t,
            ) {
                (*(*(*tkz).token).attr_last).name_end = data
                    .offset(6 as ::core::ffi::c_int as isize);
                attr_data = lxb_dom_attr_data_by_id(
                    (*tkz).attrs,
                    LXB_DOM_ATTR_SYSTEM as ::core::ffi::c_int as lxb_dom_attr_id_t,
                );
                if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                    return end;
                }
                (*(*(*tkz).token).attr_last).name = attr_data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_system_keyword
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(6 as ::core::ffi::c_int as isize);
            }
            lxb_html_token_attr_delete((*tkz).token, attr, (*tkz).dobj_token_attr);
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA,
            );
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_bogus
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data;
        }
        data = data.offset(1);
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_name_public(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut pos: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut attr_data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    pos = lexbor_str_data_ncasecmp_first(
        (*tkz).markup,
        data,
        end.offset_from(data) as ::core::ffi::c_long as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        lxb_html_token_attr_delete(
            (*tkz).token,
            (*(*tkz).token).attr_last,
            (*tkz).dobj_token_attr,
        );
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            data,
            LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA,
        );
        (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
        (*tkz).state = Some(
            lxb_html_tokenizer_state_doctype_bogus
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ) as lxb_html_tokenizer_state_f;
        return data;
    }
    if *pos as ::core::ffi::c_int == '\0' as i32 {
        pos = data
            .offset(pos.offset_from((*tkz).markup) as ::core::ffi::c_long as isize);
        (*(*(*tkz).token).attr_last).name_end = pos;
        attr_data = lxb_dom_attr_data_by_id(
            (*tkz).attrs,
            LXB_DOM_ATTR_PUBLIC as ::core::ffi::c_int as lxb_dom_attr_id_t,
        );
        if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            return end;
        }
        (*(*(*tkz).token).attr_last).name = attr_data;
        (*tkz).state = Some(
            lxb_html_tokenizer_state_doctype_after_public_keyword
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ) as lxb_html_tokenizer_state_f;
        return pos.offset(1 as ::core::ffi::c_int as isize);
    }
    (*tkz).markup = pos;
    return end;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_name_system(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut pos: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut attr_data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    pos = lexbor_str_data_ncasecmp_first(
        (*tkz).markup,
        data,
        end.offset_from(data) as ::core::ffi::c_long as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        lxb_html_token_attr_delete(
            (*tkz).token,
            (*(*tkz).token).attr_last,
            (*tkz).dobj_token_attr,
        );
        lxb_html_tokenizer_error_add(
            (*tkz).parse_errors,
            data,
            LXB_HTML_TOKENIZER_ERROR_INCHSEAFDONA,
        );
        (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
        (*tkz).state = Some(
            lxb_html_tokenizer_state_doctype_bogus
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ) as lxb_html_tokenizer_state_f;
        return data;
    }
    if *pos as ::core::ffi::c_int == '\0' as i32 {
        pos = data
            .offset(pos.offset_from((*tkz).markup) as ::core::ffi::c_long as isize);
        (*(*(*tkz).token).attr_last).name_end = pos;
        attr_data = lxb_dom_attr_data_by_id(
            (*tkz).attrs,
            LXB_DOM_ATTR_SYSTEM as ::core::ffi::c_int as lxb_dom_attr_id_t,
        );
        if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            return end;
        }
        (*(*(*tkz).token).attr_last).name = attr_data;
        (*tkz).state = Some(
            lxb_html_tokenizer_state_doctype_after_system_keyword
                as unsafe extern "C" fn(
                    *mut lxb_html_tokenizer_t,
                    *const lxb_char_t,
                    *const lxb_char_t,
                ) -> *const lxb_char_t,
        ) as lxb_html_tokenizer_state_f;
        return pos.offset(1 as ::core::ffi::c_int as isize);
    }
    (*tkz).markup = pos;
    return end;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_public_keyword(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_before_public_identifier
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        34 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE,
            );
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_public_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        39 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHAFDOPUKE,
            );
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_public_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        62 => {
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIDOPUID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID,
    );
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_before_public_identifier(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block_47: u64;
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => {
            current_block_47 = 11743904203796629665;
        }
        34 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_public_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            current_block_47 = 11743904203796629665;
        }
        39 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_public_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            current_block_47 = 11743904203796629665;
        }
        62 => {
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIDOPUID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            current_block_47 = 11743904203796629665;
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
            current_block_47 = 459104737412379174;
        }
        _ => {
            current_block_47 = 459104737412379174;
        }
    }
    match current_block_47 {
        11743904203796629665 => {}
        _ => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIQUBEDOPUID,
            );
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_bogus
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data;
        }
    }
    return data.offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_public_identifier_double_quoted(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if (*(*(*tkz).token).attr_last).value_begin.is_null()
        && (*tkz).is_eof as ::core::ffi::c_int == false_0
    {
        (*tkz).pos = (*tkz).start;
        (*(*(*tkz).token).attr_last).value_begin = data;
    }
    (*tkz).begin = data;
    while data != end {
        match *data as ::core::ffi::c_int {
            34 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr).value_size,
                );
                *(*attr).value.offset((*attr).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_public_identifier
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_ABDOPUID,
                );
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr_0: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr_0).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr_0).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr_0).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr_0).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr_0).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr_0).value_size,
                );
                *(*attr_0).value.offset((*attr_0).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            13 => {
                data = data.offset(1);
                if data >= end {
                    if lxb_html_tokenizer_temp_append_data(
                        tkz,
                        data.offset(-(1 as ::core::ffi::c_int as isize)),
                    ) != 0
                    {
                        return end;
                    }
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_cr
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    (*tkz).state_return = Some(
                        lxb_html_tokenizer_state_doctype_public_identifier_double_quoted
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if *data as ::core::ffi::c_int != 0xa as ::core::ffi::c_int {
                    (*tkz).begin = data;
                    data = data.offset(-1);
                }
            }
            0 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                if (*tkz).is_eof {
                    (*(*(*tkz).token).attr_last).value_end = (*tkz).last;
                    if (*(*(*tkz).token).attr_last).value_begin.is_null() {
                        (*tkz).pos = (*tkz).start;
                        (*(*(*tkz).token).attr_last).value_begin = (*(*(*tkz).token)
                            .attr_last)
                            .value_end;
                    }
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*(*(*tkz).token).attr_last).value_end,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    let mut attr_1: *mut lxb_html_token_attr_t = (*(*tkz).token)
                        .attr_last;
                    (*attr_1).value_size = (*tkz).pos.offset_from((*tkz).start)
                        as ::core::ffi::c_long as size_t;
                    (*attr_1).value = lexbor_mraw_alloc(
                        (*tkz).attrs_mraw,
                        (*attr_1).value_size.wrapping_add(1 as size_t),
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent((*attr_1).value.is_null()) {
                        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                            as ::core::ffi::c_int as lxb_status_t;
                        return end;
                    }
                    memcpy(
                        (*attr_1).value as *mut ::core::ffi::c_void,
                        (*tkz).start as *const ::core::ffi::c_void,
                        (*attr_1).value_size,
                    );
                    *(*attr_1).value.offset((*attr_1).value_size as isize) = 0
                        as lxb_char_t;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_VALUE_NULL as ::core::ffi::c_int;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
        return end;
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_public_identifier_single_quoted(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if (*(*(*tkz).token).attr_last).value_begin.is_null()
        && (*tkz).is_eof as ::core::ffi::c_int == false_0
    {
        (*tkz).pos = (*tkz).start;
        (*(*(*tkz).token).attr_last).value_begin = data;
    }
    (*tkz).begin = data;
    while data != end {
        match *data as ::core::ffi::c_int {
            39 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr).value_size,
                );
                *(*attr).value.offset((*attr).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_public_identifier
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_ABDOPUID,
                );
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr_0: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr_0).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr_0).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr_0).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr_0).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr_0).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr_0).value_size,
                );
                *(*attr_0).value.offset((*attr_0).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            13 => {
                data = data.offset(1);
                if data >= end {
                    if lxb_html_tokenizer_temp_append_data(
                        tkz,
                        data.offset(-(1 as ::core::ffi::c_int as isize)),
                    ) != 0
                    {
                        return end;
                    }
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_cr
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    (*tkz).state_return = Some(
                        lxb_html_tokenizer_state_doctype_public_identifier_single_quoted
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if *data as ::core::ffi::c_int != 0xa as ::core::ffi::c_int {
                    (*tkz).begin = data;
                    data = data.offset(-1);
                }
            }
            0 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                if (*tkz).is_eof {
                    (*(*(*tkz).token).attr_last).value_end = (*tkz).last;
                    if (*(*(*tkz).token).attr_last).value_begin.is_null() {
                        (*tkz).pos = (*tkz).start;
                        (*(*(*tkz).token).attr_last).value_begin = (*(*(*tkz).token)
                            .attr_last)
                            .value_end;
                    }
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*(*(*tkz).token).attr_last).value_end,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    let mut attr_1: *mut lxb_html_token_attr_t = (*(*tkz).token)
                        .attr_last;
                    (*attr_1).value_size = (*tkz).pos.offset_from((*tkz).start)
                        as ::core::ffi::c_long as size_t;
                    (*attr_1).value = lexbor_mraw_alloc(
                        (*tkz).attrs_mraw,
                        (*attr_1).value_size.wrapping_add(1 as size_t),
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent((*attr_1).value.is_null()) {
                        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                            as ::core::ffi::c_int as lxb_status_t;
                        return end;
                    }
                    memcpy(
                        (*attr_1).value as *mut ::core::ffi::c_void,
                        (*tkz).start as *const ::core::ffi::c_void,
                        (*attr_1).value_size,
                    );
                    *(*attr_1).value.offset((*attr_1).value_size as isize) = 0
                        as lxb_char_t;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_VALUE_NULL as ::core::ffi::c_int;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
        return end;
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_public_identifier(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_between_public_and_system_identifiers
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        62 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        34 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return end;
            }
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        39 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHBEDOPUANSYID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return end;
            }
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID,
    );
    (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_between_public_and_system_identifiers(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut attr: *mut lxb_html_token_attr_t = ::core::ptr::null_mut::<
        lxb_html_token_attr_t,
    >();
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => return data.offset(1 as ::core::ffi::c_int as isize),
        62 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        34 => {
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return end;
            }
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        39 => {
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            attr = lxb_html_token_attr_append((*tkz).token, (*tkz).dobj_token_attr);
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
                return end;
            }
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID,
    );
    (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_system_keyword(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_before_system_identifier
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        34 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE,
            );
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        39 => {
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIWHAFDOSYKE,
            );
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        62 => {
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIDOSYID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID,
    );
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_before_system_identifier(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => return data.offset(1 as ::core::ffi::c_int as isize),
        34 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_double_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        39 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_doctype_system_identifier_single_quoted
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        62 => {
            (*(*tkz).token).type_0
                |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            lxb_html_tokenizer_error_add(
                (*tkz).parse_errors,
                data,
                LXB_HTML_TOKENIZER_ERROR_MIDOSYID,
            );
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    (*(*tkz).token).type_0 |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_MIQUBEDOSYID,
    );
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_system_identifier_double_quoted(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if (*(*(*tkz).token).attr_last).value_begin.is_null()
        && (*tkz).is_eof as ::core::ffi::c_int == false_0
    {
        (*tkz).pos = (*tkz).start;
        (*(*(*tkz).token).attr_last).value_begin = data;
    }
    (*tkz).begin = data;
    while data != end {
        match *data as ::core::ffi::c_int {
            34 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr).value_size,
                );
                *(*attr).value.offset((*attr).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_system_identifier
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_ABDOSYID,
                );
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr_0: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr_0).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr_0).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr_0).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr_0).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr_0).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr_0).value_size,
                );
                *(*attr_0).value.offset((*attr_0).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            13 => {
                data = data.offset(1);
                if data >= end {
                    if lxb_html_tokenizer_temp_append_data(
                        tkz,
                        data.offset(-(1 as ::core::ffi::c_int as isize)),
                    ) != 0
                    {
                        return end;
                    }
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_cr
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    (*tkz).state_return = Some(
                        lxb_html_tokenizer_state_doctype_system_identifier_double_quoted
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if *data as ::core::ffi::c_int != 0xa as ::core::ffi::c_int {
                    (*tkz).begin = data;
                    data = data.offset(-1);
                }
            }
            0 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                if (*tkz).is_eof {
                    (*(*(*tkz).token).attr_last).value_end = (*tkz).last;
                    if (*(*(*tkz).token).attr_last).value_begin.is_null() {
                        (*tkz).pos = (*tkz).start;
                        (*(*(*tkz).token).attr_last).value_begin = (*(*(*tkz).token)
                            .attr_last)
                            .value_end;
                    }
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*(*(*tkz).token).attr_last).value_end,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    let mut attr_1: *mut lxb_html_token_attr_t = (*(*tkz).token)
                        .attr_last;
                    (*attr_1).value_size = (*tkz).pos.offset_from((*tkz).start)
                        as ::core::ffi::c_long as size_t;
                    (*attr_1).value = lexbor_mraw_alloc(
                        (*tkz).attrs_mraw,
                        (*attr_1).value_size.wrapping_add(1 as size_t),
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent((*attr_1).value.is_null()) {
                        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                            as ::core::ffi::c_int as lxb_status_t;
                        return end;
                    }
                    memcpy(
                        (*attr_1).value as *mut ::core::ffi::c_void,
                        (*tkz).start as *const ::core::ffi::c_void,
                        (*attr_1).value_size,
                    );
                    *(*attr_1).value.offset((*attr_1).value_size as isize) = 0
                        as lxb_char_t;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_VALUE_NULL as ::core::ffi::c_int;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
        return end;
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_system_identifier_single_quoted(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    if (*(*(*tkz).token).attr_last).value_begin.is_null()
        && (*tkz).is_eof as ::core::ffi::c_int == false_0
    {
        (*tkz).pos = (*tkz).start;
        (*(*(*tkz).token).attr_last).value_begin = data;
    }
    (*tkz).begin = data;
    while data != end {
        match *data as ::core::ffi::c_int {
            39 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr).value_size,
                );
                *(*attr).value.offset((*attr).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_doctype_after_system_identifier
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_ABDOSYID,
                );
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                let mut attr_0: *mut lxb_html_token_attr_t = (*(*tkz).token).attr_last;
                (*attr_0).value_size = (*tkz).pos.offset_from((*tkz).start)
                    as ::core::ffi::c_long as size_t;
                (*attr_0).value = lexbor_mraw_alloc(
                    (*tkz).attrs_mraw,
                    (*attr_0).value_size.wrapping_add(1 as size_t),
                ) as *mut lxb_char_t;
                if php_zend_type_core::ptr_is_absent((*attr_0).value.is_null()) {
                    (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                        as ::core::ffi::c_int as lxb_status_t;
                    return end;
                }
                memcpy(
                    (*attr_0).value as *mut ::core::ffi::c_void,
                    (*tkz).start as *const ::core::ffi::c_void,
                    (*attr_0).value_size,
                );
                *(*attr_0).value.offset((*attr_0).value_size as isize) = 0 as lxb_char_t;
                (*(*(*tkz).token).attr_last).value_end = data;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            13 => {
                data = data.offset(1);
                if data >= end {
                    if lxb_html_tokenizer_temp_append_data(
                        tkz,
                        data.offset(-(1 as ::core::ffi::c_int as isize)),
                    ) != 0
                    {
                        return end;
                    }
                    (*tkz).state = Some(
                        lxb_html_tokenizer_state_cr
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    (*tkz).state_return = Some(
                        lxb_html_tokenizer_state_doctype_system_identifier_single_quoted
                            as unsafe extern "C" fn(
                                *mut lxb_html_tokenizer_t,
                                *const lxb_char_t,
                                *const lxb_char_t,
                            ) -> *const lxb_char_t,
                    ) as lxb_html_tokenizer_state_f;
                    return data;
                }
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                *(*tkz).pos.offset(-(1 as ::core::ffi::c_int) as isize) = 0xa
                    as lxb_char_t;
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if *data as ::core::ffi::c_int != 0xa as ::core::ffi::c_int {
                    (*tkz).begin = data;
                    data = data.offset(-1);
                }
            }
            0 => {
                if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
                    return end;
                }
                if (*tkz).is_eof {
                    (*(*(*tkz).token).attr_last).value_end = (*tkz).last;
                    if (*(*(*tkz).token).attr_last).value_begin.is_null() {
                        (*tkz).pos = (*tkz).start;
                        (*(*(*tkz).token).attr_last).value_begin = (*(*(*tkz).token)
                            .attr_last)
                            .value_end;
                    }
                    lxb_html_tokenizer_error_add(
                        (*tkz).parse_errors,
                        (*(*(*tkz).token).attr_last).value_end,
                        LXB_HTML_TOKENIZER_ERROR_EOINDO,
                    );
                    (*(*tkz).token).type_0
                        |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                    let mut attr_1: *mut lxb_html_token_attr_t = (*(*tkz).token)
                        .attr_last;
                    (*attr_1).value_size = (*tkz).pos.offset_from((*tkz).start)
                        as ::core::ffi::c_long as size_t;
                    (*attr_1).value = lexbor_mraw_alloc(
                        (*tkz).attrs_mraw,
                        (*attr_1).value_size.wrapping_add(1 as size_t),
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent((*attr_1).value.is_null()) {
                        (*tkz).status = LXB_STATUS_ERROR_MEMORY_ALLOCATION
                            as ::core::ffi::c_int as lxb_status_t;
                        return end;
                    }
                    memcpy(
                        (*attr_1).value as *mut ::core::ffi::c_void,
                        (*tkz).start as *const ::core::ffi::c_void,
                        (*attr_1).value_size,
                    );
                    *(*attr_1).value.offset((*attr_1).value_size as isize) = 0
                        as lxb_char_t;
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                (*tkz).begin = data.offset(1 as ::core::ffi::c_int as isize);
                if lxb_html_tokenizer_temp_append(
                    tkz,
                    &raw const lexbor_str_res_ansi_replacement_character
                        as *const lxb_char_t,
                    (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) != 0
                {
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
                (*(*(*tkz).token).attr_last).type_0
                    |= LXB_HTML_TOKEN_ATTR_TYPE_VALUE_NULL as ::core::ffi::c_int;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    if lxb_html_tokenizer_temp_append_data(tkz, data) != 0 {
        return end;
    }
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_after_system_identifier(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    match *data as ::core::ffi::c_int {
        9 | 10 | 12 | 13 | 32 => return data.offset(1 as ::core::ffi::c_int as isize),
        62 => {
            (*tkz).state = Some(
                lxb_html_tokenizer_state_data_before
                    as unsafe extern "C" fn(
                        *mut lxb_html_tokenizer_t,
                        *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> *const lxb_char_t,
            ) as lxb_html_tokenizer_state_f;
            if (*tkz).opt
                & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                    as lxb_html_tokenizer_opt_t == 0
            {
                lxb_html_tokenizer_attr_last_duplicate(tkz);
            }
            if (*(*tkz).token).type_0 as ::core::ffi::c_int
                & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
            {
                lxb_html_tokenizer_validate_close_tag(tkz);
            }
            (*tkz).token = (*tkz)
                .callback_token_done
                .expect(
                    "non-null function pointer",
                )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
            if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                if (*tkz).status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                        as lxb_status_t;
                }
                return end;
            }
            lxb_html_token_clean((*tkz).token);
            (*tkz).pos = (*tkz).start;
            return data.offset(1 as ::core::ffi::c_int as isize);
        }
        0 => {
            if (*tkz).is_eof {
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    (*tkz).last,
                    LXB_HTML_TOKENIZER_ERROR_EOINDO,
                );
                (*(*tkz).token).type_0
                    |= LXB_HTML_TOKEN_TYPE_FORCE_QUIRKS as ::core::ffi::c_int;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return end;
            }
        }
        _ => {}
    }
    lxb_html_tokenizer_error_add(
        (*tkz).parse_errors,
        data,
        LXB_HTML_TOKENIZER_ERROR_UNCHAFDOSYID,
    );
    (*tkz).state = Some(
        lxb_html_tokenizer_state_doctype_bogus
            as unsafe extern "C" fn(
                *mut lxb_html_tokenizer_t,
                *const lxb_char_t,
                *const lxb_char_t,
            ) -> *const lxb_char_t,
    ) as lxb_html_tokenizer_state_f;
    return data;
}
unsafe extern "C" fn lxb_html_tokenizer_state_doctype_bogus(
    mut tkz: *mut lxb_html_tokenizer_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    while data != end {
        match *data as ::core::ffi::c_int {
            62 => {
                (*tkz).state = Some(
                    lxb_html_tokenizer_state_data_before
                        as unsafe extern "C" fn(
                            *mut lxb_html_tokenizer_t,
                            *const lxb_char_t,
                            *const lxb_char_t,
                        ) -> *const lxb_char_t,
                ) as lxb_html_tokenizer_state_f;
                if (*tkz).opt
                    & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE as ::core::ffi::c_int
                        as lxb_html_tokenizer_opt_t == 0
                {
                    lxb_html_tokenizer_attr_last_duplicate(tkz);
                }
                if (*(*tkz).token).type_0 as ::core::ffi::c_int
                    & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                {
                    lxb_html_tokenizer_validate_close_tag(tkz);
                }
                (*tkz).token = (*tkz)
                    .callback_token_done
                    .expect(
                        "non-null function pointer",
                    )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                    if (*tkz).status
                        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    return end;
                }
                lxb_html_token_clean((*tkz).token);
                (*tkz).pos = (*tkz).start;
                return data.offset(1 as ::core::ffi::c_int as isize);
            }
            0 => {
                if (*tkz).is_eof {
                    if (*tkz).opt
                        & LXB_HTML_TOKENIZER_OPT_ATTR_KEEP_DUPLICATE
                            as ::core::ffi::c_int as lxb_html_tokenizer_opt_t == 0
                    {
                        lxb_html_tokenizer_attr_last_duplicate(tkz);
                    }
                    if (*(*tkz).token).type_0 as ::core::ffi::c_int
                        & LXB_HTML_TOKEN_TYPE_CLOSE as ::core::ffi::c_int != 0
                    {
                        lxb_html_tokenizer_validate_close_tag(tkz);
                    }
                    (*tkz).token = (*tkz)
                        .callback_token_done
                        .expect(
                            "non-null function pointer",
                        )(tkz, (*tkz).token, (*tkz).callback_token_ctx);
                    if php_zend_type_core::ptr_is_absent((*tkz).token.is_null()) {
                        if (*tkz).status
                            == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            (*tkz).status = LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        return end;
                    }
                    lxb_html_token_clean((*tkz).token);
                    (*tkz).pos = (*tkz).start;
                    return end;
                }
                lxb_html_tokenizer_error_add(
                    (*tkz).parse_errors,
                    data,
                    LXB_HTML_TOKENIZER_ERROR_UNNUCH,
                );
            }
            _ => {}
        }
        data = data.offset(1);
    }
    return data;
}
