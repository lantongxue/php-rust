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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    static mut lexbor_hash_insert_upper: *const lexbor_hash_insert_t;
    fn lexbor_hash_insert(
        hash: *mut lexbor_hash_t,
        insert: *const lexbor_hash_insert_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lxb_dom_node_interface_destroy(node: *mut lxb_dom_node_t) -> *mut lxb_dom_node_t;
    fn lxb_dom_node_interface_copy(
        dst: *mut lxb_dom_node_t,
        src: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_id(
        root: *mut lxb_dom_node_t,
        qualified_name: *const lxb_char_t,
        len: size_t,
    ) -> *mut lxb_dom_node_t;
    fn lxb_dom_node_by_tag_name(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        qualified_name: *const lxb_char_t,
        len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_class_name(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        class_name: *const lxb_char_t,
        len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_attr(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        qualified_name: *const lxb_char_t,
        qname_len: size_t,
        value: *const lxb_char_t,
        value_len: size_t,
        case_insensitive: bool,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_attr_begin(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        qualified_name: *const lxb_char_t,
        qname_len: size_t,
        value: *const lxb_char_t,
        value_len: size_t,
        case_insensitive: bool,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_attr_end(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        qualified_name: *const lxb_char_t,
        qname_len: size_t,
        value: *const lxb_char_t,
        value_len: size_t,
        case_insensitive: bool,
    ) -> lxb_status_t;
    fn lxb_dom_node_by_attr_contain(
        root: *mut lxb_dom_node_t,
        collection: *mut lxb_dom_collection_t,
        qualified_name: *const lxb_char_t,
        qname_len: size_t,
        value: *const lxb_char_t,
        value_len: size_t,
        case_insensitive: bool,
    ) -> lxb_status_t;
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
    fn lxb_dom_attr_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_dom_attr_interface_clone(
        document: *mut lxb_dom_document_t,
        attr: *const lxb_dom_attr_t,
    ) -> *mut lxb_dom_attr_t;
    fn lxb_dom_attr_interface_destroy(attr: *mut lxb_dom_attr_t) -> *mut lxb_dom_attr_t;
    fn lxb_dom_attr_set_name(
        attr: *mut lxb_dom_attr_t,
        local_name: *const lxb_char_t,
        local_name_len: size_t,
        to_lowercase: bool,
    ) -> lxb_status_t;
    fn lxb_dom_attr_set_value(
        attr: *mut lxb_dom_attr_t,
        value: *const lxb_char_t,
        value_len: size_t,
    ) -> lxb_status_t;
    fn lxb_dom_attr_compare(
        first: *mut lxb_dom_attr_t,
        second: *mut lxb_dom_attr_t,
    ) -> bool;
    fn lxb_dom_attr_remove(attr: *mut lxb_dom_attr_t);
    fn lxb_dom_attr_data_by_local_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_dom_attr_data_by_qualified_name(
        hash: *mut lexbor_hash_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_dom_attr_data_t;
    fn lxb_tag_data_by_id(tag_id: lxb_tag_id_t) -> *const lxb_tag_data_t;
    fn lxb_tag_append(
        hash: *mut lexbor_hash_t,
        tag_id: lxb_tag_id_t,
        name: *const lxb_char_t,
        length: size_t,
    ) -> *const lxb_tag_data_t;
    fn lxb_tag_append_lower(
        hash: *mut lexbor_hash_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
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
pub type lexbor_hash_cmp_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, *const lxb_char_t, size_t) -> bool,
>;
pub type lexbor_hash_id_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_insert {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
    pub copy: lexbor_hash_copy_f,
}
pub type lexbor_hash_copy_f = Option<
    unsafe extern "C" fn(
        *mut lexbor_hash_t,
        *mut lexbor_hash_entry_t,
        *const lxb_char_t,
        size_t,
    ) -> lxb_status_t,
>;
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
pub type lexbor_hash_insert_t = lexbor_hash_insert;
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
pub struct lxb_dom_collection_t {
    pub array: lexbor_array_t,
    pub document: *mut lxb_dom_document_t,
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
pub struct lxb_ns_prefix_data_t {
    pub entry: lexbor_hash_entry_t,
    pub prefix_id: lxb_ns_prefix_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_DOM_ATTR__LAST_ENTRY: C2RustUnnamed_3 = 37;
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
pub const LXB_DOM_ATTR__UNDEF: C2RustUnnamed_3 = 0;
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
pub struct lxb_tag_data_t {
    pub entry: lexbor_hash_entry_t,
    pub tag_id: lxb_tag_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn lxb_dom_document_create_interface(
    mut document: *mut lxb_dom_document_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> *mut ::core::ffi::c_void {
    return (*document)
        .create_interface
        .expect("non-null function pointer")(document, tag_id, ns);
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
unsafe extern "C" fn lxb_dom_element_id(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*element).attr_id.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    return lxb_dom_attr_value((*element).attr_id, len);
}
#[inline]
unsafe extern "C" fn lxb_dom_element_class(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*element).attr_class.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    return lxb_dom_attr_value((*element).attr_class, len);
}
#[inline]
unsafe extern "C" fn lxb_dom_element_is_custom(
    mut element: *mut lxb_dom_element_t,
) -> bool {
    return (*element).custom_state as ::core::ffi::c_uint
        & LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM as ::core::ffi::c_int
            as ::core::ffi::c_uint != 0;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_custom_is_defined(
    mut element: *mut lxb_dom_element_t,
) -> bool {
    return (*element).custom_state as ::core::ffi::c_uint
        & LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM as ::core::ffi::c_int
            as ::core::ffi::c_uint != 0
        || (*element).custom_state as ::core::ffi::c_uint
            & LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED as ::core::ffi::c_int
                as ::core::ffi::c_uint != 0;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_first_attribute(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return (*element).first_attr;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_next_attribute(
    mut attr: *mut lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    return (*attr).next;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_prev_attribute(
    mut attr: *mut lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    return (*attr).prev;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_last_attribute(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return (*element).last_attr;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_id_attribute(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return (*element).attr_id;
}
#[inline]
unsafe extern "C" fn lxb_dom_element_class_attribute(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return (*element).attr_class;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_interface_create(
    mut document: *mut lxb_dom_document_t,
) -> *mut lxb_dom_element_t {
    let mut element: *mut lxb_dom_element_t = ::core::ptr::null_mut::<
        lxb_dom_element_t,
    >();
    element = lexbor_mraw_calloc(
        (*document).mraw,
        ::core::mem::size_of::<lxb_dom_element_t>() as size_t,
    ) as *mut lxb_dom_element_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    let mut node: *mut lxb_dom_node_t = element as *mut lxb_dom_node_t;
    (*node).owner_document = lxb_dom_document_owner(document);
    (*node).type_0 = LXB_DOM_NODE_TYPE_ELEMENT;
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut element: *const lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    let mut new: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    new = lxb_dom_element_interface_create(document);
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    if lxb_dom_element_interface_copy(new, element)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_dom_element_interface_destroy(new);
    }
    return new;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_interface_destroy(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    let mut attr_next: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
    lxb_dom_node_interface_destroy(element as *mut lxb_dom_node_t);
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        attr_next = (*attr).next;
        lxb_dom_attr_interface_destroy(attr);
        attr = attr_next;
    }
    return ::core::ptr::null_mut::<lxb_dom_element_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_interface_copy(
    mut dst: *mut lxb_dom_element_t,
    mut src: *const lxb_dom_element_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut document: *mut lxb_dom_document_t = ::core::ptr::null_mut::<
        lxb_dom_document_t,
    >();
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut clone: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    status = lxb_dom_node_interface_copy(
        &raw mut (*dst).node,
        &raw const (*src).node,
        false_0 != 0,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    document = (*(dst as *mut lxb_dom_node_t)).owner_document;
    attr = (*src).first_attr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        clone = lxb_dom_attr_interface_clone(document, attr);
        if php_zend_type_core::ptr_is_absent(clone.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        lxb_dom_element_attr_append(dst, clone);
        attr = (*attr).next;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_qualified_name_set(
    mut element: *mut lxb_dom_element_t,
    mut prefix: *const lxb_char_t,
    mut prefix_len: size_t,
    mut lname: *const lxb_char_t,
    mut lname_len: size_t,
) -> lxb_status_t {
    let mut key: *mut lxb_char_t = lname as *mut lxb_char_t;
    let mut tag_data: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    if php_zend_type_core::ptr_is_present(prefix.is_null()) && php_zend_type_core::value_is_nonzero(prefix_len) {
        key = lexbor_malloc(prefix_len.wrapping_add(lname_len).wrapping_add(2 as size_t))
            as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent(key.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        memcpy(
            key as *mut ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_len,
        );
        memcpy(
            key.offset(prefix_len.wrapping_add(1 as size_t) as isize) as *mut lxb_char_t
                as *mut ::core::ffi::c_void,
            lname as *const ::core::ffi::c_void,
            lname_len,
        );
        lname_len = prefix_len.wrapping_add(lname_len).wrapping_add(1 as size_t);
        *key.offset(prefix_len as isize) = ':' as i32 as lxb_char_t;
        *key.offset(lname_len as isize) = '\0' as i32 as lxb_char_t;
    }
    tag_data = lxb_tag_append(
        (*(*element).node.owner_document).tags,
        (*element).node.local_name as lxb_tag_id_t,
        key,
        lname_len,
    );
    if key != lname as *mut lxb_char_t {
        lexbor_free(key as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_absent(tag_data.is_null()) {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    (*element).qualified_name = tag_data as lxb_tag_id_t as lxb_dom_attr_id_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_create(
    mut document: *mut lxb_dom_document_t,
    mut local_name: *const lxb_char_t,
    mut lname_len: size_t,
    mut ns_link: *const lxb_char_t,
    mut ns_len: size_t,
    mut prefix: *const lxb_char_t,
    mut prefix_len: size_t,
    mut is: *const lxb_char_t,
    mut is_len: size_t,
    mut sync_custom: bool,
) -> *mut lxb_dom_element_t {
    let mut status: lxb_status_t = 0;
    let mut ns_data: *const lxb_ns_data_t = ::core::ptr::null::<lxb_ns_data_t>();
    let mut tag_data: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    let mut ns_prefix: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    let mut element: *mut lxb_dom_element_t = ::core::ptr::null_mut::<
        lxb_dom_element_t,
    >();
    ns_data = ::core::ptr::null::<lxb_ns_data_t>();
    tag_data = ::core::ptr::null::<lxb_tag_data_t>();
    ns_prefix = ::core::ptr::null::<lxb_ns_prefix_data_t>();
    tag_data = lxb_tag_append_lower((*document).tags, local_name, lname_len);
    if php_zend_type_core::ptr_is_absent(tag_data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    if php_zend_type_core::ptr_is_present(ns_link.is_null()) {
        ns_data = lxb_ns_append((*document).ns, ns_link, ns_len);
    } else {
        ns_data = lxb_ns_data_by_id(
            (*document).ns,
            LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
        );
    }
    if php_zend_type_core::ptr_is_absent(ns_data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    element = lxb_dom_document_create_interface(
        document,
        (*tag_data).tag_id,
        (*ns_data).ns_id,
    ) as *mut lxb_dom_element_t;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        ns_prefix = lxb_ns_prefix_append((*document).prefix, prefix, prefix_len);
        if php_zend_type_core::ptr_is_absent(ns_prefix.is_null()) {
            return lxb_dom_document_destroy_interface(
                element as *mut ::core::ffi::c_void,
            ) as *mut lxb_dom_element_t;
        }
        (*element).node.prefix = (*ns_prefix).prefix_id as uintptr_t;
        status = lxb_dom_element_qualified_name_set(
            element,
            prefix,
            prefix_len,
            local_name,
            lname_len,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_dom_document_destroy_interface(
                element as *mut ::core::ffi::c_void,
            ) as *mut lxb_dom_element_t;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_len) {
        status = lxb_dom_element_is_set(element, is, is_len);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_dom_document_destroy_interface(
                element as *mut ::core::ffi::c_void,
            ) as *mut lxb_dom_element_t;
        }
    }
    (*element).node.local_name = (*tag_data).tag_id as uintptr_t;
    (*element).node.ns = (*ns_data).ns_id as uintptr_t;
    if (*ns_data).ns_id == LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t
        && php_zend_type_core::value_is_nonzero(is_len)
    {
        (*element).custom_state = LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED;
    } else {
        (*element).custom_state = LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED;
    }
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_destroy(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    return lxb_dom_document_destroy_interface(element as *mut ::core::ffi::c_void)
        as *mut lxb_dom_element_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_has_attributes(
    mut element: *mut lxb_dom_element_t,
) -> bool {
    return php_zend_type_core::ptr_is_present((*element).first_attr.is_null());
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_set_attribute(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut qn_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
) -> *mut lxb_dom_attr_t {
    let mut status: lxb_status_t = 0;
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    attr = lxb_dom_element_attr_is_exist(element, qualified_name, qn_len);
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        status = lxb_dom_attr_set_value(attr, value, value_len);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return lxb_dom_attr_interface_destroy(attr);
        }
        return attr;
    }
    attr = lxb_dom_attr_interface_create((*element).node.owner_document);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    (*attr).node.ns = (*element).node.ns;
    if (*element).node.ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
        && (*(*element).node.owner_document).type_0 as ::core::ffi::c_uint
            == LXB_DOM_DOCUMENT_DTYPE_HTML as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        status = lxb_dom_attr_set_name(attr, qualified_name, qn_len, true_0 != 0);
    } else {
        status = lxb_dom_attr_set_name(attr, qualified_name, qn_len, false_0 != 0);
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_dom_attr_interface_destroy(attr);
    }
    status = lxb_dom_attr_set_value(attr, value, value_len);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_dom_attr_interface_destroy(attr);
    }
    lxb_dom_element_attr_append(element, attr);
    return attr;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_get_attribute(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut qn_len: size_t,
    mut value_len: *mut size_t,
) -> *const lxb_char_t {
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    attr = lxb_dom_element_attr_by_name(element, qualified_name, qn_len);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        if php_zend_type_core::ptr_is_present(value_len.is_null()) {
            *value_len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    return lxb_dom_attr_value(attr, value_len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_remove_attribute(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut qn_len: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut attr: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    attr = lxb_dom_element_attr_by_name(element, qualified_name, qn_len);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = lxb_dom_element_attr_remove(element, attr);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    lxb_dom_attr_interface_destroy(attr);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_has_attribute(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut qn_len: size_t,
) -> bool {
    return !lxb_dom_element_attr_by_name(element, qualified_name, qn_len).is_null();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_append(
    mut element: *mut lxb_dom_element_t,
    mut attr: *mut lxb_dom_attr_t,
) -> lxb_status_t {
    let mut exist: *mut lxb_dom_attr_t = ::core::ptr::null_mut::<lxb_dom_attr_t>();
    let mut doc: *mut lxb_dom_document_t = (*(element as *mut lxb_dom_node_t))
        .owner_document;
    if (*attr).node.local_name == LXB_DOM_ATTR_ID as ::core::ffi::c_int as uintptr_t {
        exist = (*element).attr_id;
        if php_zend_type_core::ptr_is_present(exist.is_null()) {
            lxb_dom_element_attr_remove(element, exist);
            lxb_dom_attr_interface_destroy(exist);
        }
        (*element).attr_id = attr;
    } else if (*attr).node.local_name
        == LXB_DOM_ATTR_CLASS as ::core::ffi::c_int as uintptr_t
    {
        exist = (*element).attr_class;
        if php_zend_type_core::ptr_is_present(exist.is_null()) {
            lxb_dom_element_attr_remove(element, exist);
            lxb_dom_attr_interface_destroy(exist);
        }
        (*element).attr_class = attr;
    }
    if php_zend_type_core::ptr_is_absent((*element).first_attr.is_null()) {
        (*element).first_attr = attr;
        (*element).last_attr = attr;
    } else {
        (*attr).prev = (*element).last_attr;
        (*(*element).last_attr).next = attr;
        (*element).last_attr = attr;
    }
    (*attr).owner = element;
    if (*(*doc).node_cb).insert.is_some() {
        (*(*doc).node_cb)
            .insert
            .expect("non-null function pointer")(attr as *mut lxb_dom_node_t);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_remove(
    mut element: *mut lxb_dom_element_t,
    mut attr: *mut lxb_dom_attr_t,
) -> lxb_status_t {
    lxb_dom_attr_remove(attr);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_by_name(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_dom_attr_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut attrs: *mut lexbor_hash_t = (*(*element).node.owner_document).attrs;
    let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
    if (*element).node.ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
        && (*(*element).node.owner_document).type_0 as ::core::ffi::c_uint
            == LXB_DOM_DOCUMENT_DTYPE_HTML as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        data = lxb_dom_attr_data_by_local_name(attrs, qualified_name, length);
    } else {
        data = lxb_dom_attr_data_by_qualified_name(attrs, qualified_name, length);
    }
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*attr).node.local_name == (*data).attr_id
            || (*attr).qualified_name == (*data).attr_id
        {
            return attr;
        }
        attr = (*attr).next;
    }
    return ::core::ptr::null_mut::<lxb_dom_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_by_local_name_data(
    mut element: *mut lxb_dom_element_t,
    mut data: *const lxb_dom_attr_data_t,
) -> *mut lxb_dom_attr_t {
    let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*attr).node.local_name == (*data).attr_id
            || (*attr).qualified_name == (*data).attr_id
        {
            return attr;
        }
        attr = (*attr).next;
    }
    return ::core::ptr::null_mut::<lxb_dom_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_by_id(
    mut element: *mut lxb_dom_element_t,
    mut attr_id: lxb_dom_attr_id_t,
) -> *mut lxb_dom_attr_t {
    let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*attr).node.local_name == attr_id {
            return attr;
        }
        attr = (*attr).next;
    }
    return ::core::ptr::null_mut::<lxb_dom_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_compare(
    mut first: *mut lxb_dom_element_t,
    mut second: *mut lxb_dom_element_t,
) -> bool {
    let mut f_attr: *mut lxb_dom_attr_t = (*first).first_attr;
    let mut s_attr: *mut lxb_dom_attr_t = (*second).first_attr;
    if (*first).node.local_name != (*second).node.local_name
        || (*first).node.ns != (*second).node.ns
        || (*first).qualified_name != (*second).qualified_name
    {
        return false_0 != 0;
    }
    while php_zend_type_core::ptr_is_present(f_attr.is_null()) && php_zend_type_core::ptr_is_present(s_attr.is_null()) {
        f_attr = (*f_attr).next;
        s_attr = (*s_attr).next;
    }
    if php_zend_type_core::ptr_is_present(f_attr.is_null()) || php_zend_type_core::ptr_is_present(s_attr.is_null()) {
        return false_0 != 0;
    }
    f_attr = (*first).first_attr;
    while php_zend_type_core::ptr_is_present(f_attr.is_null()) {
        s_attr = (*second).first_attr;
        while php_zend_type_core::ptr_is_present(s_attr.is_null()) {
            if lxb_dom_attr_compare(f_attr, s_attr) {
                break;
            }
            s_attr = (*s_attr).next;
        }
        if php_zend_type_core::ptr_is_absent(s_attr.is_null()) {
            return false_0 != 0;
        }
        f_attr = (*f_attr).next;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_attr_is_exist(
    mut element: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_dom_attr_t {
    let mut data: *const lxb_dom_attr_data_t = ::core::ptr::null::<
        lxb_dom_attr_data_t,
    >();
    let mut attr: *mut lxb_dom_attr_t = (*element).first_attr;
    data = lxb_dom_attr_data_by_local_name(
        (*(*element).node.owner_document).attrs,
        qualified_name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_attr_t>();
    }
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if (*attr).node.local_name == (*data).attr_id
            || (*attr).qualified_name == (*data).attr_id
        {
            return attr;
        }
        attr = (*attr).next;
    }
    return ::core::ptr::null_mut::<lxb_dom_attr_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_is_set(
    mut element: *mut lxb_dom_element_t,
    mut is: *const lxb_char_t,
    mut is_len: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*element).is_value.is_null()) {
        (*element).is_value = lexbor_mraw_calloc(
            (*(*element).node.owner_document).mraw,
            ::core::mem::size_of::<lexbor_str_t>() as size_t,
        ) as *mut lexbor_str_t;
        if php_zend_type_core::ptr_is_absent((*element).is_value.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    if (*(*element).is_value).data.is_null() {
        lexbor_str_init(
            (*element).is_value,
            (*(*element).node.owner_document).text,
            is_len,
        );
        if (*(*element).is_value).data.is_null() {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    if (*(*element).is_value).length != 0 as size_t {
        (*(*element).is_value).length = 0 as size_t;
    }
    let mut data: *mut lxb_char_t = lexbor_str_append(
        (*element).is_value,
        (*(*element).node.owner_document).text,
        is,
        is_len,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_by_id(
    mut root: *mut lxb_dom_element_t,
    mut qualified_name: *const lxb_char_t,
    mut len: size_t,
) -> *mut lxb_dom_element_t {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    node = lxb_dom_node_by_id(root as *mut lxb_dom_node_t, qualified_name, len);
    return node as *mut lxb_dom_element_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_tag_name(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qname: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    return lxb_dom_node_by_tag_name(root as *mut lxb_dom_node_t, collection, qname, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_class_name(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut class_name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_status_t {
    return lxb_dom_node_by_class_name(
        root as *mut lxb_dom_node_t,
        collection,
        class_name,
        len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_attr(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qname: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    return lxb_dom_node_by_attr(
        root as *mut lxb_dom_node_t,
        collection,
        qname,
        qname_len,
        value,
        value_len,
        case_insensitive,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_attr_begin(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qname: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    return lxb_dom_node_by_attr_begin(
        root as *mut lxb_dom_node_t,
        collection,
        qname,
        qname_len,
        value,
        value_len,
        case_insensitive,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_attr_end(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qname: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    return lxb_dom_node_by_attr_end(
        root as *mut lxb_dom_node_t,
        collection,
        qname,
        qname_len,
        value,
        value_len,
        case_insensitive,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_elements_by_attr_contain(
    mut root: *mut lxb_dom_element_t,
    mut collection: *mut lxb_dom_collection_t,
    mut qname: *const lxb_char_t,
    mut qname_len: size_t,
    mut value: *const lxb_char_t,
    mut value_len: size_t,
    mut case_insensitive: bool,
) -> lxb_status_t {
    return lxb_dom_node_by_attr_contain(
        root as *mut lxb_dom_node_t,
        collection,
        qname,
        qname_len,
        value,
        value_len,
        case_insensitive,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_qualified_name(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    if php_zend_type_core::value_is_nonzero((*element).qualified_name) {
        data = lxb_tag_data_by_id((*element).qualified_name as lxb_tag_id_t);
    } else {
        data = lxb_tag_data_by_id((*element).node.local_name as lxb_tag_id_t);
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_qualified_name_upper(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *mut lxb_tag_data_t = ::core::ptr::null_mut::<lxb_tag_data_t>();
    if (*element).upper_name == LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t
    {
        return lxb_dom_element_upper_update(element, len);
    }
    data = (*element).upper_name as *mut lxb_tag_data_t;
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw mut (*data).entry);
}
unsafe extern "C" fn lxb_dom_element_upper_update(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut length: size_t = 0;
    let mut data: *mut lxb_tag_data_t = ::core::ptr::null_mut::<lxb_tag_data_t>();
    let mut name: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    (*element).upper_name != LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_dom_attr_id_t;
    name = lxb_dom_element_qualified_name(element, &raw mut length);
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        return ::core::ptr::null::<lxb_char_t>();
    }
    data = lexbor_hash_insert(
        (*(*element).node.owner_document).tags,
        lexbor_hash_insert_upper,
        name,
        length,
    ) as *mut lxb_tag_data_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null::<lxb_char_t>();
    }
    (*data).tag_id = (*element).node.local_name as lxb_tag_id_t;
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = length;
    }
    (*element).upper_name = data as lxb_tag_id_t as lxb_dom_attr_id_t;
    return lexbor_hash_entry_str(&raw mut (*data).entry);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_local_name(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_tag_data_t = ::core::ptr::null::<lxb_tag_data_t>();
    data = lxb_tag_data_by_id((*element).node.local_name as lxb_tag_id_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        if php_zend_type_core::ptr_is_present(len.is_null()) {
            *len = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_prefix(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_ns_prefix_data_t = ::core::ptr::null::<
        lxb_ns_prefix_data_t,
    >();
    if !((*element).node.prefix == LXB_NS__UNDEF as ::core::ffi::c_int as uintptr_t) {
        data = lxb_ns_prefix_data_by_id(
            (*(*element).node.owner_document).tags,
            (*element).node.prefix as lxb_ns_prefix_id_t,
        );
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            return lexbor_hash_entry_str(&raw const (*data).entry);
        }
    }
    if php_zend_type_core::ptr_is_present(len.is_null()) {
        *len = 0 as size_t;
    }
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_tag_name(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut doc: *mut lxb_dom_document_t = (*(element as *mut lxb_dom_node_t))
        .owner_document;
    if (*element).node.ns != LXB_NS_HTML as ::core::ffi::c_int as uintptr_t
        || (*doc).type_0 as ::core::ffi::c_uint
            != LXB_DOM_DOCUMENT_DTYPE_HTML as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_dom_element_qualified_name(element, len);
    }
    return lxb_dom_element_qualified_name_upper(element, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_id_noi(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_element_id(element, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_class_noi(
    mut element: *mut lxb_dom_element_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_dom_element_class(element, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_is_custom_noi(
    mut element: *mut lxb_dom_element_t,
) -> bool {
    return lxb_dom_element_is_custom(element);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_custom_is_defined_noi(
    mut element: *mut lxb_dom_element_t,
) -> bool {
    return lxb_dom_element_custom_is_defined(element);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_first_attribute_noi(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_first_attribute(element);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_next_attribute_noi(
    mut attr: *mut lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_next_attribute(attr);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_prev_attribute_noi(
    mut attr: *mut lxb_dom_attr_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_prev_attribute(attr);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_last_attribute_noi(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_last_attribute(element);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_id_attribute_noi(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_id_attribute(element);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_dom_element_class_attribute_noi(
    mut element: *mut lxb_dom_element_t,
) -> *mut lxb_dom_attr_t {
    return lxb_dom_element_class_attribute(element);
}
