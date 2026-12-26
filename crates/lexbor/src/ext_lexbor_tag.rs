#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    static mut lexbor_hash_insert_raw: *const lexbor_hash_insert_t;
    static mut lexbor_hash_insert_lower: *const lexbor_hash_insert_t;
    static mut lexbor_hash_search_lower: *const lexbor_hash_search_t;
    fn lexbor_hash_insert(
        hash: *mut lexbor_hash_t,
        insert: *const lexbor_hash_insert_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_hash_search(
        hash: *mut lexbor_hash_t,
        search: *const lexbor_hash_search_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_shs_entry_get_static(
        tree: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        size: size_t,
    ) -> *const lexbor_shs_entry_t;
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_search {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
}
pub type lexbor_hash_cmp_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, *const lxb_char_t, size_t) -> bool,
>;
pub type lexbor_hash_id_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
>;
pub type lexbor_hash_search_t = lexbor_hash_search;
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
pub type lexbor_hash_entry = php_lexbor_layout::LexborHashEntry;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
pub type lexbor_hash_t = lexbor_hash;
pub type lexbor_hash = php_lexbor_layout::LexborHash;
pub type lexbor_hash_insert_t = lexbor_hash_insert;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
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
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_mraw(
    mut hash: *const lexbor_hash_t,
) -> *mut lexbor_mraw_t {
    return (*hash).mraw;
}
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
unsafe extern "C" fn lxb_tag_name_by_id(
    mut tag_id: lxb_tag_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_tag_data_t = lxb_tag_data_by_id(tag_id);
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
#[inline]
unsafe extern "C" fn lxb_tag_name_upper_by_id(
    mut tag_id: lxb_tag_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_tag_data_t = lxb_tag_data_by_id(tag_id);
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
#[inline]
unsafe extern "C" fn lxb_tag_id_by_name(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_tag_id_t {
    let mut data: *const lxb_tag_data_t = lxb_tag_data_by_name(hash, name, len);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t;
    }
    return (*data).tag_id;
}
#[inline]
unsafe extern "C" fn lxb_tag_mraw(mut hash: *mut lexbor_hash_t) -> *mut lexbor_mraw_t {
    return lexbor_hash_mraw(hash);
}
static mut lxb_tag_res_data_default: [lxb_tag_data_t; 198] = unsafe {
    [
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#undef\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#end-of-file\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__END_OF_FILE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#text\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__TEXT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#document\0\0\0\0\0\0\0\0"),
                },
                length: 9 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__DOCUMENT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"!--\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__EM_COMMENT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"!doctype\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG__EM_DOCTYPE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_A as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"abbr\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ABBR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"acronym\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ACRONYM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"address\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ADDRESS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"altglyph\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ALTGLYPH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"altglyphdef\0\0\0\0\0\0"),
                },
                length: 11 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ALTGLYPHDEF as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"altglyphitem\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ALTGLYPHITEM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"animatecolor\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ANIMATECOLOR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"animatemotion\0\0\0\0"),
                },
                length: 13 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ANIMATEMOTION as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"animatetransform\0"),
                },
                length: 16 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ANIMATETRANSFORM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"annotation-xml\0\0\0"),
                },
                length: 14 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ANNOTATION_XML as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"applet\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_APPLET as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"area\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_AREA as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"article\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ARTICLE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"aside\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ASIDE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"audio\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_AUDIO as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_B as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"base\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BASE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"basefont\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BASEFONT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"bdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BDI as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"bdo\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BDO as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"bgsound\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BGSOUND as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"big\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BIG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"blink\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BLINK as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"blockquote\0\0\0\0\0\0\0"),
                },
                length: 10 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BLOCKQUOTE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"body\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BODY as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"br\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"button\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_BUTTON as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"canvas\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CANVAS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"caption\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CAPTION as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"center\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CENTER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"cite\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CITE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"clippath\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CLIPPATH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_CODE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"col\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_COL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"colgroup\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_COLGROUP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"data\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DATA as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"datalist\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DATALIST as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"del\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DEL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"desc\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DESC as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"details\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DETAILS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dfn\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DFN as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dialog\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DIALOG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dir\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DIR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"div\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DIV as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"dt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_DT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"em\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_EM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"embed\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_EMBED as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feblend\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEBLEND as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fecolormatrix\0\0\0\0"),
                },
                length: 13 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FECOLORMATRIX as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    long_str: b"fecomponenttransfer\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 19 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FECOMPONENTTRANSFER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fecomposite\0\0\0\0\0\0"),
                },
                length: 11 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FECOMPOSITE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feconvolvematrix\0"),
                },
                length: 16 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FECONVOLVEMATRIX as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    long_str: b"fediffuselighting\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 17 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEDIFFUSELIGHTING as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    long_str: b"fedisplacementmap\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 17 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEDISPLACEMENTMAP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fedistantlight\0\0\0"),
                },
                length: 14 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEDISTANTLIGHT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fedropshadow\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEDROPSHADOW as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feflood\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEFLOOD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fefunca\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEFUNCA as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fefuncb\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEFUNCB as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fefuncg\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEFUNCG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fefuncr\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEFUNCR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fegaussianblur\0\0\0"),
                },
                length: 14 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEGAUSSIANBLUR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feimage\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEIMAGE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"femerge\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEMERGE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"femergenode\0\0\0\0\0\0"),
                },
                length: 11 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEMERGENODE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"femorphology\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEMORPHOLOGY as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feoffset\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEOFFSET as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fepointlight\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FEPOINTLIGHT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    long_str: b"fespecularlighting\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 18 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FESPECULARLIGHTING as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fespotlight\0\0\0\0\0\0"),
                },
                length: 11 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FESPOTLIGHT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fetile\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FETILE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"feturbulence\0\0\0\0\0"),
                },
                length: 12 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FETURBULENCE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"fieldset\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FIELDSET as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"figcaption\0\0\0\0\0\0\0"),
                },
                length: 10 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FIGCAPTION as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"figure\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FIGURE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"font\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FONT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"footer\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FOOTER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"foreignobject\0\0\0\0"),
                },
                length: 13 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FOREIGNOBJECT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"form\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FORM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"frame\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FRAME as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"frameset\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_FRAMESET as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"glyphref\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_GLYPHREF as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H1 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H2 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H3 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H4 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H5 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"h6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_H6 as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"head\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_HEAD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"header\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_HEADER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"hgroup\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_HGROUP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"hr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_HR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"html\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_HTML as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"i\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_I as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"iframe\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_IFRAME as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"image\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_IMAGE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"img\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_IMG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"input\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_INPUT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"ins\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_INS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"isindex\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_ISINDEX as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"kbd\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_KBD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"keygen\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_KEYGEN as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"label\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LABEL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"legend\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LEGEND as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"li\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LI as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"lineargradient\0\0\0"),
                },
                length: 14 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LINEARGRADIENT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"link\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LINK as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"listing\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_LISTING as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"main\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MAIN as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"malignmark\0\0\0\0\0\0\0"),
                },
                length: 10 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MALIGNMARK as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"map\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MAP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mark\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MARK as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"marquee\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MARQUEE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"math\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MATH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"menu\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MENU as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"meta\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_META as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"meter\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_METER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mfenced\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MFENCED as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mglyph\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MGLYPH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MI as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mn\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MN as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mo\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MO as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"ms\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"mtext\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MTEXT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"multicol\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_MULTICOL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"nav\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NAV as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"nextid\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NEXTID as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"nobr\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NOBR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"noembed\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NOEMBED as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"noframes\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NOFRAMES as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"noscript\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_NOSCRIPT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"object\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_OBJECT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"ol\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_OL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"optgroup\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_OPTGROUP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"option\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_OPTION as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"output\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_OUTPUT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"p\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_P as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"param\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PARAM as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"path\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PATH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"picture\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PICTURE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"plaintext\0\0\0\0\0\0\0\0"),
                },
                length: 9 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PLAINTEXT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"pre\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PRE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"progress\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_PROGRESS as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_Q as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"radialgradient\0\0\0"),
                },
                length: 14 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RADIALGRADIENT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"rb\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RB as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"rp\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"rt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"rtc\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RTC as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"ruby\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_RUBY as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_S as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"samp\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SAMP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"script\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SCRIPT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"search\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SEARCH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"section\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SECTION as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"select\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SELECT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"selectedcontent\0\0"),
                },
                length: 15 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SELECTEDCONTENT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"slot\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SLOT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"small\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SMALL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"source\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SOURCE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"spacer\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SPACER as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"span\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SPAN as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"strike\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_STRIKE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"strong\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_STRONG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"style\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_STYLE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"sub\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SUB as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"summary\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 7 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SUMMARY as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"sup\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SUP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"svg\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_SVG as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"table\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TABLE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"tbody\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TBODY as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"td\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"template\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TEMPLATE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"textarea\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TEXTAREA as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"textpath\0\0\0\0\0\0\0\0\0"),
                },
                length: 8 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TEXTPATH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"tfoot\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TFOOT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"th\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TH as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"thead\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_THEAD as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"time\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TIME as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"title\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TITLE as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"tr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"track\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TRACK as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"tt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_TT as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"u\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 1 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_U as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"ul\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 2 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_UL as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"var\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_VAR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"video\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_VIDEO as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"wbr\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_WBR as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_tag_data_t {
            entry: lexbor_hash_entry {
                u: php_lexbor_layout::LexborHashEntryU {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"xmp\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            tag_id: LXB_TAG_XMP as ::core::ffi::c_int as lxb_tag_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
    ]
};
static mut lxb_tag_res_shs_data_default: [lexbor_shs_entry_t; 263] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 263];
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_append(
    mut hash: *mut lexbor_hash_t,
    mut tag_id: lxb_tag_id_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_tag_data_t {
    let mut data: *mut lxb_tag_data_t = ::core::ptr::null_mut::<lxb_tag_data_t>();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_static(
        &raw const lxb_tag_res_shs_data_default as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_tag_data_t;
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_raw, name, length)
        as *mut lxb_tag_data_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null::<lxb_tag_data_t>();
    }
    if tag_id == LXB_TAG__UNDEF as ::core::ffi::c_int as lxb_tag_id_t {
        (*data).tag_id = data as lxb_tag_id_t;
    } else {
        (*data).tag_id = tag_id;
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_append_lower(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_tag_data_t {
    let mut data: *mut lxb_tag_data_t = ::core::ptr::null_mut::<lxb_tag_data_t>();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_tag_res_shs_data_default as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_tag_data_t;
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_lower, name, length)
        as *mut lxb_tag_data_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null::<lxb_tag_data_t>();
    }
    (*data).tag_id = data as lxb_tag_id_t;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_data_by_id(
    mut tag_id: lxb_tag_id_t,
) -> *const lxb_tag_data_t {
    if tag_id >= LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as lxb_tag_id_t {
        if tag_id == LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as lxb_tag_id_t {
            return ::core::ptr::null::<lxb_tag_data_t>();
        }
        return tag_id as *const lxb_tag_data_t;
    }
    return (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
        .offset(tag_id as isize) as *const lxb_tag_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_data_by_name(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut len: size_t,
) -> *const lxb_tag_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(name.is_null()) || php_zend_type_core::value_is_zero(len) {
        return ::core::ptr::null::<lxb_tag_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_tag_res_shs_data_default as *const lexbor_shs_entry_t,
        name,
        len,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_tag_data_t;
    }
    return lexbor_hash_search(hash, lexbor_hash_search_lower, name, len)
        as *const lxb_tag_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_name_by_id_noi(
    mut tag_id: lxb_tag_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_tag_name_by_id(tag_id, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_name_upper_by_id_noi(
    mut tag_id: lxb_tag_id_t,
    mut len: *mut size_t,
) -> *const lxb_char_t {
    return lxb_tag_name_upper_by_id(tag_id, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_id_by_name_noi(
    mut hash: *mut lexbor_hash_t,
    mut name: *const lxb_char_t,
    mut len: size_t,
) -> lxb_tag_id_t {
    return lxb_tag_id_by_name(hash, name, len);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_tag_mraw_noi(
    mut hash: *mut lexbor_hash_t,
) -> *mut lexbor_mraw_t {
    return lxb_tag_mraw(hash);
}
unsafe extern "C" fn run_static_initializers() {
    lxb_tag_res_shs_data_default = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 262 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"radialgradient\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(153 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fecomponenttransfer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(58 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"abbr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 1 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feflood\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(65 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"marquee\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(121 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feblend\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(56 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 4 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"optgroup\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(142 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"video\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(195 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 10 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"u\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(192 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iframe\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(103 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"animatecolor\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(13 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"output\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(144 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"figcaption\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(82 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mglyph\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(127 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"!--\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fefuncg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(68 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"aside\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(173 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"strike\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(171 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"header\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(98 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"glyphref\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(90 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 23 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"label\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(111 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feconvolvematrix\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(60 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"altglyphdef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"title\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(188 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"head\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(97 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"noframes\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(138 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"code\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(39 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 30 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(154 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 5 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(29 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"image\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(104 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"col\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 8 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"object\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(140 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 12 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"template\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(181 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 36 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(92 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 13 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lineargradient\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(114 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"math\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(122 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"base\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(23 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 45 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(52 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 14 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"del\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(45 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 16 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"svg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(177 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 17 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dir\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(50 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"article\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"strong\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(172 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dialog\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(49 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"details\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(47 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"textpath\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(183 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 52 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mark\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(120 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"basefont\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fediffuselighting\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(61 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fespecularlighting\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(77 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blockquote\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"script\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(161 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 58 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"malignmark\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(118 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(100 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 18 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"source\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(168 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 19 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mn\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(129 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"select\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(164 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"main\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(117 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 20 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fieldset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(81 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 62 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ins\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(107 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"frameset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(89 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"button\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fecolormatrix\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(57 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"q\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(152 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"animatemotion\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(187 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 21 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(178 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 25 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(96 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 26 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(37 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 28 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"img\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(105 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 34 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fepointlight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(76 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"audio\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(21 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#end-of-file\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(1 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"noscript\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(139 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"foreignobject\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(86 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 77 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"selectedcontent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(165 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"spacer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(169 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"samp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(160 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"altglyphitem\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"data\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(42 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mtext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(132 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"path\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(147 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"input\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(106 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"th\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(185 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 38 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"p\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(145 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(53 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"animatetransform\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"datalist\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(43 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"b\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 46 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nextid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(135 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 47 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"noembed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(137 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(167 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nav\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(134 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"slot\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(166 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"search\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(162 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(84 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 53 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bgsound\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(27 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"param\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(146 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"figure\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(83 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feoffset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(75 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 60 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#text\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(2 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"femerge\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(72 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fespotlight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(78 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 66 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"form\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(87 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 72 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#document\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 76 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fedistantlight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(63 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"track\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(190 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(93 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 78 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"femergenode\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(73 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(102 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ul\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(193 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(91 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tbody\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(179 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"altglyph\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(10 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"legend\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(112 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 117 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"address\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sup\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(176 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"body\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(31 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 79 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"caption\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"acronym\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(8 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"option\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(143 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"progress\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(151 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 124 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fegaussianblur\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(70 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(128 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 80 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dfn\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(48 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"a\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 87 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"listing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(116 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 88 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"span\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(170 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"area\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"clippath\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(38 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"section\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(163 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"li\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(113 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 89 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"html\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(101 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fedropshadow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(64 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"embed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(55 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"multicol\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(133 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"var\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(194 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 93 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(155 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"link\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(115 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(130 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"annotation-xml\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fedisplacementmap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(62 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"center\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(36 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fefuncb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(67 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"meter\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(125 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(191 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"big\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(28 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 94 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tfoot\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(184 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"desc\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(46 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 96 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"isindex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(108 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"menu\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(123 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hgroup\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(99 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wbr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(196 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pre\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(150 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 98 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"picture\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(148 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(94 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"meta\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(124 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 99 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rtc\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(157 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"frame\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(88 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fetile\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(79 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 100 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feimage\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(71 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 103 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xmp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(197 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fecomposite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(59 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 110 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"feturbulence\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(80 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"summary\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(175 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mfenced\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(126 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sub\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(174 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"colgroup\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(41 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dd\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(44 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 112 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"div\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(51 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"textarea\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(182 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"!doctype\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"applet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"br\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(32 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 113 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"keygen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(110 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"kbd\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(109 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"plaintext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(149 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(159 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bdo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(26 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"td\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(180 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fefunca\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(66 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ol\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(141 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"thead\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(186 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nobr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(136 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 115 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(189 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"map\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(119 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(0 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 116 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"em\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(54 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bdi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(25 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"femorphology\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(74 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ms\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(131 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 120 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"footer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(85 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fefuncr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(69 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(156 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 122 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"h5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(95 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(158 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 123 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"canvas\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_tag_res_data_default as *const lxb_tag_data_t)
                .offset(34 as ::core::ffi::c_int as isize) as *const lxb_tag_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
