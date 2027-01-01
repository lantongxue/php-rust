#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_tag_id_t = uintptr_t;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed = 198;
pub const LXB_TAG_XMP: C2RustUnnamed = 197;
pub const LXB_TAG_WBR: C2RustUnnamed = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed = 195;
pub const LXB_TAG_VAR: C2RustUnnamed = 194;
pub const LXB_TAG_UL: C2RustUnnamed = 193;
pub const LXB_TAG_U: C2RustUnnamed = 192;
pub const LXB_TAG_TT: C2RustUnnamed = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed = 190;
pub const LXB_TAG_TR: C2RustUnnamed = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed = 188;
pub const LXB_TAG_TIME: C2RustUnnamed = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed = 186;
pub const LXB_TAG_TH: C2RustUnnamed = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed = 181;
pub const LXB_TAG_TD: C2RustUnnamed = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed = 178;
pub const LXB_TAG_SVG: C2RustUnnamed = 177;
pub const LXB_TAG_SUP: C2RustUnnamed = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed = 175;
pub const LXB_TAG_SUB: C2RustUnnamed = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed = 160;
pub const LXB_TAG_S: C2RustUnnamed = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed = 158;
pub const LXB_TAG_RTC: C2RustUnnamed = 157;
pub const LXB_TAG_RT: C2RustUnnamed = 156;
pub const LXB_TAG_RP: C2RustUnnamed = 155;
pub const LXB_TAG_RB: C2RustUnnamed = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed = 153;
pub const LXB_TAG_Q: C2RustUnnamed = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed = 151;
pub const LXB_TAG_PRE: C2RustUnnamed = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed = 148;
pub const LXB_TAG_PATH: C2RustUnnamed = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed = 146;
pub const LXB_TAG_P: C2RustUnnamed = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed = 142;
pub const LXB_TAG_OL: C2RustUnnamed = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed = 135;
pub const LXB_TAG_NAV: C2RustUnnamed = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed = 132;
pub const LXB_TAG_MS: C2RustUnnamed = 131;
pub const LXB_TAG_MO: C2RustUnnamed = 130;
pub const LXB_TAG_MN: C2RustUnnamed = 129;
pub const LXB_TAG_MI: C2RustUnnamed = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed = 126;
pub const LXB_TAG_METER: C2RustUnnamed = 125;
pub const LXB_TAG_META: C2RustUnnamed = 124;
pub const LXB_TAG_MENU: C2RustUnnamed = 123;
pub const LXB_TAG_MATH: C2RustUnnamed = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed = 121;
pub const LXB_TAG_MARK: C2RustUnnamed = 120;
pub const LXB_TAG_MAP: C2RustUnnamed = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed = 116;
pub const LXB_TAG_LINK: C2RustUnnamed = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed = 114;
pub const LXB_TAG_LI: C2RustUnnamed = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed = 110;
pub const LXB_TAG_KBD: C2RustUnnamed = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed = 108;
pub const LXB_TAG_INS: C2RustUnnamed = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed = 106;
pub const LXB_TAG_IMG: C2RustUnnamed = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed = 103;
pub const LXB_TAG_I: C2RustUnnamed = 102;
pub const LXB_TAG_HTML: C2RustUnnamed = 101;
pub const LXB_TAG_HR: C2RustUnnamed = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed = 97;
pub const LXB_TAG_H6: C2RustUnnamed = 96;
pub const LXB_TAG_H5: C2RustUnnamed = 95;
pub const LXB_TAG_H4: C2RustUnnamed = 94;
pub const LXB_TAG_H3: C2RustUnnamed = 93;
pub const LXB_TAG_H2: C2RustUnnamed = 92;
pub const LXB_TAG_H1: C2RustUnnamed = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed = 88;
pub const LXB_TAG_FORM: C2RustUnnamed = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed = 85;
pub const LXB_TAG_FONT: C2RustUnnamed = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed = 55;
pub const LXB_TAG_EM: C2RustUnnamed = 54;
pub const LXB_TAG_DT: C2RustUnnamed = 53;
pub const LXB_TAG_DL: C2RustUnnamed = 52;
pub const LXB_TAG_DIV: C2RustUnnamed = 51;
pub const LXB_TAG_DIR: C2RustUnnamed = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed = 49;
pub const LXB_TAG_DFN: C2RustUnnamed = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed = 47;
pub const LXB_TAG_DESC: C2RustUnnamed = 46;
pub const LXB_TAG_DEL: C2RustUnnamed = 45;
pub const LXB_TAG_DD: C2RustUnnamed = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed = 43;
pub const LXB_TAG_DATA: C2RustUnnamed = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed = 41;
pub const LXB_TAG_COL: C2RustUnnamed = 40;
pub const LXB_TAG_CODE: C2RustUnnamed = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed = 38;
pub const LXB_TAG_CITE: C2RustUnnamed = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed = 33;
pub const LXB_TAG_BR: C2RustUnnamed = 32;
pub const LXB_TAG_BODY: C2RustUnnamed = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed = 29;
pub const LXB_TAG_BIG: C2RustUnnamed = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed = 27;
pub const LXB_TAG_BDO: C2RustUnnamed = 26;
pub const LXB_TAG_BDI: C2RustUnnamed = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed = 24;
pub const LXB_TAG_BASE: C2RustUnnamed = 23;
pub const LXB_TAG_B: C2RustUnnamed = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed = 19;
pub const LXB_TAG_AREA: C2RustUnnamed = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed = 7;
pub const LXB_TAG_A: C2RustUnnamed = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed = 0;
pub type lxb_ns_id_t = uintptr_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_0 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_0 = 7;
pub const LXB_NS_XML: C2RustUnnamed_0 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_0 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_0 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_0 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_0 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_0 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_0 = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_tag_fixname_t {
    pub name: *const lxb_char_t,
    pub len: ::core::ffi::c_uint,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub static lxb_html_tag_res_cats: [[lxb_html_tag_category_t; 8]; 198] = [
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_TABLE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_TABLE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_TABLE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_BUTTON as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_FORMATTING as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SCOPE_LIST_ITEM as ::core::ffi::c_int
            | LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
    [
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY_SPECIAL as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
        LXB_HTML_TAG_CATEGORY__UNDEF as ::core::ffi::c_int,
    ],
];
pub static lxb_html_tag_res_fixname_svg: php_zend_helpers::SyncCell<[lxb_html_tag_fixname_t; 198]> = php_zend_helpers::SyncCell::new([
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"altGlyph\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 8 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"altGlyphDef\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 11 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"altGlyphItem\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"animateColor\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"animateMotion\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 13 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"animateTransform\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 16 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"clipPath\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 8 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feBlend\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feColorMatrix\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 13 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feComponentTransfer\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 19 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feComposite\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 11 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feConvolveMatrix\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 16 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feDiffuseLighting\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 17 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feDisplacementMap\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 17 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feDistantLight\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 14 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feDropShadow\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feFlood\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feFuncA\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feFuncB\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feFuncG\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feFuncR\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feGaussianBlur\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 14 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feImage\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feMerge\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 7 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feMergeNode\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 11 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feMorphology\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feOffset\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 8 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"fePointLight\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feSpecularLighting\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 18 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feSpotLight\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 11 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feTile\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 6 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"feTurbulence\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 12 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"foreignObject\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 13 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"glyphRef\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 8 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"linearGradient\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 14 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"radialGradient\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 14 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: b"textPath\0" as *const u8 as *const ::core::ffi::c_char
            as *const lxb_char_t,
        len: 8 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
    lxb_html_tag_fixname_t {
        name: ::core::ptr::null::<lxb_char_t>(),
        len: 0 as ::core::ffi::c_uint,
    },
]);
#[no_mangle]
pub extern "C" fn lxb_html_tag_is_category(
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
    mut cat: lxb_html_tag_category_t,
) -> bool {
    unsafe {
    if tag_id < LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as lxb_tag_id_t
        && ns < LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_id_t
    {
        return lxb_html_tag_res_cats[tag_id as usize][ns as usize] & cat != 0;
    }
    return LXB_HTML_TAG_CATEGORY_ORDINARY as ::core::ffi::c_int
        as lxb_html_tag_category_t & cat != 0;
    }
}
#[no_mangle]
pub extern "C" fn lxb_html_tag_fixname_svg(
    mut tag_id: lxb_tag_id_t,
) -> *const lxb_html_tag_fixname_t {
    unsafe {
    if tag_id >= LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as lxb_tag_id_t {
        return ::core::ptr::null::<lxb_html_tag_fixname_t>();
    }
    return (lxb_html_tag_res_fixname_svg.as_ptr() as *mut lxb_html_tag_fixname_t)
        .offset(tag_id as isize) as *mut lxb_html_tag_fixname_t;
    }
}
