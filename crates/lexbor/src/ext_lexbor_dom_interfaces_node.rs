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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_data_ncasecmp_end(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncasecmp_contain(
        where_0: *const lxb_char_t,
        where_size: size_t,
        what: *const lxb_char_t,
        what_size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp_end(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp_contain(
        where_0: *const lxb_char_t,
        where_size: size_t,
        what: *const lxb_char_t,
        what_size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lxb_ns_data_by_id(
        hash: *mut lexbor_hash_t,
        ns_id: lxb_ns_id_t,
    ) -> *const lxb_ns_data_t;
    fn lxb_ns_prefix_append(
        hash: *mut lexbor_hash_t,
        prefix: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_prefix_data_t;
    fn lxb_ns_prefix_data_by_id(
        hash: *mut lexbor_hash_t,
        prefix_id: lxb_ns_prefix_id_t,
    ) -> *const lxb_ns_prefix_data_t;
    fn lxb_ns_prefix_data_by_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_prefix_data_t;
    fn lxb_dom_document_create_text_node(
        document: *mut lxb_dom_document_t,
        data: *const lxb_char_t,
        len: size_t,
    ) -> *mut lxb_dom_text_t;
    fn lxb_dom_document_import_node(
        doc: *mut lxb_dom_document_t,
        node: *mut lxb_dom_node_t,
        deep: bool,
    ) -> *mut lxb_dom_node_t;
    fn lxb_dom_attr_set_existing_value(
        attr: *mut lxb_dom_attr_t,
        value: *const lxb_char_t,
        value_len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_attr_data_by_id(
        hash: *mut lexbor_hash_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_attr_data_by_local_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_attr_qualified_name(
        attr: *mut lxb_dom_attr_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
    fn lxb_tag_data_by_id(tag_id: lxb_tag_id_t) -> *const lxb_tag_data_t;
    fn lxb_tag_data_by_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        len: size_t,
    ) -> *const lxb_tag_data_t;
    fn lxb_dom_element_attr_by_id(
        element: *mut lxb_dom_element_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_dom_element_tag_name(
        element: *mut lxb_dom_element_t,
        len: *mut size_t,
    ) -> *const lxb_char_t;
    fn lxb_dom_character_data_replace(
        ch_data: *mut lxb_dom_character_data_t,
        data: *const lxb_char_t,
        len: size_t,
        offset: size_t,
        count: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_attr_local_name_append(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_dom_attr_data_t;
    fn lxb_tag_append(
        hash: *mut lexbor_hash_t,
        tag_id: lxb_tag_id_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_tag_data_t;
    fn lxb_ns_append(
        hash: *mut lexbor_hash_t,
        link: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_ns_data_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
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
pub type lxb_tag_id_t = uintptr_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_0 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_0 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_0 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_0 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_0 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_0 = 193;
pub const LXB_TAG_U: C2RustUnnamed_0 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_0 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_0 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_0 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_0 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_0 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_0 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_0 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_0 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_0 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_0 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_0 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_0 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_0 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_0 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_0 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_0 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_0 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_0 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_0 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_0 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_0 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_0 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_0 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_0 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_0 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_0 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_0 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_0 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_0 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_0 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_0 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_0 = 160;
pub const LXB_TAG_S: C2RustUnnamed_0 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_0 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_0 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_0 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_0 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_0 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_0 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_0 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_0 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_0 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_0 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_0 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_0 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_0 = 146;
pub const LXB_TAG_P: C2RustUnnamed_0 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_0 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_0 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_0 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_0 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_0 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_0 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_0 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_0 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_0 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_0 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_0 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_0 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_0 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_0 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_0 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_0 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_0 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_0 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_0 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_0 = 125;
pub const LXB_TAG_META: C2RustUnnamed_0 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_0 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_0 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_0 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_0 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_0 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_0 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_0 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_0 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_0 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_0 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_0 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_0 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_0 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_0 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_0 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_0 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_0 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_0 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_0 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_0 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_0 = 103;
pub const LXB_TAG_I: C2RustUnnamed_0 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_0 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_0 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_0 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_0 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_0 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_0 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_0 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_0 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_0 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_0 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_0 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_0 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_0 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_0 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_0 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_0 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_0 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_0 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_0 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_0 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_0 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_0 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_0 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_0 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_0 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_0 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_0 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_0 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_0 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_0 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_0 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_0 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_0 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_0 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_0 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_0 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_0 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_0 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_0 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_0 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_0 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_0 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_0 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_0 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_0 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_0 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_0 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_0 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_0 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_0 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_0 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_0 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_0 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_0 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_0 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_0 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_0 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_0 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_0 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_0 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_0 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_0 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_0 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_0 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_0 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_0 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_0 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_0 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_0 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_0 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_0 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_0 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_0 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_0 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_0 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_0 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_0 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_0 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_0 = 23;
pub const LXB_TAG_B: C2RustUnnamed_0 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_0 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_0 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_0 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_0 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_0 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_0 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_0 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_0 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_0 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_0 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_0 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_0 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_0 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_0 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_0 = 7;
pub const LXB_TAG_A: C2RustUnnamed_0 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_0 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_0 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_0 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_0 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_0 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_0 = 0;
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_ns_prefix_id_t = uintptr_t;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_1 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_1 = 7;
pub const LXB_NS_XML: C2RustUnnamed_1 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_1 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_1 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_1 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_1 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_1 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_1 = 0;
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
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed_2,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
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
pub struct lxb_dom_shadow_root {
    pub document_fragment: lxb_dom_document_fragment_t,
    pub mode: lxb_dom_shadow_root_mode_t,
    pub host: *mut lxb_dom_element_t,
}
pub type lxb_dom_shadow_root_mode_t = ::core::ffi::c_uint;
pub const LXB_DOM_SHADOW_ROOT_MODE_CLOSED: lxb_dom_shadow_root_mode_t = 1;
pub const LXB_DOM_SHADOW_ROOT_MODE_OPEN: lxb_dom_shadow_root_mode_t = 0;
pub type lxb_dom_shadow_root_t = lxb_dom_shadow_root;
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
pub struct lxb_dom_processing_instruction {
    pub char_data: lxb_dom_character_data_t,
    pub target: lexbor_str_t,
}
pub type lxb_dom_processing_instruction_t = lxb_dom_processing_instruction;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_collection_t {
    pub array: lexbor_array_t,
    pub document: *mut lxb_dom_document_t,
}
pub type lxb_dom_exception_code_t = ::core::ffi::c_int;
pub const LXB_DOM_EXCEPTION__LAST_ENTRY: lxb_dom_exception_code_t = 37;
pub const LXB_DOM_EXCEPTION_OPT_OUT_ERR: lxb_dom_exception_code_t = 36;
pub const LXB_DOM_EXCEPTION_NOT_ALLOWED_ERR: lxb_dom_exception_code_t = 35;
pub const LXB_DOM_EXCEPTION_OPERATION_ERR: lxb_dom_exception_code_t = 34;
pub const LXB_DOM_EXCEPTION_VERSION_ERR: lxb_dom_exception_code_t = 33;
pub const LXB_DOM_EXCEPTION_READ_ONLY_ERR: lxb_dom_exception_code_t = 32;
pub const LXB_DOM_EXCEPTION_TRANSACTION_INACTIVE_ERR: lxb_dom_exception_code_t = 31;
pub const LXB_DOM_EXCEPTION_DATA_ERR: lxb_dom_exception_code_t = 30;
pub const LXB_DOM_EXCEPTION_CONSTRAINT_ERR: lxb_dom_exception_code_t = 29;
pub const LXB_DOM_EXCEPTION_UNKNOWN_ERR: lxb_dom_exception_code_t = 28;
pub const LXB_DOM_EXCEPTION_NOT_READABLE_ERR: lxb_dom_exception_code_t = 27;
pub const LXB_DOM_EXCEPTION_ENCODING_ERR: lxb_dom_exception_code_t = 26;
pub const LXB_DOM_EXCEPTION_DATA_CLONE_ERR: lxb_dom_exception_code_t = 25;
pub const LXB_DOM_EXCEPTION_INVALID_NODE_TYPE_ERR: lxb_dom_exception_code_t = 24;
pub const LXB_DOM_EXCEPTION_TIMEOUT_ERR: lxb_dom_exception_code_t = 23;
pub const LXB_DOM_EXCEPTION_QUOTA_EXCEEDED_ERR: lxb_dom_exception_code_t = 22;
pub const LXB_DOM_EXCEPTION_URL_MISMATCH_ERR: lxb_dom_exception_code_t = 21;
pub const LXB_DOM_EXCEPTION_ABORT_ERR: lxb_dom_exception_code_t = 20;
pub const LXB_DOM_EXCEPTION_NETWORK_ERR: lxb_dom_exception_code_t = 19;
pub const LXB_DOM_EXCEPTION_SECURITY_ERR: lxb_dom_exception_code_t = 18;
pub const LXB_DOM_EXCEPTION_TYPE_MISMATCH_ERR: lxb_dom_exception_code_t = 17;
pub const LXB_DOM_EXCEPTION_VALIDATION_ERR: lxb_dom_exception_code_t = 16;
pub const LXB_DOM_EXCEPTION_INVALID_ACCESS_ERR: lxb_dom_exception_code_t = 15;
pub const LXB_DOM_EXCEPTION_NAMESPACE_ERR: lxb_dom_exception_code_t = 14;
pub const LXB_DOM_EXCEPTION_INVALID_MODIFICATION_ERR: lxb_dom_exception_code_t = 13;
pub const LXB_DOM_EXCEPTION_SYNTAX_ERR: lxb_dom_exception_code_t = 12;
pub const LXB_DOM_EXCEPTION_INVALID_STATE_ERR: lxb_dom_exception_code_t = 11;
pub const LXB_DOM_EXCEPTION_INUSE_ATTRIBUTE_ERR: lxb_dom_exception_code_t = 10;
pub const LXB_DOM_EXCEPTION_NOT_SUPPORTED_ERR: lxb_dom_exception_code_t = 9;
pub const LXB_DOM_EXCEPTION_NOT_FOUND_ERR: lxb_dom_exception_code_t = 8;
pub const LXB_DOM_EXCEPTION_NO_MODIFICATION_ALLOWED_ERR: lxb_dom_exception_code_t = 7;
pub const LXB_DOM_EXCEPTION_NO_DATA_ALLOWED_ERR: lxb_dom_exception_code_t = 6;
pub const LXB_DOM_EXCEPTION_INVALID_CHARACTER_ERR: lxb_dom_exception_code_t = 5;
pub const LXB_DOM_EXCEPTION_WRONG_DOCUMENT_ERR: lxb_dom_exception_code_t = 4;
pub const LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR: lxb_dom_exception_code_t = 3;
pub const LXB_DOM_EXCEPTION_DOMSTRING_SIZE_ERR: lxb_dom_exception_code_t = 2;
pub const LXB_DOM_EXCEPTION_INDEX_SIZE_ERR: lxb_dom_exception_code_t = 1;
pub const LXB_DOM_EXCEPTION_ERR: lxb_dom_exception_code_t = 0;
pub const LXB_DOM_EXCEPTION_OK: lxb_dom_exception_code_t = -1;
pub type lxb_dom_node_simple_walker_f = Option<
    unsafe extern "C" fn(
        *mut lxb_dom_node_t,
        *mut ::core::ffi::c_void,
    ) -> lexbor_action_t,
>;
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
pub struct lxb_ns_data_t {
    pub entry: lexbor_hash_entry_t,
    pub ns_id: lxb_ns_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_tag_data_t {
    pub entry: lexbor_hash_entry_t,
    pub tag_id: lxb_tag_id_t,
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
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_3 = 37;
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_3 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node_id_cb_ctx_t {
    pub node: *mut lxb_dom_node_t,
    pub value: *const lxb_char_t,
    pub length: size_t,
}
pub type lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_dom_node_cb_ctx {
    pub col: *mut lxb_dom_collection_t,
    pub status: lxb_status_t,
    pub cmp_func: lxb_dom_node_attr_cmp_f,
    pub name_id: lxb_dom_attr_id_t,
    pub prefix_id: lxb_ns_prefix_id_t,
    pub value: *const lxb_char_t,
    pub value_length: size_t,
}
pub type lxb_dom_node_attr_cmp_f = Option<
    unsafe extern "C" fn(*mut lxb_dom_node_cb_ctx_t, *mut lxb_dom_attr_t) -> bool,
>;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR_WIDTH: C2RustUnnamed_3 = 36;
pub const LXB_DOM_ATTR_TYPE: C2RustUnnamed_3 = 35;
pub const LXB_DOM_ATTR_TITLE: C2RustUnnamed_3 = 34;
pub const LXB_DOM_ATTR_SYSTEM: C2RustUnnamed_3 = 33;
pub const LXB_DOM_ATTR_STYLE: C2RustUnnamed_3 = 32;
pub const LXB_DOM_ATTR_SRC: C2RustUnnamed_3 = 31;
pub const LXB_DOM_ATTR_SLOT: C2RustUnnamed_3 = 30;
pub const LXB_DOM_ATTR_SIZE: C2RustUnnamed_3 = 29;
pub const LXB_DOM_ATTR_SELECTED: C2RustUnnamed_3 = 28;
pub const LXB_DOM_ATTR_SCHEME: C2RustUnnamed_3 = 27;
pub const LXB_DOM_ATTR_REQUIRED: C2RustUnnamed_3 = 26;
pub const LXB_DOM_ATTR_READONLY: C2RustUnnamed_3 = 25;
pub const LXB_DOM_ATTR_PUBLIC: C2RustUnnamed_3 = 24;
pub const LXB_DOM_ATTR_POOL: C2RustUnnamed_3 = 23;
pub const LXB_DOM_ATTR_PLACEHOLDER: C2RustUnnamed_3 = 22;
pub const LXB_DOM_ATTR_MULTIPLE: C2RustUnnamed_3 = 21;
pub const LXB_DOM_ATTR_MAXLENGTH: C2RustUnnamed_3 = 20;
pub const LXB_DOM_ATTR_IS: C2RustUnnamed_3 = 19;
pub const LXB_DOM_ATTR_ID: C2RustUnnamed_3 = 18;
pub const LXB_DOM_ATTR_HTTP_EQUIV: C2RustUnnamed_3 = 17;
pub const LXB_DOM_ATTR_HTML: C2RustUnnamed_3 = 16;
pub const LXB_DOM_ATTR_HREF: C2RustUnnamed_3 = 15;
pub const LXB_DOM_ATTR_HOVER: C2RustUnnamed_3 = 14;
pub const LXB_DOM_ATTR_HEIGHT: C2RustUnnamed_3 = 13;
pub const LXB_DOM_ATTR_FOR: C2RustUnnamed_3 = 12;
pub const LXB_DOM_ATTR_FOCUS: C2RustUnnamed_3 = 11;
pub const LXB_DOM_ATTR_FACE: C2RustUnnamed_3 = 10;
pub const LXB_DOM_ATTR_DISABLED: C2RustUnnamed_3 = 9;
pub const LXB_DOM_ATTR_DIR: C2RustUnnamed_3 = 8;
pub const LXB_DOM_ATTR_CONTENT: C2RustUnnamed_3 = 7;
pub const LXB_DOM_ATTR_COLOR: C2RustUnnamed_3 = 6;
pub const LXB_DOM_ATTR_CLASS: C2RustUnnamed_3 = 5;
pub const LXB_DOM_ATTR_CHECKED: C2RustUnnamed_3 = 4;
pub const LXB_DOM_ATTR_CHARSET: C2RustUnnamed_3 = 3;
pub const LXB_DOM_ATTR_ALT: C2RustUnnamed_3 = 2;
pub const LXB_DOM_ATTR_ACTIVE: C2RustUnnamed_3 = 1;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lxb_dom_collection_append(
    mut col: *mut lxb_dom_collection_t,
    mut value: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lexbor_array_push(&raw mut (*col).array, value);
}
#[inline]
unsafe extern "C" fn lxb_dom_node_tag_id(mut node: *mut lxb_dom_node_t) -> lxb_tag_id_t {
    return (*node).local_name as lxb_tag_id_t;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_next(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return (*node).next;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_prev(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return (*node).prev;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_parent(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return (*node).parent;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_first_child(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return (*node).first_child;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_last_child(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return (*node).last_child;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_type(
    mut node: *mut lxb_dom_node_t,
) -> lxb_dom_node_type_t {
    return (*node).type_0;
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
unsafe extern "C" fn lxb_dom_document_destroy_interface(
    mut intrfc: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return (*(*(intrfc as *mut lxb_dom_node_t)).owner_document)
        .destroy_interface
        .expect("non-null function pointer")(intrfc);
}
#[inline]
unsafe extern "C" fn lxb_dom_document_create_text(
    mut document: *mut lxb_dom_document_t,
    mut len: size_t,
) -> *mut lxb_char_t {
    return lexbor_mraw_alloc(
        (*document).text,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(len),
    ) as *mut lxb_char_t;
}
#[inline]
unsafe extern "C" fn lxb_dom_document_owner(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_document_t {
    return (*(document as *mut lxb_dom_node_t)).owner_document;
}
#[inline]
unsafe extern "C" fn lxb_dom_attr_value(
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
#[inline]
unsafe extern "C" fn lxb_dom_document_type_name(
    mut doc_type: *mut lxb_dom_document_type_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    static mut lxb_empty: [lxb_char_t; 1] = unsafe {
        ::core::mem::transmute::<[u8; 1], [lxb_char_t; 1]>(*b"\0")
    };
    data = lxb_dom_attr_data_by_id(
        (*(*doc_type).node.owner_document).attrs,
        (*doc_type).name,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null())
        || (*doc_type).name
            == LXB_DOM_ATTR__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t
    {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return &raw const lxb_empty as *const lxb_char_t;
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[inline]
unsafe extern "C" fn lxb_dom_processing_instruction_target(
    mut pi: *mut lxb_dom_processing_instruction_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*pi).target.length;
    }
    return (*pi).target.data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_interface_create(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_node_t {
    let mut element: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    element = lexbor_mraw_calloc(
        (*document).mraw,
        ::core::mem::size_of::<lxb_dom_node_t>() as size_t,
    ) as *mut lxb_dom_node_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    (*element).owner_document = lxb_dom_document_owner(document);
    (*element).type_0 = LXB_DOM_NODE_TYPE_UNDEF;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut node: *const lxb_dom_node_t,
    mut is_attr: bool,
) -> *mut lxb_dom_node_t {
    let mut new: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    new = lxb_dom_node_interface_create(document);
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_node_t>();
    }
    if lxb_dom_node_interface_copy(new, node, is_attr)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_dom_document_destroy_interface(new as *mut ::core::ffi::c_void)
            as *mut lxb_dom_node_t;
    }
    return new;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_interface_destroy(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    let mut doc: *mut lxb_dom_document_t = (*node).owner_document;
    if (*(*doc).node_cb).destroy.is_some() {
        (*(*doc).node_cb).destroy.expect("non-null function pointer")(node);
    }
    return lexbor_mraw_free((*doc).mraw, node as *mut ::core::ffi::c_void)
        as *mut lxb_dom_node_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_interface_copy(
    mut dst: *mut lxb_dom_node_t,
    mut src: *const lxb_dom_node_t,
    mut is_attr: bool,
) -> lxb_status_t {
    let mut from: *mut lxb_dom_document_t = ::core::ptr::null_mut::<
        lxb_dom_document_t,
    >();
    let mut to: *mut lxb_dom_document_t = ::core::ptr::null_mut::<lxb_dom_document_t>();
    let mut ns: *const lxb_ns_data_t = ::core::ptr::null::<lxb_ns_data_t>();
    let mut tag: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    let mut prefix: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    let mut entry: *const lexbor_hash_entry_t = ::core::ptr::null::<
        lexbor_hash_entry_t,
    >();
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    (*dst).type_0 = (*src).type_0;
    (*dst).user = (*src).user;
    if (*dst).owner_document == (*src).owner_document {
        (*dst).local_name = (*src).local_name;
        (*dst).ns = (*src).ns;
        (*dst).prefix = (*src).prefix;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    from = (*src).owner_document;
    to = (*dst).owner_document;
    if is_attr {
        if (*src).local_name
            < LXB_DOM_ATTR__LAST_ENTRY as ::core::ffi::c_int as uintptr_t
        {
            (*dst).local_name = (*src).local_name;
        } else {
            data = lxb_dom_attr_data_by_id(
                (*from).attrs,
                (*src).local_name as lxb_dom_attr_id_t,
            );
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
            }
            entry = &raw const (*data).entry;
            data = lxb_dom_attr_local_name_append(
                (*to).attrs,
                lexbor_hash_entry_str(entry),
                (*entry).length,
            );
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            (*dst).local_name = data as lxb_dom_attr_id_t as uintptr_t;
        }
    } else if (*src).local_name < LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as uintptr_t
    {
        (*dst).local_name = (*src).local_name;
    } else {
        tag = lxb_tag_data_by_id((*src).local_name as lxb_tag_id_t);
        if php_zend_type_core::ptr_is_absent(tag.is_null()) {
            return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
        }
        entry = &raw const (*tag).entry;
        tag = lxb_tag_append(
            (*to).tags,
            LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            lexbor_hash_entry_str(entry),
            (*entry).length,
        );
        if php_zend_type_core::ptr_is_absent(tag.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*dst).local_name = tag as lxb_dom_attr_id_t as uintptr_t;
    }
    if (*src).ns < LXB_NS__LAST_ENTRY as ::core::ffi::c_int as uintptr_t {
        (*dst).ns = (*src).ns;
    } else {
        ns = lxb_ns_data_by_id((*from).ns, (*src).ns as lxb_ns_id_t);
        if php_zend_type_core::ptr_is_absent(ns.is_null()) {
            return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
        }
        entry = &raw const (*ns).entry;
        ns = lxb_ns_append((*to).ns, lexbor_hash_entry_str(entry), (*entry).length);
        if php_zend_type_core::ptr_is_absent(ns.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*dst).ns = ns as lxb_ns_id_t as uintptr_t;
    }
    if (*src).prefix < LXB_NS__LAST_ENTRY as ::core::ffi::c_int as uintptr_t {
        (*dst).prefix = (*src).prefix;
    } else {
        prefix = lxb_ns_prefix_data_by_id(
            (*from).prefix,
            (*src).prefix as lxb_ns_prefix_id_t,
        );
        if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
            return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
        }
        entry = &raw const (*prefix).entry;
        prefix = lxb_ns_prefix_append(
            (*to).prefix,
            lexbor_hash_entry_str(entry),
            (*entry).length,
        );
        if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        (*dst).prefix = prefix as lxb_ns_prefix_id_t as uintptr_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_destroy(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    lxb_dom_node_remove(node);
    return lxb_dom_document_destroy_interface(node as *mut ::core::ffi::c_void)
        as *mut lxb_dom_node_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_destroy_deep(
    mut root: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    let mut tmp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut node: *mut lxb_dom_node_t = root;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if php_zend_type_core::ptr_is_present((*node).first_child.is_null()) {
            node = (*node).first_child;
        } else {
            while node != root && php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
                tmp = (*node).parent;
                lxb_dom_node_destroy(node);
                node = tmp;
            }
            if node == root {
                lxb_dom_node_destroy(node);
                break;
            } else {
                tmp = (*node).next;
                lxb_dom_node_destroy(node);
                node = tmp;
            }
        }
    }
    return ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_clone(
    mut node: *mut lxb_dom_node_t,
    mut deep: bool,
) -> *mut lxb_dom_node_t {
    return lxb_dom_document_import_node((*node).owner_document, node, deep);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_name(
    mut node: *mut lxb_dom_node_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    match (*node).type_0 as ::core::ffi::c_uint {
        1 => return lxb_dom_element_tag_name(node as *mut lxb_dom_element_t, len),
        2 => return lxb_dom_attr_qualified_name(node as *mut lxb_dom_attr_t, len),
        3 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            return b"#text\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t;
        }
        4 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            return b"#cdata-section\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t;
        }
        7 => {
            return lxb_dom_processing_instruction_target(
                node as *mut lxb_dom_processing_instruction_t,
                len,
            );
        }
        8 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            return b"#comment\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t;
        }
        9 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            return b"#document\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t;
        }
        10 => {
            return lxb_dom_document_type_name(node as *mut lxb_dom_document_type_t, len);
        }
        11 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            return b"#document-fragment\0" as *const u8 as *const ::core::ffi::c_char
                as *const lxb_char_t;
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = 0 as size_t;
    }
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_child_wo_events(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    if php_zend_type_core::ptr_is_present((*to).last_child.is_null()) {
        (*(*to).last_child).next = node;
    } else {
        (*to).first_child = node;
    }
    (*node).parent = to;
    (*node).next = ::core::ptr::null_mut::<lxb_dom_node_t>();
    (*node).prev = (*to).last_child;
    (*to).last_child = node;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_child(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    lxb_dom_node_insert_child_wo_events(to, node);
    if (*(*(*node).owner_document).node_cb).insert.is_some() {
        (*(*(*node).owner_document).node_cb)
            .insert
            .expect("non-null function pointer")(node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_before_wo_events(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    if php_zend_type_core::ptr_is_present((*to).prev.is_null()) {
        (*(*to).prev).next = node;
    } else if php_zend_type_core::ptr_is_present((*to).parent.is_null()) {
        (*(*to).parent).first_child = node;
    }
    (*node).parent = (*to).parent;
    (*node).next = to;
    (*node).prev = (*to).prev;
    (*to).prev = node;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_before(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    lxb_dom_node_insert_before_wo_events(to, node);
    if (*(*(*node).owner_document).node_cb).insert.is_some() {
        (*(*(*node).owner_document).node_cb)
            .insert
            .expect("non-null function pointer")(node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_after_wo_events(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    if php_zend_type_core::ptr_is_present((*to).next.is_null()) {
        (*(*to).next).prev = node;
    } else if php_zend_type_core::ptr_is_present((*to).parent.is_null()) {
        (*(*to).parent).last_child = node;
    }
    (*node).parent = (*to).parent;
    (*node).next = (*to).next;
    (*node).prev = to;
    (*to).next = node;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_after(
    mut to: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) {
    lxb_dom_node_insert_after_wo_events(to, node);
    if (*(*(*node).owner_document).node_cb).insert.is_some() {
        (*(*(*node).owner_document).node_cb)
            .insert
            .expect("non-null function pointer")(node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_pre_insert_validity(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    let mut count: size_t = 0;
    let mut tmp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    if php_zend_type_core::ptr_is_absent(parent.is_null()) {
        return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
    }
    match (*parent).type_0 as ::core::ffi::c_uint {
        1 | 9 | 11 => {}
        _ => return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR,
    }
    if lxb_dom_node_host_including_inclusive_ancestor(node, parent) {
        return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
    }
    if php_zend_type_core::ptr_is_present(child.is_null()) && parent != (*child).parent {
        return LXB_DOM_EXCEPTION_NOT_FOUND_ERR;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
    }
    match (*parent).type_0 as ::core::ffi::c_uint {
        1 | 9 | 10 | 11 | 13 | 3 => {}
        _ => return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR,
    }
    if (*node).type_0 as ::core::ffi::c_uint
        == LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*parent).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_DOCUMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*node).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_DOCUMENT_TYPE as ::core::ffi::c_int
                as ::core::ffi::c_uint
            && (*parent).type_0 as ::core::ffi::c_uint
                != LXB_DOM_NODE_TYPE_DOCUMENT as ::core::ffi::c_int
                    as ::core::ffi::c_uint
    {
        return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
    }
    if (*parent).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_DOCUMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_DOM_EXCEPTION_OK;
    }
    let mut current_block_81: u64;
    match (*node).type_0 as ::core::ffi::c_uint {
        11 => {
            tmp = (*node).first_child;
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_DOM_EXCEPTION_OK;
            }
            count = 0 as size_t;
            loop {
                if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR
                } else if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    count = count.wrapping_add(1 as size_t);
                    if count > 1 as size_t {
                        return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
                    }
                }
                tmp = (*tmp).next;
                if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                    break;
                }
            }
            if php_zend_type_core::value_is_not_one(count) {
                return LXB_DOM_EXCEPTION_OK;
            }
            current_block_81 = 1409751595858127906;
        }
        1 => {
            current_block_81 = 1409751595858127906;
        }
        10 => {
            tmp = (*parent).first_child;
            while php_zend_type_core::ptr_is_present(tmp.is_null()) {
                if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_DOCUMENT_TYPE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR
                } else if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint && php_zend_type_core::ptr_is_absent(child.is_null())
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR
                }
                tmp = (*tmp).next;
            }
            if php_zend_type_core::ptr_is_absent(child.is_null()) {
                return LXB_DOM_EXCEPTION_OK;
            }
            tmp = (*child).prev;
            while php_zend_type_core::ptr_is_present(tmp.is_null()) {
                if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
                }
                tmp = (*tmp).prev;
            }
            current_block_81 = 7494008139977416618;
        }
        _ => {
            current_block_81 = 7494008139977416618;
        }
    }
    match current_block_81 {
        1409751595858127906 => {
            tmp = (*parent).first_child;
            while php_zend_type_core::ptr_is_present(tmp.is_null()) {
                if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
                }
                tmp = (*tmp).next;
            }
            if php_zend_type_core::ptr_is_absent(child.is_null()) {
                return LXB_DOM_EXCEPTION_OK;
            }
            if (*child).type_0 as ::core::ffi::c_uint
                == LXB_DOM_NODE_TYPE_DOCUMENT_TYPE as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
            }
            tmp = (*child).next;
            while php_zend_type_core::ptr_is_present(tmp.is_null()) {
                if (*tmp).type_0 as ::core::ffi::c_uint
                    == LXB_DOM_NODE_TYPE_DOCUMENT_TYPE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    return LXB_DOM_EXCEPTION_HIERARCHY_REQUEST_ERR;
                }
                tmp = (*tmp).next;
            }
        }
        _ => {}
    }
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_pre_insert(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    let mut ex_code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    ex_code = lxb_dom_node_pre_insert_validity(parent, node, child);
    if ex_code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
        return ex_code;
    }
    if child == node {
        child = (*node).next;
    }
    return lxb_dom_node_insert(parent, node, child, false_0 != 0);
}
#[inline]
unsafe extern "C" fn lxb_dom_node_insert_node(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
    mut suppress_observers: bool,
) -> lxb_dom_exception_code_t {
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    code = lxb_dom_node_adopt(node);
    if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
        return code;
    }
    if php_zend_type_core::ptr_is_absent(child.is_null()) {
        lxb_dom_node_insert_child(parent, node);
    } else {
        lxb_dom_node_insert_before(child, node);
    }
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
    mut suppress_observers: bool,
) -> lxb_dom_exception_code_t {
    let mut tmp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut next: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    if (*node).type_0 as ::core::ffi::c_uint
        == LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_absent((*node).first_child.is_null()) {
            return LXB_DOM_EXCEPTION_OK;
        }
    }
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return lxb_dom_node_insert_node(parent, node, child, suppress_observers);
    }
    tmp = (*node).first_child;
    while php_zend_type_core::ptr_is_present(tmp.is_null()) {
        next = (*tmp).next;
        code = lxb_dom_node_insert_node(parent, tmp, child, suppress_observers);
        if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
            return code;
        }
        tmp = next;
    }
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_insert_before_spec(
    mut dst: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    return lxb_dom_node_pre_insert(dst, node, child);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_append_child(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    return lxb_dom_node_pre_insert(
        parent,
        node,
        ::core::ptr::null_mut::<lxb_dom_node_t>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_remove_child(
    mut parent: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    if parent != (*child).parent {
        return LXB_DOM_EXCEPTION_NOT_FOUND_ERR;
    }
    return lxb_dom_node_remove_spec(child, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_replace_child(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
    mut child: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    let mut tmp: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut next: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut before: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    code = lxb_dom_node_pre_insert_validity(parent, node, child);
    if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
        return code;
    }
    before = (*child).prev;
    if php_zend_type_core::ptr_is_absent(before.is_null()) {
        before = (*child).next;
    }
    if php_zend_type_core::ptr_is_present((*child).parent.is_null()) {
        code = lxb_dom_node_remove_spec(child, true_0 != 0);
        if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
            return code;
        }
    }
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        return lxb_dom_node_insert_node(parent, node, before, true_0 != 0);
    }
    tmp = (*node).first_child;
    while php_zend_type_core::ptr_is_present(tmp.is_null()) {
        next = (*tmp).next;
        code = lxb_dom_node_insert_node(parent, tmp, before, true_0 != 0);
        if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
            return code;
        }
        tmp = next;
    }
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_replace_all_spec(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    let mut child: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut next: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    child = (*parent).first_child;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        next = (*child).next;
        code = lxb_dom_node_remove_spec(child, true_0 != 0);
        if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
            return code;
        }
        child = next;
    }
    return lxb_dom_node_append_child(parent, node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_remove_spec(
    mut node: *mut lxb_dom_node_t,
    mut suppress_observers: bool,
) -> lxb_dom_exception_code_t {
    if php_zend_type_core::ptr_is_absent((*node).parent.is_null()) {
        return LXB_DOM_EXCEPTION_OK;
    }
    lxb_dom_node_remove(node);
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_remove_wo_events(mut node: *mut lxb_dom_node_t) {
    if php_zend_type_core::ptr_is_present((*node).parent.is_null()) {
        if (*(*node).parent).first_child == node {
            (*(*node).parent).first_child = (*node).next;
        }
        if (*(*node).parent).last_child == node {
            (*(*node).parent).last_child = (*node).prev;
        }
    }
    if php_zend_type_core::ptr_is_present((*node).next.is_null()) {
        (*(*node).next).prev = (*node).prev;
    }
    if php_zend_type_core::ptr_is_present((*node).prev.is_null()) {
        (*(*node).prev).next = (*node).next;
    }
    (*node).parent = ::core::ptr::null_mut::<lxb_dom_node_t>();
    (*node).next = ::core::ptr::null_mut::<lxb_dom_node_t>();
    (*node).prev = ::core::ptr::null_mut::<lxb_dom_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_remove(mut node: *mut lxb_dom_node_t) {
    if (*(*(*node).owner_document).node_cb).remove.is_some() {
        (*(*(*node).owner_document).node_cb)
            .remove
            .expect("non-null function pointer")(node);
    }
    lxb_dom_node_remove_wo_events(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_replace_all(
    mut parent: *mut lxb_dom_node_t,
    mut node: *mut lxb_dom_node_t,
) -> lxb_status_t {
    while php_zend_type_core::ptr_is_present((*parent).first_child.is_null()) {
        lxb_dom_node_destroy_deep((*parent).first_child);
    }
    lxb_dom_node_insert_child(parent, node);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_simple_walk(
    mut root: *mut lxb_dom_node_t,
    mut walker_cb: lxb_dom_node_simple_walker_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    let mut action: lexbor_action_t = LEXBOR_ACTION_OK;
    let mut node: *mut lxb_dom_node_t = (*root).first_child;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        action = walker_cb.expect("non-null function pointer")(node, ctx);
        if action as ::core::ffi::c_uint
            == LEXBOR_ACTION_STOP as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
        if php_zend_type_core::ptr_is_present((*node).first_child.is_null())
            && action as ::core::ffi::c_uint
                != LEXBOR_ACTION_NEXT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            node = (*node).first_child;
        } else {
            while node != root && php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
                node = (*node).parent;
            }
            if node == root {
                break;
            }
            node = (*node).next;
        }
    }
}
#[inline]
unsafe extern "C" fn lxb_dom_node_prepare_by_attr(
    mut document: *mut lxb_dom_document_t,
    mut cb_ctx: *mut lxb_dom_node_cb_ctx_t,
    mut qname: *const lxb_char_t,
    mut qlen: size_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut prefix_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut attr_data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut prefix_data: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    (*cb_ctx).prefix_id = LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_prefix_id_t;
    prefix_end = memchr(qname as *const ::core::ffi::c_void, ':' as i32, qlen)
        as *const lxb_char_t;
    if php_zend_type_core::ptr_is_present(prefix_end.is_null()) {
        length = prefix_end.offset_from(qname) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::value_is_zero(length) {
            return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
        }
        prefix_data = lxb_ns_prefix_data_by_name((*document).prefix, qname, qlen);
        if php_zend_type_core::ptr_is_absent(prefix_data.is_null()) {
            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
        }
        (*cb_ctx).prefix_id = (*prefix_data).prefix_id;
        length = length.wrapping_add(1 as size_t);
        if length >= qlen {
            return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
        }
        qname = qname.offset(length as isize);
        qlen = qlen.wrapping_sub(length);
    }
    attr_data = lxb_dom_attr_data_by_local_name((*document).attrs, qname, qlen);
    if php_zend_type_core::ptr_is_absent(attr_data.is_null()) {
        return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
    }
    (*cb_ctx).name_id = (*attr_data).attr_id;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_dom_node_prepare_by(
    mut document: *mut lxb_dom_document_t,
    mut cb_ctx: *mut lxb_dom_node_cb_ctx_t,
    mut qname: *const lxb_char_t,
    mut qlen: size_t,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut prefix_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut tag_data: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    let mut prefix_data: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    (*cb_ctx).prefix_id = LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_prefix_id_t;
    prefix_end = memchr(qname as *const ::core::ffi::c_void, ':' as i32, qlen)
        as *const lxb_char_t;
    if php_zend_type_core::ptr_is_present(prefix_end.is_null()) {
        length = prefix_end.offset_from(qname) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::value_is_zero(length) {
            return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
        }
        prefix_data = lxb_ns_prefix_data_by_name((*document).prefix, qname, qlen);
        if php_zend_type_core::ptr_is_absent(prefix_data.is_null()) {
            return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
        }
        (*cb_ctx).prefix_id = (*prefix_data).prefix_id;
        length = length.wrapping_add(1 as size_t);
        if length >= qlen {
            return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
        }
        qname = qname.offset(length as isize);
        qlen = qlen.wrapping_sub(length);
    }
    tag_data = lxb_tag_data_by_name((*document).tags, qname, qlen);
    if php_zend_type_core::ptr_is_absent(tag_data.is_null()) {
        return LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t;
    }
    (*cb_ctx).name_id = (*tag_data).tag_id as lxb_dom_attr_id_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_id(
    mut root: *mut lxb_dom_node_t,
    mut qualified_name: *const lxb_char_t,
    mut len: size_t,
) -> *mut lxb_dom_node_t {
    let mut ctx: lxb_dom_node_id_cb_ctx_t = lxb_dom_node_id_cb_ctx_t {
        node: ::core::ptr::null_mut::<lxb_dom_node_t>(),
        value: ::core::ptr::null::<lxb_char_t>(),
        length: 0,
    };
    ctx.node = ::core::ptr::null_mut::<lxb_dom_node_t>();
    ctx.value = qualified_name;
    ctx.length = len;
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_id_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    return ctx.node;
}
unsafe extern "C" fn lxb_dom_node_by_id_cb(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    let mut context: *mut lxb_dom_node_id_cb_ctx_t = ::core::ptr::null_mut::<
        lxb_dom_node_id_cb_ctx_t,
    >();
    let mut attr_id: *const lxb_dom_attr_t = ::core::ptr::null::<lxb_dom_attr_t>();
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    context = ctx as *mut lxb_dom_node_id_cb_ctx_t;
    attr_id = (*(node as *mut lxb_dom_element_t)).attr_id;
    if php_zend_type_core::ptr_is_absent(attr_id.is_null()) || php_zend_type_core::ptr_is_absent((*attr_id).value.is_null())
        || (*(*attr_id).value).length != (*context).length
    {
        return LEXBOR_ACTION_OK;
    }
    let mut data: *const lxb_char_t = (*(*attr_id).value).data;
    let mut length: size_t = (*(*attr_id).value).length;
    if lexbor_str_data_ncmp((*context).value, data, length) {
        (*context).node = node;
        return LEXBOR_ACTION_STOP;
    }
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_tag_name(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qualified_name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    if php_zend_type_core::value_is_one(len)
        && *qualified_name as ::core::ffi::c_int == 0x2a as ::core::ffi::c_int
    {
        lxb_dom_node_simple_walk(
            root,
            Some(
                lxb_dom_node_by_tag_name_cb_all
                    as unsafe extern "C" fn(
                        *mut lxb_dom_node_t,
                        *mut ::core::ffi::c_void,
                    ) -> lexbor_action_t,
            ),
            &raw mut cb_ctx as *mut ::core::ffi::c_void,
        );
        return cb_ctx.status;
    }
    status = lxb_dom_node_prepare_by(
        (*root).owner_document,
        &raw mut cb_ctx,
        qualified_name,
        len,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return status;
    }
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_tag_name_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
unsafe extern "C" fn lxb_dom_node_by_tag_name_cb_all(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    let mut cb_ctx: *mut lxb_dom_node_cb_ctx_t = ctx as *mut lxb_dom_node_cb_ctx_t;
    (*cb_ctx).status = lxb_dom_collection_append(
        (*cb_ctx).col,
        node as *mut ::core::ffi::c_void,
    );
    if (*cb_ctx).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return LEXBOR_ACTION_STOP;
    }
    return LEXBOR_ACTION_OK;
}
unsafe extern "C" fn lxb_dom_node_by_tag_name_cb(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    let mut cb_ctx: *mut lxb_dom_node_cb_ctx_t = ctx as *mut lxb_dom_node_cb_ctx_t;
    if (*node).local_name == (*cb_ctx).name_id && (*node).prefix == (*cb_ctx).prefix_id {
        (*cb_ctx).status = lxb_dom_collection_append(
            (*cb_ctx).col,
            node as *mut ::core::ffi::c_void,
        );
        if (*cb_ctx).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return LEXBOR_ACTION_STOP;
        }
    }
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_class_name(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut class_name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(class_name.is_null()) || php_zend_type_core::value_is_zero(len) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    cb_ctx.value = class_name;
    cb_ctx.value_length = len;
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_class_name_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
unsafe extern "C" fn lxb_dom_node_by_class_name_cb(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    let mut cb_ctx: *mut lxb_dom_node_cb_ctx_t = ctx as *mut lxb_dom_node_cb_ctx_t;
    let mut el: *mut lxb_dom_element_t = node as *mut lxb_dom_element_t;
    if php_zend_type_core::ptr_is_absent((*el).attr_class.is_null()) || (*(*el).attr_class).value.is_null()
        || (*(*(*el).attr_class).value).length < (*cb_ctx).value_length
    {
        return LEXBOR_ACTION_OK;
    }
    let mut data: *const lxb_char_t = (*(*(*el).attr_class).value).data;
    let mut length: size_t = (*(*(*el).attr_class).value).length;
    let mut is_it: bool = false_0 != 0;
    let mut pos: *const lxb_char_t = data;
    let mut end: *const lxb_char_t = data.offset(length as isize);
    let mut doc: *mut lxb_dom_document_t = (*el).node.owner_document;
    while data < end {
        if *data as ::core::ffi::c_int == ' ' as i32
            || *data as ::core::ffi::c_int == '\t' as i32
            || *data as ::core::ffi::c_int == '\n' as i32
            || *data as ::core::ffi::c_int == '\u{c}' as i32
            || *data as ::core::ffi::c_int == '\r' as i32
        {
            if pos != data
                && data.offset_from(pos) as ::core::ffi::c_long as size_t
                    == (*cb_ctx).value_length
            {
                if (*doc).compat_mode as ::core::ffi::c_uint
                    == LXB_DOM_DOCUMENT_CMODE_QUIRKS as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    is_it = lexbor_str_data_ncasecmp(
                        pos,
                        (*cb_ctx).value,
                        (*cb_ctx).value_length,
                    );
                } else {
                    is_it = lexbor_str_data_ncmp(
                        pos,
                        (*cb_ctx).value,
                        (*cb_ctx).value_length,
                    );
                }
                if is_it {
                    (*cb_ctx).status = lxb_dom_collection_append(
                        (*cb_ctx).col,
                        node as *mut ::core::ffi::c_void,
                    );
                    if (*cb_ctx).status
                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                    {
                        return LEXBOR_ACTION_STOP;
                    }
                    return LEXBOR_ACTION_OK;
                }
            }
            if (end.offset_from(data) as ::core::ffi::c_long as size_t)
                < (*cb_ctx).value_length
            {
                return LEXBOR_ACTION_OK;
            }
            pos = data.offset(1 as ::core::ffi::c_int as isize);
        }
        data = data.offset(1);
    }
    if end.offset_from(pos) as ::core::ffi::c_long as size_t == (*cb_ctx).value_length {
        if (*doc).compat_mode as ::core::ffi::c_uint
            == LXB_DOM_DOCUMENT_CMODE_QUIRKS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            is_it = lexbor_str_data_ncasecmp(
                pos,
                (*cb_ctx).value,
                (*cb_ctx).value_length,
            );
        } else {
            is_it = lexbor_str_data_ncmp(pos, (*cb_ctx).value, (*cb_ctx).value_length);
        }
        if is_it {
            (*cb_ctx).status = lxb_dom_collection_append(
                (*cb_ctx).col,
                node as *mut ::core::ffi::c_void,
            );
            if (*cb_ctx).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return LEXBOR_ACTION_STOP;
            }
        }
    }
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_attr(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qualified_name: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    cb_ctx.value = value;
    cb_ctx.value_length = value_len;
    status = lxb_dom_node_prepare_by_attr(
        (*root).owner_document,
        &raw mut cb_ctx,
        qualified_name,
        qname_len,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return status;
    }
    if case_insensitive {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_full_case
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    } else {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_full
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    }
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_attr_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_attr_begin(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qualified_name: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    cb_ctx.value = value;
    cb_ctx.value_length = value_len;
    status = lxb_dom_node_prepare_by_attr(
        (*root).owner_document,
        &raw mut cb_ctx,
        qualified_name,
        qname_len,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return status;
    }
    if case_insensitive {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_begin_case
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    } else {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_begin
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    }
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_attr_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_attr_end(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qualified_name: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    cb_ctx.value = value;
    cb_ctx.value_length = value_len;
    status = lxb_dom_node_prepare_by_attr(
        (*root).owner_document,
        &raw mut cb_ctx,
        qualified_name,
        qname_len,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return status;
    }
    if case_insensitive {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_end_case
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    } else {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_end
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    }
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_attr_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_by_attr_contain(
    mut root: *mut lxb_dom_node_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qualified_name: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut cb_ctx: lxb_dom_node_cb_ctx_t = lxb_dom_node_cb_ctx {
        col: ::core::ptr::null_mut::<lxb_dom_collection_t>(),
        status: 0,
        cmp_func: None,
        name_id: 0,
        prefix_id: 0,
        value: ::core::ptr::null::<lxb_char_t>(),
        value_length: 0,
    };
    cb_ctx.col = collection;
    cb_ctx.value = value;
    cb_ctx.value_length = value_len;
    status = lxb_dom_node_prepare_by_attr(
        (*root).owner_document,
        &raw mut cb_ctx,
        qualified_name,
        qname_len,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_STOP as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return status;
    }
    if case_insensitive {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_contain_case
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    } else {
        cb_ctx.cmp_func = Some(
            lxb_dom_node_by_attr_cmp_contain
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_cb_ctx_t,
                    *mut lxb_dom_attr_t,
                ) -> bool,
        ) as lxb_dom_node_attr_cmp_f;
    }
    lxb_dom_node_simple_walk(
        root,
        Some(
            lxb_dom_node_by_attr_cb
                as unsafe extern "C" fn(
                    *mut lxb_dom_node_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut cb_ctx as *mut ::core::ffi::c_void,
    );
    return cb_ctx.status;
}
unsafe extern "C" fn lxb_dom_node_by_attr_cb(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut cb_ctx: *mut lxb_dom_node_cb_ctx_t = ctx as *mut lxb_dom_node_cb_ctx_t;
    let mut el: *mut lxb_dom_element_t = node as *mut lxb_dom_element_t;
    attr = lxb_dom_element_attr_by_id(el, (*cb_ctx).name_id);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return LEXBOR_ACTION_OK;
    }
    if php_zend_type_core::value_is_zero((*cb_ctx).value_length)
        && (php_zend_type_core::ptr_is_absent((*attr).value.is_null()) || (*(*attr).value).length == 0 as size_t)
        || (*cb_ctx).cmp_func.expect("non-null function pointer")(cb_ctx, attr)
            as ::core::ffi::c_int != 0
    {
        (*cb_ctx).status = lxb_dom_collection_append(
            (*cb_ctx).col,
            node as *mut ::core::ffi::c_void,
        );
        if (*cb_ctx).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return LEXBOR_ACTION_STOP;
        }
    }
    return LEXBOR_ACTION_OK;
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_full(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length == (*(*attr).value).length
        && lexbor_str_data_ncmp((*(*attr).value).data, (*ctx).value, (*ctx).value_length)
            as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_full_case(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length == (*(*attr).value).length
        && lexbor_str_data_ncasecmp(
            (*(*attr).value).data,
            (*ctx).value,
            (*ctx).value_length,
        ) as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_begin(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length
        && lexbor_str_data_ncmp((*(*attr).value).data, (*ctx).value, (*ctx).value_length)
            as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_begin_case(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length
        && lexbor_str_data_ncasecmp(
            (*(*attr).value).data,
            (*ctx).value,
            (*ctx).value_length,
        ) as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_end(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length {
        let mut dif: size_t = (*(*attr).value).length.wrapping_sub((*ctx).value_length);
        if lexbor_str_data_ncmp_end(
            (*(*attr).value).data.offset(dif as isize) as *mut lxb_char_t,
            (*ctx).value,
            (*ctx).value_length,
        ) {
            return true_0 != 0;
        }
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_end_case(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length {
        let mut dif: size_t = (*(*attr).value).length.wrapping_sub((*ctx).value_length);
        if lexbor_str_data_ncasecmp_end(
            (*(*attr).value).data.offset(dif as isize) as *mut lxb_char_t,
            (*ctx).value,
            (*ctx).value_length,
        ) {
            return true_0 != 0;
        }
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_contain(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length
        && lexbor_str_data_ncmp_contain(
            (*(*attr).value).data,
            (*(*attr).value).length,
            (*ctx).value,
            (*ctx).value_length,
        ) as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
unsafe extern "C" fn lxb_dom_node_by_attr_cmp_contain_case(
    mut ctx: *mut lxb_dom_node_cb_ctx_t,
    mut attr: *mut lxb_dom_attr_t,
) -> bool {
    if php_zend_type_core::ptr_is_present((*attr).value.is_null()) && (*ctx).value_length <= (*(*attr).value).length
        && lexbor_str_data_ncasecmp_contain(
            (*(*attr).value).data,
            (*(*attr).value).length,
            (*ctx).value,
            (*ctx).value_length,
        ) as ::core::ffi::c_int != 0
    {
        return true_0 != 0;
    }
    return php_zend_type_core::ptr_is_absent((*attr).value.is_null()) && php_zend_type_core::value_is_zero((*ctx).value_length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_text_content(
    mut node: *mut lxb_dom_node_t,
    mut len: *mut size_t,
) -> *mut lxb_char_t {
    let mut current_block: u64;
    let mut text: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut length: size_t = 0 as size_t;
    match (*node).type_0 as ::core::ffi::c_uint {
        11 | 1 => {
            lxb_dom_node_simple_walk(
                node,
                Some(
                    lxb_dom_node_text_content_size
                        as unsafe extern "C" fn(
                            *mut lxb_dom_node_t,
                            *mut ::core::ffi::c_void,
                        ) -> lexbor_action_t,
                ),
                &raw mut length as *mut ::core::ffi::c_void,
            );
            text = lxb_dom_document_create_text(
                (*node).owner_document,
                length.wrapping_add(1 as size_t),
            );
            if php_zend_type_core::ptr_is_absent(text.is_null()) {
                current_block = 14960865908694110361;
            } else {
                lxb_dom_node_simple_walk(
                    node,
                    Some(
                        lxb_dom_node_text_content_concatenate
                            as unsafe extern "C" fn(
                                *mut lxb_dom_node_t,
                                *mut ::core::ffi::c_void,
                            ) -> lexbor_action_t,
                    ),
                    &raw mut text as *mut ::core::ffi::c_void,
                );
                text = text.offset(-(length as isize));
                current_block = 6057473163062296781;
            }
        }
        2 => {
            let mut attr_text: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
            attr_text = lxb_dom_attr_value(node as *mut lxb_dom_attr_t, &raw mut length);
            if php_zend_type_core::ptr_is_absent(attr_text.is_null()) {
                current_block = 14960865908694110361;
            } else {
                text = lxb_dom_document_create_text(
                    (*node).owner_document,
                    length.wrapping_add(1 as size_t),
                );
                if php_zend_type_core::ptr_is_absent(text.is_null()) {
                    current_block = 14960865908694110361;
                } else {
                    memcpy(
                        text as *mut ::core::ffi::c_void,
                        attr_text as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_char_t>() as size_t)
                            .wrapping_mul(length.wrapping_add(1 as size_t)),
                    );
                    current_block = 6057473163062296781;
                }
            }
        }
        3 | 7 | 8 => {
            let mut ch_data: *mut lxb_dom_character_data_t = ::core::ptr::null_mut::<
                lxb_dom_character_data_t,
            >();
            ch_data = node as *mut lxb_dom_character_data_t;
            length = (*ch_data).data.length;
            text = lxb_dom_document_create_text(
                (*node).owner_document,
                length.wrapping_add(1 as size_t),
            );
            if php_zend_type_core::ptr_is_absent(text.is_null()) {
                current_block = 14960865908694110361;
            } else {
                memcpy(
                    text as *mut ::core::ffi::c_void,
                    (*ch_data).data.data as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_char_t>() as size_t)
                        .wrapping_mul(length.wrapping_add(1 as size_t)),
                );
                current_block = 6057473163062296781;
            }
        }
        _ => {
            current_block = 14960865908694110361;
        }
    }
    match current_block {
        14960865908694110361 => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = 0 as size_t;
            }
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        _ => {
            if php_zend_type_core::ptr_is_present(len.is_null()) {
                *len = length;
            }
            *text.offset(length as isize) = 0 as lxb_char_t;
            return text;
        }
    };
}
unsafe extern "C" fn lxb_dom_node_text_content_size(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        == LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let ref mut fresh0 = *(ctx as *mut size_t);
        *fresh0 = (*fresh0)
            .wrapping_add((*(node as *mut lxb_dom_text_t)).char_data.data.length);
    }
    return LEXBOR_ACTION_OK;
}
unsafe extern "C" fn lxb_dom_node_text_content_concatenate(
    mut node: *mut lxb_dom_node_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*node).type_0 as ::core::ffi::c_uint
        != LXB_DOM_NODE_TYPE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LEXBOR_ACTION_OK;
    }
    let mut text: *mut *mut lxb_char_t = ctx as *mut *mut lxb_char_t;
    let mut ch_data: *mut lxb_dom_character_data_t = &raw mut (*(node
        as *mut lxb_dom_text_t))
        .char_data;
    memcpy(
        *text as *mut ::core::ffi::c_void,
        (*ch_data).data.data as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t)
            .wrapping_mul((*ch_data).data.length),
    );
    *text = (*text).offset((*ch_data).data.length as isize);
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_text_content_set(
    mut node: *mut lxb_dom_node_t,
    mut content: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    match (*node).type_0 as ::core::ffi::c_uint {
        11 | 1 => {
            let mut text: *mut lxb_dom_text_t = ::core::ptr::null_mut::<
                lxb_dom_text_t,
            >();
            text = lxb_dom_document_create_text_node(
                (*node).owner_document,
                content,
                len,
            );
            if php_zend_type_core::ptr_is_absent(text.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            status = lxb_dom_node_replace_all(node, text as *mut lxb_dom_node_t);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                lxb_dom_document_destroy_interface(text as *mut ::core::ffi::c_void);
                return status;
            }
        }
        2 => {
            return lxb_dom_attr_set_existing_value(
                node as *mut lxb_dom_attr_t,
                content,
                len,
            );
        }
        3 | 7 | 8 => {
            return lxb_dom_character_data_replace(
                node as *mut lxb_dom_character_data_t,
                content,
                len,
                0 as size_t,
                0 as size_t,
            );
        }
        _ => return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t,
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_is_empty(mut root: *const lxb_dom_node_t) -> bool {
    let mut chr: lxb_char_t = 0;
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut node: *mut lxb_dom_node_t = (*root).first_child;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).local_name != LXB_TAG__EM_COMMENT as ::core::ffi::c_int as uintptr_t {
            if (*node).local_name != LXB_TAG__TEXT as ::core::ffi::c_int as uintptr_t {
                return false_0 != 0;
            }
            str = &raw mut (*(node as *mut lxb_dom_text_t)).char_data.data;
            data = (*str).data;
            end = data.offset((*str).length as isize);
            while data < end {
                let fresh1 = data;
                data = data.offset(1);
                chr = *fresh1;
                if chr as ::core::ffi::c_int != ' ' as i32
                    && chr as ::core::ffi::c_int != '\t' as i32
                    && chr as ::core::ffi::c_int != '\n' as i32
                    && chr as ::core::ffi::c_int != '\u{c}' as i32
                    && chr as ::core::ffi::c_int != '\r' as i32
                {
                    return false_0 != 0;
                }
            }
        }
        if php_zend_type_core::ptr_is_present((*node).first_child.is_null()) {
            node = (*node).first_child;
        } else {
            while node != root as *mut lxb_dom_node_t && php_zend_type_core::ptr_is_absent((*node).next.is_null()) {
                node = (*node).parent;
            }
            if node == root as *mut lxb_dom_node_t {
                break;
            }
            node = (*node).next;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_host_including_inclusive_ancestor(
    mut node: *const lxb_dom_node_t,
    mut parent: *const lxb_dom_node_t,
) -> bool {
    let mut root: *const lxb_dom_shadow_root_t = ::core::ptr::null::<
        lxb_dom_shadow_root_t,
    >();
    while php_zend_type_core::ptr_is_present(parent.is_null()) {
        if parent == node {
            return true_0 != 0;
        }
        if (*parent).type_0 as ::core::ffi::c_uint
            == LXB_DOM_NODE_TYPE_SHADOW_ROOT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            root = parent as *mut lxb_dom_shadow_root_t;
            parent = &raw mut (*(*root).host).node;
        } else {
            parent = (*parent).parent;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_adopt(
    mut node: *mut lxb_dom_node_t,
) -> lxb_dom_exception_code_t {
    let mut code: lxb_dom_exception_code_t = LXB_DOM_EXCEPTION_ERR;
    if php_zend_type_core::ptr_is_present((*node).parent.is_null()) {
        code = lxb_dom_node_remove_spec(node, false_0 != 0);
        if code as ::core::ffi::c_int != LXB_DOM_EXCEPTION_OK as ::core::ffi::c_int {
            return code;
        }
    }
    return LXB_DOM_EXCEPTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_tag_id_noi(
    mut node: *mut lxb_dom_node_t,
) -> lxb_tag_id_t {
    return lxb_dom_node_tag_id(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_next_noi(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return lxb_dom_node_next(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_prev_noi(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return lxb_dom_node_prev(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_parent_noi(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return lxb_dom_node_parent(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_first_child_noi(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return lxb_dom_node_first_child(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_last_child_noi(
    mut node: *mut lxb_dom_node_t,
) -> *mut lxb_dom_node_t {
    return lxb_dom_node_last_child(node);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_node_type_noi(
    mut node: *mut lxb_dom_node_t,
) -> lxb_dom_node_type_t {
    return lxb_dom_node_type(node);
}
