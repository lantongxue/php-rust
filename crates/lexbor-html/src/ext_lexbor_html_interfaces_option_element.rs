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
#[repr(C)]
pub struct lxb_dom_document_css {
    pub _unused: [u8; 0],
}
#[repr(C)]
pub struct lxb_dom_document_type {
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
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
    fn lxb_dom_element_attr_by_id(
        element: *mut lxb_dom_element_t,
        attr_id: lxb_dom_attr_id_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_html_select_get_enabled_selectedcontent(
        el: *mut lxb_html_select_element_t,
    ) -> *mut lxb_html_selectedcontent_element_t;
    fn lxb_html_selectedcontent_clone_option(
        sc: *mut lxb_html_selectedcontent_element_t,
        option: *mut lxb_html_option_element_t,
    ) -> lxb_dom_exception_code_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lxb_html_tree_t = lxb_html_tree;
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
    pub u: C2RustUnnamed_1,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub type lxb_html_document_t = lxb_html_document;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_element {
    pub element: lxb_dom_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_option_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_option_element_t = lxb_html_option_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_select_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_select_element_t = lxb_html_select_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_selectedcontent_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_selectedcontent_element_t = lxb_html_selectedcontent_element;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
#[no_mangle]
pub unsafe extern "C" fn lxb_html_option_element_interface_create(
    mut document: *mut lxb_html_document_t,
) -> *mut lxb_html_option_element_t {
    let mut element: *mut lxb_html_option_element_t = ::core::ptr::null_mut::<
        lxb_html_option_element_t,
    >();
    element = lexbor_mraw_calloc(
        (*document).dom_document.mraw,
        ::core::mem::size_of::<lxb_html_option_element_t>() as size_t,
    ) as *mut lxb_html_option_element_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_option_element_t>();
    }
    let mut node: *mut lxb_dom_node_t = element as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_html_document_original_ref(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_ELEMENT;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_option_element_interface_destroy(
    mut option_element: *mut lxb_html_option_element_t,
) -> *mut lxb_html_option_element_t {
    lxb_dom_node_interface_destroy(option_element as *mut lxb_dom_node_t);
    return ::core::ptr::null_mut::<lxb_html_option_element_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_option_maybe_clone_to_selectedcontent(
    mut option: *mut lxb_html_option_element_t,
) -> lxb_dom_exception_code_t {
    let mut is: bool = false;
    let mut select: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut select_el: *mut lxb_html_select_element_t = ::core::ptr::null_mut::<
        lxb_html_select_element_t,
    >();
    let mut sel_content: *mut lxb_html_selectedcontent_element_t = ::core::ptr::null_mut::<
        lxb_html_selectedcontent_element_t,
    >();
    is = lxb_html_option_element_selectedness(option);
    if !is {
        return LXB_DOM_EXCEPTION_OK;
    }
    select = option as *mut lxb_dom_node_t;
    loop {
        select = (*select).parent;
        if php_zend_type_core::ptr_is_absent(select.is_null()) {
            return LXB_DOM_EXCEPTION_OK;
        }
        if !((*select).local_name != LXB_TAG_SELECT as ::core::ffi::c_int as uintptr_t
            || (*select).ns != LXB_NS_HTML as ::core::ffi::c_int as uintptr_t)
        {
            break;
        }
    }
    select_el = select as *mut lxb_html_select_element_t;
    sel_content = lxb_html_select_get_enabled_selectedcontent(select_el);
    if php_zend_type_core::ptr_is_absent(sel_content.is_null()) {
        return LXB_DOM_EXCEPTION_OK;
    }
    return lxb_html_selectedcontent_clone_option(sel_content, option);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_option_element_selectedness(
    mut option: *mut lxb_html_option_element_t,
) -> bool {
    let mut selected: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    selected = lxb_dom_element_attr_by_id(
        option as *mut lxb_dom_element_t,
        LXB_DOM_ATTR_SELECTED as ::core::ffi::c_int as lxb_dom_attr_id_t,
    );
    return php_zend_type_core::ptr_is_present(selected.is_null());
}
