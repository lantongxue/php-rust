#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lxb_css_unit_by_id(id: lxb_css_type_t) -> *const lxb_css_data_t;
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
    fn lexbor_conv_long_to_data(
        num: ::core::ffi::c_long,
        buf: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
    static lexbor_str_res_map_hex_to_char_lowercase: [lxb_char_t; 17];
    static mut lexbor_str_res_char_to_two_hex_value_lowercase: [*const ::core::ffi::c_char; 257];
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
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub type lxb_css_type_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub hex: lxb_css_value_color_hex_t,
    pub rgb: lxb_css_value_color_rgba_t,
    pub hsl: lxb_css_value_color_hsla_t,
    pub hwb: lxb_css_value_color_hsla_t,
    pub lab: lxb_css_value_color_lab_t,
    pub lch: lxb_css_value_color_lch_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lch_t {
    pub l: lxb_css_value_number_percentage_t,
    pub c: lxb_css_value_number_percentage_t,
    pub h: lxb_css_value_hue_t,
    pub a: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_percentage_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub number: lxb_css_value_number_t,
    pub percentage: lxb_css_value_percentage_t,
}
pub type lxb_css_value_number_t = lxb_css_value_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
}
pub type lxb_css_value_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_hue_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub number: lxb_css_value_number_t,
    pub angle: lxb_css_value_angle_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_angle_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_angle_t,
}
pub type lxb_css_unit_angle_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_ANGLE__LAST_ENTRY: lxb_css_unit_angle_t = 26;
pub const LXB_CSS_UNIT_TURN: lxb_css_unit_angle_t = 25;
pub const LXB_CSS_UNIT_RAD: lxb_css_unit_angle_t = 24;
pub const LXB_CSS_UNIT_GRAD: lxb_css_unit_angle_t = 23;
pub const LXB_CSS_UNIT_DEG: lxb_css_unit_angle_t = 22;
pub const LXB_CSS_UNIT_ANGLE__BEGIN: lxb_css_unit_angle_t = 22;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lab_t {
    pub l: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub alpha: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hsla_t {
    pub h: lxb_css_value_hue_t,
    pub s: lxb_css_value_percentage_type_t,
    pub l: lxb_css_value_percentage_type_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_type_t {
    pub type_0: lxb_css_value_type_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_rgba_t {
    pub r: lxb_css_value_number_percentage_t,
    pub g: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_t {
    pub rgba: lxb_css_value_color_hex_rgba_t,
    pub type_0: lxb_css_value_color_hex_type_t,
}
pub type lxb_css_value_color_hex_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_8: lxb_css_value_color_hex_type_t = 3;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_6: lxb_css_value_color_hex_type_t = 2;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_4: lxb_css_value_color_hex_type_t = 1;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3: lxb_css_value_color_hex_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_rgba_t {
    pub r: uint8_t,
    pub g: uint8_t,
    pub b: uint8_t,
    pub a: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_integer_t {
    pub num: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_integer_type_t {
    pub type_0: lxb_css_value_type_t,
    pub integer: lxb_css_value_integer_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_length_percentage_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_t,
}
pub type lxb_css_unit_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT__LAST_ENTRY: lxb_css_unit_t = 34;
pub const LXB_CSS_UNIT__UNDEF: lxb_css_unit_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_percentage_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_type_t {
    pub type_0: lxb_css_value_type_t,
    pub number: lxb_css_value_number_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_type_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_percentage_type_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_length_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
}
pub type C2RustUnnamed_6 = ::core::ffi::c_uint;
pub const LXB_CSS_VALUE__LAST_ENTRY: C2RustUnnamed_6 = 373;
pub const LXB_CSS_VALUE_SIDEWAYS_LR: C2RustUnnamed_6 = 372;
pub const LXB_CSS_VALUE_SIDEWAYS_RL: C2RustUnnamed_6 = 371;
pub const LXB_CSS_VALUE_VERTICAL_LR: C2RustUnnamed_6 = 370;
pub const LXB_CSS_VALUE_VERTICAL_RL: C2RustUnnamed_6 = 369;
pub const LXB_CSS_VALUE_HORIZONTAL_TB: C2RustUnnamed_6 = 368;
pub const LXB_CSS_VALUE_CLEAR: C2RustUnnamed_6 = 367;
pub const LXB_CSS_VALUE_MAXIMUM: C2RustUnnamed_6 = 366;
pub const LXB_CSS_VALUE_MINIMUM: C2RustUnnamed_6 = 365;
pub const LXB_CSS_VALUE_BOTH: C2RustUnnamed_6 = 364;
pub const LXB_CSS_VALUE_BREAK_ALL: C2RustUnnamed_6 = 363;
pub const LXB_CSS_VALUE_KEEP_ALL: C2RustUnnamed_6 = 362;
pub const LXB_CSS_VALUE_PRE_LINE: C2RustUnnamed_6 = 361;
pub const LXB_CSS_VALUE_BREAK_SPACES: C2RustUnnamed_6 = 360;
pub const LXB_CSS_VALUE_PRE_WRAP: C2RustUnnamed_6 = 359;
pub const LXB_CSS_VALUE_PRE: C2RustUnnamed_6 = 358;
pub const LXB_CSS_VALUE_COLLAPSE: C2RustUnnamed_6 = 357;
pub const LXB_CSS_VALUE_PLAINTEXT: C2RustUnnamed_6 = 356;
pub const LXB_CSS_VALUE_ISOLATE_OVERRIDE: C2RustUnnamed_6 = 355;
pub const LXB_CSS_VALUE_BIDI_OVERRIDE: C2RustUnnamed_6 = 354;
pub const LXB_CSS_VALUE_ISOLATE: C2RustUnnamed_6 = 353;
pub const LXB_CSS_VALUE_EMBED: C2RustUnnamed_6 = 352;
pub const LXB_CSS_VALUE_FULL_SIZE_KANA: C2RustUnnamed_6 = 351;
pub const LXB_CSS_VALUE_FULL_WIDTH: C2RustUnnamed_6 = 350;
pub const LXB_CSS_VALUE_LOWERCASE: C2RustUnnamed_6 = 349;
pub const LXB_CSS_VALUE_UPPERCASE: C2RustUnnamed_6 = 348;
pub const LXB_CSS_VALUE_CAPITALIZE: C2RustUnnamed_6 = 347;
pub const LXB_CSS_VALUE_ELLIPSIS: C2RustUnnamed_6 = 346;
pub const LXB_CSS_VALUE_SIDEWAYS: C2RustUnnamed_6 = 345;
pub const LXB_CSS_VALUE_UPRIGHT: C2RustUnnamed_6 = 344;
pub const LXB_CSS_VALUE_MIXED: C2RustUnnamed_6 = 343;
pub const LXB_CSS_VALUE_INTER_CHARACTER: C2RustUnnamed_6 = 342;
pub const LXB_CSS_VALUE_INTER_WORD: C2RustUnnamed_6 = 341;
pub const LXB_CSS_VALUE_EACH_LINE: C2RustUnnamed_6 = 340;
pub const LXB_CSS_VALUE_WAVY: C2RustUnnamed_6 = 339;
pub const LXB_CSS_VALUE_BLINK: C2RustUnnamed_6 = 338;
pub const LXB_CSS_VALUE_LINE_THROUGH: C2RustUnnamed_6 = 337;
pub const LXB_CSS_VALUE_OVERLINE: C2RustUnnamed_6 = 336;
pub const LXB_CSS_VALUE_UNDERLINE: C2RustUnnamed_6 = 335;
pub const LXB_CSS_VALUE_DIGITS: C2RustUnnamed_6 = 334;
pub const LXB_CSS_VALUE_ALL: C2RustUnnamed_6 = 333;
pub const LXB_CSS_VALUE_JUSTIFY_ALL: C2RustUnnamed_6 = 332;
pub const LXB_CSS_VALUE_MATCH_PARENT: C2RustUnnamed_6 = 331;
pub const LXB_CSS_VALUE_JUSTIFY: C2RustUnnamed_6 = 330;
pub const LXB_CSS_VALUE_FIXED: C2RustUnnamed_6 = 329;
pub const LXB_CSS_VALUE_STICKY: C2RustUnnamed_6 = 328;
pub const LXB_CSS_VALUE_ABSOLUTE: C2RustUnnamed_6 = 327;
pub const LXB_CSS_VALUE_RELATIVE: C2RustUnnamed_6 = 326;
pub const LXB_CSS_VALUE_STATIC: C2RustUnnamed_6 = 325;
pub const LXB_CSS_VALUE_BREAK_WORD: C2RustUnnamed_6 = 324;
pub const LXB_CSS_VALUE_SCROLL: C2RustUnnamed_6 = 323;
pub const LXB_CSS_VALUE_CLIP: C2RustUnnamed_6 = 322;
pub const LXB_CSS_VALUE_VISIBLE: C2RustUnnamed_6 = 321;
pub const LXB_CSS_VALUE_ANYWHERE: C2RustUnnamed_6 = 320;
pub const LXB_CSS_VALUE_STRICT: C2RustUnnamed_6 = 319;
pub const LXB_CSS_VALUE_LOOSE: C2RustUnnamed_6 = 318;
pub const LXB_CSS_VALUE_MANUAL: C2RustUnnamed_6 = 317;
pub const LXB_CSS_VALUE__ANGLE: C2RustUnnamed_6 = 316;
pub const LXB_CSS_VALUE_MAX_CONTENT: C2RustUnnamed_6 = 315;
pub const LXB_CSS_VALUE_MIN_CONTENT: C2RustUnnamed_6 = 314;
pub const LXB_CSS_VALUE_ALLOW_END: C2RustUnnamed_6 = 313;
pub const LXB_CSS_VALUE_FORCE_END: C2RustUnnamed_6 = 312;
pub const LXB_CSS_VALUE_LIGHTER: C2RustUnnamed_6 = 311;
pub const LXB_CSS_VALUE_BOLDER: C2RustUnnamed_6 = 310;
pub const LXB_CSS_VALUE_BOLD: C2RustUnnamed_6 = 309;
pub const LXB_CSS_VALUE_OBLIQUE: C2RustUnnamed_6 = 308;
pub const LXB_CSS_VALUE_ITALIC: C2RustUnnamed_6 = 307;
pub const LXB_CSS_VALUE_ULTRA_EXPANDED: C2RustUnnamed_6 = 306;
pub const LXB_CSS_VALUE_EXTRA_EXPANDED: C2RustUnnamed_6 = 305;
pub const LXB_CSS_VALUE_EXPANDED: C2RustUnnamed_6 = 304;
pub const LXB_CSS_VALUE_SEMI_EXPANDED: C2RustUnnamed_6 = 303;
pub const LXB_CSS_VALUE_SEMI_CONDENSED: C2RustUnnamed_6 = 302;
pub const LXB_CSS_VALUE_CONDENSED: C2RustUnnamed_6 = 301;
pub const LXB_CSS_VALUE_EXTRA_CONDENSED: C2RustUnnamed_6 = 300;
pub const LXB_CSS_VALUE_ULTRA_CONDENSED: C2RustUnnamed_6 = 299;
pub const LXB_CSS_VALUE_NORMAL: C2RustUnnamed_6 = 298;
pub const LXB_CSS_VALUE_SMALLER: C2RustUnnamed_6 = 297;
pub const LXB_CSS_VALUE_LARGER: C2RustUnnamed_6 = 296;
pub const LXB_CSS_VALUE_XXX_LARGE: C2RustUnnamed_6 = 295;
pub const LXB_CSS_VALUE_XX_LARGE: C2RustUnnamed_6 = 294;
pub const LXB_CSS_VALUE_X_LARGE: C2RustUnnamed_6 = 293;
pub const LXB_CSS_VALUE_LARGE: C2RustUnnamed_6 = 292;
pub const LXB_CSS_VALUE_SMALL: C2RustUnnamed_6 = 291;
pub const LXB_CSS_VALUE_X_SMALL: C2RustUnnamed_6 = 290;
pub const LXB_CSS_VALUE_XX_SMALL: C2RustUnnamed_6 = 289;
pub const LXB_CSS_VALUE_UI_ROUNDED: C2RustUnnamed_6 = 288;
pub const LXB_CSS_VALUE_UI_MONOSPACE: C2RustUnnamed_6 = 287;
pub const LXB_CSS_VALUE_UI_SANS_SERIF: C2RustUnnamed_6 = 286;
pub const LXB_CSS_VALUE_UI_SERIF: C2RustUnnamed_6 = 285;
pub const LXB_CSS_VALUE_FANGSONG: C2RustUnnamed_6 = 284;
pub const LXB_CSS_VALUE_MATH: C2RustUnnamed_6 = 283;
pub const LXB_CSS_VALUE_EMOJI: C2RustUnnamed_6 = 282;
pub const LXB_CSS_VALUE_SYSTEM_UI: C2RustUnnamed_6 = 281;
pub const LXB_CSS_VALUE_MONOSPACE: C2RustUnnamed_6 = 280;
pub const LXB_CSS_VALUE_FANTASY: C2RustUnnamed_6 = 279;
pub const LXB_CSS_VALUE_CURSIVE: C2RustUnnamed_6 = 278;
pub const LXB_CSS_VALUE_SANS_SERIF: C2RustUnnamed_6 = 277;
pub const LXB_CSS_VALUE_SERIF: C2RustUnnamed_6 = 276;
pub const LXB_CSS_VALUE_PAGE: C2RustUnnamed_6 = 275;
pub const LXB_CSS_VALUE_REGION: C2RustUnnamed_6 = 274;
pub const LXB_CSS_VALUE__INTEGER: C2RustUnnamed_6 = 273;
pub const LXB_CSS_VALUE_SNAP_INLINE: C2RustUnnamed_6 = 272;
pub const LXB_CSS_VALUE_NEAR: C2RustUnnamed_6 = 271;
pub const LXB_CSS_VALUE_END: C2RustUnnamed_6 = 270;
pub const LXB_CSS_VALUE_START: C2RustUnnamed_6 = 269;
pub const LXB_CSS_VALUE_SNAP_BLOCK: C2RustUnnamed_6 = 268;
pub const LXB_CSS_VALUE_WRAP_REVERSE: C2RustUnnamed_6 = 267;
pub const LXB_CSS_VALUE_WRAP: C2RustUnnamed_6 = 266;
pub const LXB_CSS_VALUE_NOWRAP: C2RustUnnamed_6 = 265;
pub const LXB_CSS_VALUE__NUMBER: C2RustUnnamed_6 = 264;
pub const LXB_CSS_VALUE_COLUMN_REVERSE: C2RustUnnamed_6 = 263;
pub const LXB_CSS_VALUE_COLUMN: C2RustUnnamed_6 = 262;
pub const LXB_CSS_VALUE_ROW_REVERSE: C2RustUnnamed_6 = 261;
pub const LXB_CSS_VALUE_ROW: C2RustUnnamed_6 = 260;
pub const LXB_CSS_VALUE_CONTENT: C2RustUnnamed_6 = 259;
pub const LXB_CSS_VALUE_HANGING: C2RustUnnamed_6 = 258;
pub const LXB_CSS_VALUE_INLINE_GRID: C2RustUnnamed_6 = 257;
pub const LXB_CSS_VALUE_INLINE_FLEX: C2RustUnnamed_6 = 256;
pub const LXB_CSS_VALUE_INLINE_TABLE: C2RustUnnamed_6 = 255;
pub const LXB_CSS_VALUE_INLINE_BLOCK: C2RustUnnamed_6 = 254;
pub const LXB_CSS_VALUE_CONTENTS: C2RustUnnamed_6 = 253;
pub const LXB_CSS_VALUE_RUBY_TEXT_CONTAINER: C2RustUnnamed_6 = 252;
pub const LXB_CSS_VALUE_RUBY_BASE_CONTAINER: C2RustUnnamed_6 = 251;
pub const LXB_CSS_VALUE_RUBY_TEXT: C2RustUnnamed_6 = 250;
pub const LXB_CSS_VALUE_RUBY_BASE: C2RustUnnamed_6 = 249;
pub const LXB_CSS_VALUE_TABLE_CAPTION: C2RustUnnamed_6 = 248;
pub const LXB_CSS_VALUE_TABLE_COLUMN: C2RustUnnamed_6 = 247;
pub const LXB_CSS_VALUE_TABLE_COLUMN_GROUP: C2RustUnnamed_6 = 246;
pub const LXB_CSS_VALUE_TABLE_CELL: C2RustUnnamed_6 = 245;
pub const LXB_CSS_VALUE_TABLE_ROW: C2RustUnnamed_6 = 244;
pub const LXB_CSS_VALUE_TABLE_FOOTER_GROUP: C2RustUnnamed_6 = 243;
pub const LXB_CSS_VALUE_TABLE_HEADER_GROUP: C2RustUnnamed_6 = 242;
pub const LXB_CSS_VALUE_TABLE_ROW_GROUP: C2RustUnnamed_6 = 241;
pub const LXB_CSS_VALUE_LIST_ITEM: C2RustUnnamed_6 = 240;
pub const LXB_CSS_VALUE_RUBY: C2RustUnnamed_6 = 239;
pub const LXB_CSS_VALUE_GRID: C2RustUnnamed_6 = 238;
pub const LXB_CSS_VALUE_FLEX: C2RustUnnamed_6 = 237;
pub const LXB_CSS_VALUE_TABLE: C2RustUnnamed_6 = 236;
pub const LXB_CSS_VALUE_FLOW_ROOT: C2RustUnnamed_6 = 235;
pub const LXB_CSS_VALUE_FLOW: C2RustUnnamed_6 = 234;
pub const LXB_CSS_VALUE_RUN_IN: C2RustUnnamed_6 = 233;
pub const LXB_CSS_VALUE_INLINE: C2RustUnnamed_6 = 232;
pub const LXB_CSS_VALUE_BLOCK: C2RustUnnamed_6 = 231;
pub const LXB_CSS_VALUE_RTL: C2RustUnnamed_6 = 230;
pub const LXB_CSS_VALUE_LTR: C2RustUnnamed_6 = 229;
pub const LXB_CSS_VALUE_COLOR: C2RustUnnamed_6 = 228;
pub const LXB_CSS_VALUE_OKLCH: C2RustUnnamed_6 = 227;
pub const LXB_CSS_VALUE_OKLAB: C2RustUnnamed_6 = 226;
pub const LXB_CSS_VALUE_LCH: C2RustUnnamed_6 = 225;
pub const LXB_CSS_VALUE_LAB: C2RustUnnamed_6 = 224;
pub const LXB_CSS_VALUE_HWB: C2RustUnnamed_6 = 223;
pub const LXB_CSS_VALUE_HSLA: C2RustUnnamed_6 = 222;
pub const LXB_CSS_VALUE_HSL: C2RustUnnamed_6 = 221;
pub const LXB_CSS_VALUE_RGBA: C2RustUnnamed_6 = 220;
pub const LXB_CSS_VALUE_RGB: C2RustUnnamed_6 = 219;
pub const LXB_CSS_VALUE_ACCENTCOLORTEXT: C2RustUnnamed_6 = 218;
pub const LXB_CSS_VALUE_ACCENTCOLOR: C2RustUnnamed_6 = 217;
pub const LXB_CSS_VALUE_GRAYTEXT: C2RustUnnamed_6 = 216;
pub const LXB_CSS_VALUE_MARKTEXT: C2RustUnnamed_6 = 215;
pub const LXB_CSS_VALUE_MARK: C2RustUnnamed_6 = 214;
pub const LXB_CSS_VALUE_SELECTEDITEMTEXT: C2RustUnnamed_6 = 213;
pub const LXB_CSS_VALUE_SELECTEDITEM: C2RustUnnamed_6 = 212;
pub const LXB_CSS_VALUE_HIGHLIGHTTEXT: C2RustUnnamed_6 = 211;
pub const LXB_CSS_VALUE_HIGHLIGHT: C2RustUnnamed_6 = 210;
pub const LXB_CSS_VALUE_FIELDTEXT: C2RustUnnamed_6 = 209;
pub const LXB_CSS_VALUE_FIELD: C2RustUnnamed_6 = 208;
pub const LXB_CSS_VALUE_BUTTONBORDER: C2RustUnnamed_6 = 207;
pub const LXB_CSS_VALUE_BUTTONTEXT: C2RustUnnamed_6 = 206;
pub const LXB_CSS_VALUE_BUTTONFACE: C2RustUnnamed_6 = 205;
pub const LXB_CSS_VALUE_ACTIVETEXT: C2RustUnnamed_6 = 204;
pub const LXB_CSS_VALUE_VISITEDTEXT: C2RustUnnamed_6 = 203;
pub const LXB_CSS_VALUE_LINKTEXT: C2RustUnnamed_6 = 202;
pub const LXB_CSS_VALUE_CANVASTEXT: C2RustUnnamed_6 = 201;
pub const LXB_CSS_VALUE_CANVAS: C2RustUnnamed_6 = 200;
pub const LXB_CSS_VALUE_YELLOWGREEN: C2RustUnnamed_6 = 199;
pub const LXB_CSS_VALUE_YELLOW: C2RustUnnamed_6 = 198;
pub const LXB_CSS_VALUE_WHITESMOKE: C2RustUnnamed_6 = 197;
pub const LXB_CSS_VALUE_WHITE: C2RustUnnamed_6 = 196;
pub const LXB_CSS_VALUE_WHEAT: C2RustUnnamed_6 = 195;
pub const LXB_CSS_VALUE_VIOLET: C2RustUnnamed_6 = 194;
pub const LXB_CSS_VALUE_TURQUOISE: C2RustUnnamed_6 = 193;
pub const LXB_CSS_VALUE_TOMATO: C2RustUnnamed_6 = 192;
pub const LXB_CSS_VALUE_THISTLE: C2RustUnnamed_6 = 191;
pub const LXB_CSS_VALUE_TEAL: C2RustUnnamed_6 = 190;
pub const LXB_CSS_VALUE_TAN: C2RustUnnamed_6 = 189;
pub const LXB_CSS_VALUE_STEELBLUE: C2RustUnnamed_6 = 188;
pub const LXB_CSS_VALUE_SPRINGGREEN: C2RustUnnamed_6 = 187;
pub const LXB_CSS_VALUE_SNOW: C2RustUnnamed_6 = 186;
pub const LXB_CSS_VALUE_SLATEGREY: C2RustUnnamed_6 = 185;
pub const LXB_CSS_VALUE_SLATEGRAY: C2RustUnnamed_6 = 184;
pub const LXB_CSS_VALUE_SLATEBLUE: C2RustUnnamed_6 = 183;
pub const LXB_CSS_VALUE_SKYBLUE: C2RustUnnamed_6 = 182;
pub const LXB_CSS_VALUE_SILVER: C2RustUnnamed_6 = 181;
pub const LXB_CSS_VALUE_SIENNA: C2RustUnnamed_6 = 180;
pub const LXB_CSS_VALUE_SEASHELL: C2RustUnnamed_6 = 179;
pub const LXB_CSS_VALUE_SEAGREEN: C2RustUnnamed_6 = 178;
pub const LXB_CSS_VALUE_SANDYBROWN: C2RustUnnamed_6 = 177;
pub const LXB_CSS_VALUE_SALMON: C2RustUnnamed_6 = 176;
pub const LXB_CSS_VALUE_SADDLEBROWN: C2RustUnnamed_6 = 175;
pub const LXB_CSS_VALUE_ROYALBLUE: C2RustUnnamed_6 = 174;
pub const LXB_CSS_VALUE_ROSYBROWN: C2RustUnnamed_6 = 173;
pub const LXB_CSS_VALUE_RED: C2RustUnnamed_6 = 172;
pub const LXB_CSS_VALUE_REBECCAPURPLE: C2RustUnnamed_6 = 171;
pub const LXB_CSS_VALUE_PURPLE: C2RustUnnamed_6 = 170;
pub const LXB_CSS_VALUE_POWDERBLUE: C2RustUnnamed_6 = 169;
pub const LXB_CSS_VALUE_PLUM: C2RustUnnamed_6 = 168;
pub const LXB_CSS_VALUE_PINK: C2RustUnnamed_6 = 167;
pub const LXB_CSS_VALUE_PERU: C2RustUnnamed_6 = 166;
pub const LXB_CSS_VALUE_PEACHPUFF: C2RustUnnamed_6 = 165;
pub const LXB_CSS_VALUE_PAPAYAWHIP: C2RustUnnamed_6 = 164;
pub const LXB_CSS_VALUE_PALEVIOLETRED: C2RustUnnamed_6 = 163;
pub const LXB_CSS_VALUE_PALETURQUOISE: C2RustUnnamed_6 = 162;
pub const LXB_CSS_VALUE_PALEGREEN: C2RustUnnamed_6 = 161;
pub const LXB_CSS_VALUE_PALEGOLDENROD: C2RustUnnamed_6 = 160;
pub const LXB_CSS_VALUE_ORCHID: C2RustUnnamed_6 = 159;
pub const LXB_CSS_VALUE_ORANGERED: C2RustUnnamed_6 = 158;
pub const LXB_CSS_VALUE_ORANGE: C2RustUnnamed_6 = 157;
pub const LXB_CSS_VALUE_OLIVEDRAB: C2RustUnnamed_6 = 156;
pub const LXB_CSS_VALUE_OLIVE: C2RustUnnamed_6 = 155;
pub const LXB_CSS_VALUE_OLDLACE: C2RustUnnamed_6 = 154;
pub const LXB_CSS_VALUE_NAVY: C2RustUnnamed_6 = 153;
pub const LXB_CSS_VALUE_NAVAJOWHITE: C2RustUnnamed_6 = 152;
pub const LXB_CSS_VALUE_MOCCASIN: C2RustUnnamed_6 = 151;
pub const LXB_CSS_VALUE_MISTYROSE: C2RustUnnamed_6 = 150;
pub const LXB_CSS_VALUE_MINTCREAM: C2RustUnnamed_6 = 149;
pub const LXB_CSS_VALUE_MIDNIGHTBLUE: C2RustUnnamed_6 = 148;
pub const LXB_CSS_VALUE_MEDIUMVIOLETRED: C2RustUnnamed_6 = 147;
pub const LXB_CSS_VALUE_MEDIUMTURQUOISE: C2RustUnnamed_6 = 146;
pub const LXB_CSS_VALUE_MEDIUMSPRINGGREEN: C2RustUnnamed_6 = 145;
pub const LXB_CSS_VALUE_MEDIUMSLATEBLUE: C2RustUnnamed_6 = 144;
pub const LXB_CSS_VALUE_MEDIUMSEAGREEN: C2RustUnnamed_6 = 143;
pub const LXB_CSS_VALUE_MEDIUMPURPLE: C2RustUnnamed_6 = 142;
pub const LXB_CSS_VALUE_MEDIUMORCHID: C2RustUnnamed_6 = 141;
pub const LXB_CSS_VALUE_MEDIUMBLUE: C2RustUnnamed_6 = 140;
pub const LXB_CSS_VALUE_MEDIUMAQUAMARINE: C2RustUnnamed_6 = 139;
pub const LXB_CSS_VALUE_MAROON: C2RustUnnamed_6 = 138;
pub const LXB_CSS_VALUE_MAGENTA: C2RustUnnamed_6 = 137;
pub const LXB_CSS_VALUE_LINEN: C2RustUnnamed_6 = 136;
pub const LXB_CSS_VALUE_LIMEGREEN: C2RustUnnamed_6 = 135;
pub const LXB_CSS_VALUE_LIME: C2RustUnnamed_6 = 134;
pub const LXB_CSS_VALUE_LIGHTYELLOW: C2RustUnnamed_6 = 133;
pub const LXB_CSS_VALUE_LIGHTSTEELBLUE: C2RustUnnamed_6 = 132;
pub const LXB_CSS_VALUE_LIGHTSLATEGREY: C2RustUnnamed_6 = 131;
pub const LXB_CSS_VALUE_LIGHTSLATEGRAY: C2RustUnnamed_6 = 130;
pub const LXB_CSS_VALUE_LIGHTSKYBLUE: C2RustUnnamed_6 = 129;
pub const LXB_CSS_VALUE_LIGHTSEAGREEN: C2RustUnnamed_6 = 128;
pub const LXB_CSS_VALUE_LIGHTSALMON: C2RustUnnamed_6 = 127;
pub const LXB_CSS_VALUE_LIGHTPINK: C2RustUnnamed_6 = 126;
pub const LXB_CSS_VALUE_LIGHTGREY: C2RustUnnamed_6 = 125;
pub const LXB_CSS_VALUE_LIGHTGREEN: C2RustUnnamed_6 = 124;
pub const LXB_CSS_VALUE_LIGHTGRAY: C2RustUnnamed_6 = 123;
pub const LXB_CSS_VALUE_LIGHTGOLDENRODYELLOW: C2RustUnnamed_6 = 122;
pub const LXB_CSS_VALUE_LIGHTCYAN: C2RustUnnamed_6 = 121;
pub const LXB_CSS_VALUE_LIGHTCORAL: C2RustUnnamed_6 = 120;
pub const LXB_CSS_VALUE_LIGHTBLUE: C2RustUnnamed_6 = 119;
pub const LXB_CSS_VALUE_LEMONCHIFFON: C2RustUnnamed_6 = 118;
pub const LXB_CSS_VALUE_LAWNGREEN: C2RustUnnamed_6 = 117;
pub const LXB_CSS_VALUE_LAVENDERBLUSH: C2RustUnnamed_6 = 116;
pub const LXB_CSS_VALUE_LAVENDER: C2RustUnnamed_6 = 115;
pub const LXB_CSS_VALUE_KHAKI: C2RustUnnamed_6 = 114;
pub const LXB_CSS_VALUE_IVORY: C2RustUnnamed_6 = 113;
pub const LXB_CSS_VALUE_INDIGO: C2RustUnnamed_6 = 112;
pub const LXB_CSS_VALUE_INDIANRED: C2RustUnnamed_6 = 111;
pub const LXB_CSS_VALUE_HOTPINK: C2RustUnnamed_6 = 110;
pub const LXB_CSS_VALUE_HONEYDEW: C2RustUnnamed_6 = 109;
pub const LXB_CSS_VALUE_GREY: C2RustUnnamed_6 = 108;
pub const LXB_CSS_VALUE_GREENYELLOW: C2RustUnnamed_6 = 107;
pub const LXB_CSS_VALUE_GREEN: C2RustUnnamed_6 = 106;
pub const LXB_CSS_VALUE_GRAY: C2RustUnnamed_6 = 105;
pub const LXB_CSS_VALUE_GOLDENROD: C2RustUnnamed_6 = 104;
pub const LXB_CSS_VALUE_GOLD: C2RustUnnamed_6 = 103;
pub const LXB_CSS_VALUE_GHOSTWHITE: C2RustUnnamed_6 = 102;
pub const LXB_CSS_VALUE_GAINSBORO: C2RustUnnamed_6 = 101;
pub const LXB_CSS_VALUE_FUCHSIA: C2RustUnnamed_6 = 100;
pub const LXB_CSS_VALUE_FORESTGREEN: C2RustUnnamed_6 = 99;
pub const LXB_CSS_VALUE_FLORALWHITE: C2RustUnnamed_6 = 98;
pub const LXB_CSS_VALUE_FIREBRICK: C2RustUnnamed_6 = 97;
pub const LXB_CSS_VALUE_DODGERBLUE: C2RustUnnamed_6 = 96;
pub const LXB_CSS_VALUE_DIMGREY: C2RustUnnamed_6 = 95;
pub const LXB_CSS_VALUE_DIMGRAY: C2RustUnnamed_6 = 94;
pub const LXB_CSS_VALUE_DEEPSKYBLUE: C2RustUnnamed_6 = 93;
pub const LXB_CSS_VALUE_DEEPPINK: C2RustUnnamed_6 = 92;
pub const LXB_CSS_VALUE_DARKVIOLET: C2RustUnnamed_6 = 91;
pub const LXB_CSS_VALUE_DARKTURQUOISE: C2RustUnnamed_6 = 90;
pub const LXB_CSS_VALUE_DARKSLATEGREY: C2RustUnnamed_6 = 89;
pub const LXB_CSS_VALUE_DARKSLATEGRAY: C2RustUnnamed_6 = 88;
pub const LXB_CSS_VALUE_DARKSLATEBLUE: C2RustUnnamed_6 = 87;
pub const LXB_CSS_VALUE_DARKSEAGREEN: C2RustUnnamed_6 = 86;
pub const LXB_CSS_VALUE_DARKSALMON: C2RustUnnamed_6 = 85;
pub const LXB_CSS_VALUE_DARKRED: C2RustUnnamed_6 = 84;
pub const LXB_CSS_VALUE_DARKORCHID: C2RustUnnamed_6 = 83;
pub const LXB_CSS_VALUE_DARKORANGE: C2RustUnnamed_6 = 82;
pub const LXB_CSS_VALUE_DARKOLIVEGREEN: C2RustUnnamed_6 = 81;
pub const LXB_CSS_VALUE_DARKMAGENTA: C2RustUnnamed_6 = 80;
pub const LXB_CSS_VALUE_DARKKHAKI: C2RustUnnamed_6 = 79;
pub const LXB_CSS_VALUE_DARKGREY: C2RustUnnamed_6 = 78;
pub const LXB_CSS_VALUE_DARKGREEN: C2RustUnnamed_6 = 77;
pub const LXB_CSS_VALUE_DARKGRAY: C2RustUnnamed_6 = 76;
pub const LXB_CSS_VALUE_DARKGOLDENROD: C2RustUnnamed_6 = 75;
pub const LXB_CSS_VALUE_DARKCYAN: C2RustUnnamed_6 = 74;
pub const LXB_CSS_VALUE_DARKBLUE: C2RustUnnamed_6 = 73;
pub const LXB_CSS_VALUE_CYAN: C2RustUnnamed_6 = 72;
pub const LXB_CSS_VALUE_CRIMSON: C2RustUnnamed_6 = 71;
pub const LXB_CSS_VALUE_CORNSILK: C2RustUnnamed_6 = 70;
pub const LXB_CSS_VALUE_CORNFLOWERBLUE: C2RustUnnamed_6 = 69;
pub const LXB_CSS_VALUE_CORAL: C2RustUnnamed_6 = 68;
pub const LXB_CSS_VALUE_CHOCOLATE: C2RustUnnamed_6 = 67;
pub const LXB_CSS_VALUE_CHARTREUSE: C2RustUnnamed_6 = 66;
pub const LXB_CSS_VALUE_CADETBLUE: C2RustUnnamed_6 = 65;
pub const LXB_CSS_VALUE_BURLYWOOD: C2RustUnnamed_6 = 64;
pub const LXB_CSS_VALUE_BROWN: C2RustUnnamed_6 = 63;
pub const LXB_CSS_VALUE_BLUEVIOLET: C2RustUnnamed_6 = 62;
pub const LXB_CSS_VALUE_BLUE: C2RustUnnamed_6 = 61;
pub const LXB_CSS_VALUE_BLANCHEDALMOND: C2RustUnnamed_6 = 60;
pub const LXB_CSS_VALUE_BLACK: C2RustUnnamed_6 = 59;
pub const LXB_CSS_VALUE_BISQUE: C2RustUnnamed_6 = 58;
pub const LXB_CSS_VALUE_BEIGE: C2RustUnnamed_6 = 57;
pub const LXB_CSS_VALUE_AZURE: C2RustUnnamed_6 = 56;
pub const LXB_CSS_VALUE_AQUAMARINE: C2RustUnnamed_6 = 55;
pub const LXB_CSS_VALUE_AQUA: C2RustUnnamed_6 = 54;
pub const LXB_CSS_VALUE_ANTIQUEWHITE: C2RustUnnamed_6 = 53;
pub const LXB_CSS_VALUE_ALICEBLUE: C2RustUnnamed_6 = 52;
pub const LXB_CSS_VALUE_HEX: C2RustUnnamed_6 = 51;
pub const LXB_CSS_VALUE_TRANSPARENT: C2RustUnnamed_6 = 50;
pub const LXB_CSS_VALUE_CURRENTCOLOR: C2RustUnnamed_6 = 49;
pub const LXB_CSS_VALUE_RIGHT: C2RustUnnamed_6 = 48;
pub const LXB_CSS_VALUE_LEFT: C2RustUnnamed_6 = 47;
pub const LXB_CSS_VALUE_BLOCK_END: C2RustUnnamed_6 = 46;
pub const LXB_CSS_VALUE_BLOCK_START: C2RustUnnamed_6 = 45;
pub const LXB_CSS_VALUE_INLINE_END: C2RustUnnamed_6 = 44;
pub const LXB_CSS_VALUE_INLINE_START: C2RustUnnamed_6 = 43;
pub const LXB_CSS_VALUE_BORDER_BOX: C2RustUnnamed_6 = 42;
pub const LXB_CSS_VALUE_CONTENT_BOX: C2RustUnnamed_6 = 41;
pub const LXB_CSS_VALUE_OUTSET: C2RustUnnamed_6 = 40;
pub const LXB_CSS_VALUE_INSET: C2RustUnnamed_6 = 39;
pub const LXB_CSS_VALUE_RIDGE: C2RustUnnamed_6 = 38;
pub const LXB_CSS_VALUE_GROOVE: C2RustUnnamed_6 = 37;
pub const LXB_CSS_VALUE_DOUBLE: C2RustUnnamed_6 = 36;
pub const LXB_CSS_VALUE_SOLID: C2RustUnnamed_6 = 35;
pub const LXB_CSS_VALUE_DASHED: C2RustUnnamed_6 = 34;
pub const LXB_CSS_VALUE_DOTTED: C2RustUnnamed_6 = 33;
pub const LXB_CSS_VALUE_HIDDEN: C2RustUnnamed_6 = 32;
pub const LXB_CSS_VALUE_NONE: C2RustUnnamed_6 = 31;
pub const LXB_CSS_VALUE_THICK: C2RustUnnamed_6 = 30;
pub const LXB_CSS_VALUE_MEDIUM: C2RustUnnamed_6 = 29;
pub const LXB_CSS_VALUE_THIN: C2RustUnnamed_6 = 28;
pub const LXB_CSS_VALUE_LAST: C2RustUnnamed_6 = 27;
pub const LXB_CSS_VALUE_FIRST: C2RustUnnamed_6 = 26;
pub const LXB_CSS_VALUE_BOTTOM: C2RustUnnamed_6 = 25;
pub const LXB_CSS_VALUE_TOP: C2RustUnnamed_6 = 24;
pub const LXB_CSS_VALUE_SUPER: C2RustUnnamed_6 = 23;
pub const LXB_CSS_VALUE_SUB: C2RustUnnamed_6 = 22;
pub const LXB_CSS_VALUE__PERCENTAGE: C2RustUnnamed_6 = 21;
pub const LXB_CSS_VALUE__LENGTH: C2RustUnnamed_6 = 20;
pub const LXB_CSS_VALUE_TEXT_TOP: C2RustUnnamed_6 = 19;
pub const LXB_CSS_VALUE_MATHEMATICAL: C2RustUnnamed_6 = 18;
pub const LXB_CSS_VALUE_CENTRAL: C2RustUnnamed_6 = 17;
pub const LXB_CSS_VALUE_MIDDLE: C2RustUnnamed_6 = 16;
pub const LXB_CSS_VALUE_IDEOGRAPHIC: C2RustUnnamed_6 = 15;
pub const LXB_CSS_VALUE_ALPHABETIC: C2RustUnnamed_6 = 14;
pub const LXB_CSS_VALUE_TEXT_BOTTOM: C2RustUnnamed_6 = 13;
pub const LXB_CSS_VALUE_AUTO: C2RustUnnamed_6 = 12;
pub const LXB_CSS_VALUE_BASELINE: C2RustUnnamed_6 = 11;
pub const LXB_CSS_VALUE_STRETCH: C2RustUnnamed_6 = 10;
pub const LXB_CSS_VALUE_SPACE_AROUND: C2RustUnnamed_6 = 9;
pub const LXB_CSS_VALUE_SPACE_BETWEEN: C2RustUnnamed_6 = 8;
pub const LXB_CSS_VALUE_CENTER: C2RustUnnamed_6 = 7;
pub const LXB_CSS_VALUE_FLEX_END: C2RustUnnamed_6 = 6;
pub const LXB_CSS_VALUE_FLEX_START: C2RustUnnamed_6 = 5;
pub const LXB_CSS_VALUE_REVERT: C2RustUnnamed_6 = 4;
pub const LXB_CSS_VALUE_UNSET: C2RustUnnamed_6 = 3;
pub const LXB_CSS_VALUE_INHERIT: C2RustUnnamed_6 = 2;
pub const LXB_CSS_VALUE_INITIAL: C2RustUnnamed_6 = 1;
pub const LXB_CSS_VALUE__UNDEF: C2RustUnnamed_6 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
pub const LXB_CSS_COLOR_OKLCH: C2RustUnnamed_7 = 227;
pub const LXB_CSS_COLOR_LCH: C2RustUnnamed_7 = 225;
pub const LXB_CSS_COLOR_OKLAB: C2RustUnnamed_7 = 226;
pub const LXB_CSS_COLOR_LAB: C2RustUnnamed_7 = 224;
pub const LXB_CSS_COLOR_HWB: C2RustUnnamed_7 = 223;
pub const LXB_CSS_COLOR_HSLA: C2RustUnnamed_7 = 222;
pub const LXB_CSS_COLOR_HSL: C2RustUnnamed_7 = 221;
pub const LXB_CSS_COLOR_RGB: C2RustUnnamed_7 = 219;
pub const LXB_CSS_COLOR_RGBA: C2RustUnnamed_7 = 220;
pub const LXB_CSS_COLOR_HEX: C2RustUnnamed_7 = 51;
pub type C2RustUnnamed_7 = ::core::ffi::c_uint;
pub const LXB_CSS_COLOR_COLOR: C2RustUnnamed_7 = 228;
pub const LXB_CSS_COLOR_ACCENTCOLORTEXT: C2RustUnnamed_7 = 218;
pub const LXB_CSS_COLOR_ACCENTCOLOR: C2RustUnnamed_7 = 217;
pub const LXB_CSS_COLOR_GRAYTEXT: C2RustUnnamed_7 = 216;
pub const LXB_CSS_COLOR_MARKTEXT: C2RustUnnamed_7 = 215;
pub const LXB_CSS_COLOR_MARK: C2RustUnnamed_7 = 214;
pub const LXB_CSS_COLOR_SELECTEDITEMTEXT: C2RustUnnamed_7 = 213;
pub const LXB_CSS_COLOR_SELECTEDITEM: C2RustUnnamed_7 = 212;
pub const LXB_CSS_COLOR_HIGHLIGHTTEXT: C2RustUnnamed_7 = 211;
pub const LXB_CSS_COLOR_HIGHLIGHT: C2RustUnnamed_7 = 210;
pub const LXB_CSS_COLOR_FIELDTEXT: C2RustUnnamed_7 = 209;
pub const LXB_CSS_COLOR_FIELD: C2RustUnnamed_7 = 208;
pub const LXB_CSS_COLOR_BUTTONBORDER: C2RustUnnamed_7 = 207;
pub const LXB_CSS_COLOR_BUTTONTEXT: C2RustUnnamed_7 = 206;
pub const LXB_CSS_COLOR_BUTTONFACE: C2RustUnnamed_7 = 205;
pub const LXB_CSS_COLOR_ACTIVETEXT: C2RustUnnamed_7 = 204;
pub const LXB_CSS_COLOR_VISITEDTEXT: C2RustUnnamed_7 = 203;
pub const LXB_CSS_COLOR_LINKTEXT: C2RustUnnamed_7 = 202;
pub const LXB_CSS_COLOR_CANVASTEXT: C2RustUnnamed_7 = 201;
pub const LXB_CSS_COLOR_CANVAS: C2RustUnnamed_7 = 200;
pub const LXB_CSS_COLOR_YELLOWGREEN: C2RustUnnamed_7 = 199;
pub const LXB_CSS_COLOR_YELLOW: C2RustUnnamed_7 = 198;
pub const LXB_CSS_COLOR_WHITESMOKE: C2RustUnnamed_7 = 197;
pub const LXB_CSS_COLOR_WHITE: C2RustUnnamed_7 = 196;
pub const LXB_CSS_COLOR_WHEAT: C2RustUnnamed_7 = 195;
pub const LXB_CSS_COLOR_VIOLET: C2RustUnnamed_7 = 194;
pub const LXB_CSS_COLOR_TURQUOISE: C2RustUnnamed_7 = 193;
pub const LXB_CSS_COLOR_TOMATO: C2RustUnnamed_7 = 192;
pub const LXB_CSS_COLOR_THISTLE: C2RustUnnamed_7 = 191;
pub const LXB_CSS_COLOR_TEAL: C2RustUnnamed_7 = 190;
pub const LXB_CSS_COLOR_TAN: C2RustUnnamed_7 = 189;
pub const LXB_CSS_COLOR_STEELBLUE: C2RustUnnamed_7 = 188;
pub const LXB_CSS_COLOR_SPRINGGREEN: C2RustUnnamed_7 = 187;
pub const LXB_CSS_COLOR_SNOW: C2RustUnnamed_7 = 186;
pub const LXB_CSS_COLOR_SLATEGREY: C2RustUnnamed_7 = 185;
pub const LXB_CSS_COLOR_SLATEGRAY: C2RustUnnamed_7 = 184;
pub const LXB_CSS_COLOR_SLATEBLUE: C2RustUnnamed_7 = 183;
pub const LXB_CSS_COLOR_SKYBLUE: C2RustUnnamed_7 = 182;
pub const LXB_CSS_COLOR_SILVER: C2RustUnnamed_7 = 181;
pub const LXB_CSS_COLOR_SIENNA: C2RustUnnamed_7 = 180;
pub const LXB_CSS_COLOR_SEASHELL: C2RustUnnamed_7 = 179;
pub const LXB_CSS_COLOR_SEAGREEN: C2RustUnnamed_7 = 178;
pub const LXB_CSS_COLOR_SANDYBROWN: C2RustUnnamed_7 = 177;
pub const LXB_CSS_COLOR_SALMON: C2RustUnnamed_7 = 176;
pub const LXB_CSS_COLOR_SADDLEBROWN: C2RustUnnamed_7 = 175;
pub const LXB_CSS_COLOR_ROYALBLUE: C2RustUnnamed_7 = 174;
pub const LXB_CSS_COLOR_ROSYBROWN: C2RustUnnamed_7 = 173;
pub const LXB_CSS_COLOR_RED: C2RustUnnamed_7 = 172;
pub const LXB_CSS_COLOR_REBECCAPURPLE: C2RustUnnamed_7 = 171;
pub const LXB_CSS_COLOR_PURPLE: C2RustUnnamed_7 = 170;
pub const LXB_CSS_COLOR_POWDERBLUE: C2RustUnnamed_7 = 169;
pub const LXB_CSS_COLOR_PLUM: C2RustUnnamed_7 = 168;
pub const LXB_CSS_COLOR_PINK: C2RustUnnamed_7 = 167;
pub const LXB_CSS_COLOR_PERU: C2RustUnnamed_7 = 166;
pub const LXB_CSS_COLOR_PEACHPUFF: C2RustUnnamed_7 = 165;
pub const LXB_CSS_COLOR_PAPAYAWHIP: C2RustUnnamed_7 = 164;
pub const LXB_CSS_COLOR_PALEVIOLETRED: C2RustUnnamed_7 = 163;
pub const LXB_CSS_COLOR_PALETURQUOISE: C2RustUnnamed_7 = 162;
pub const LXB_CSS_COLOR_PALEGREEN: C2RustUnnamed_7 = 161;
pub const LXB_CSS_COLOR_PALEGOLDENROD: C2RustUnnamed_7 = 160;
pub const LXB_CSS_COLOR_ORCHID: C2RustUnnamed_7 = 159;
pub const LXB_CSS_COLOR_ORANGERED: C2RustUnnamed_7 = 158;
pub const LXB_CSS_COLOR_ORANGE: C2RustUnnamed_7 = 157;
pub const LXB_CSS_COLOR_OLIVEDRAB: C2RustUnnamed_7 = 156;
pub const LXB_CSS_COLOR_OLIVE: C2RustUnnamed_7 = 155;
pub const LXB_CSS_COLOR_OLDLACE: C2RustUnnamed_7 = 154;
pub const LXB_CSS_COLOR_NAVY: C2RustUnnamed_7 = 153;
pub const LXB_CSS_COLOR_NAVAJOWHITE: C2RustUnnamed_7 = 152;
pub const LXB_CSS_COLOR_MOCCASIN: C2RustUnnamed_7 = 151;
pub const LXB_CSS_COLOR_MISTYROSE: C2RustUnnamed_7 = 150;
pub const LXB_CSS_COLOR_MINTCREAM: C2RustUnnamed_7 = 149;
pub const LXB_CSS_COLOR_MIDNIGHTBLUE: C2RustUnnamed_7 = 148;
pub const LXB_CSS_COLOR_MEDIUMVIOLETRED: C2RustUnnamed_7 = 147;
pub const LXB_CSS_COLOR_MEDIUMTURQUOISE: C2RustUnnamed_7 = 146;
pub const LXB_CSS_COLOR_MEDIUMSPRINGGREEN: C2RustUnnamed_7 = 145;
pub const LXB_CSS_COLOR_MEDIUMSLATEBLUE: C2RustUnnamed_7 = 144;
pub const LXB_CSS_COLOR_MEDIUMSEAGREEN: C2RustUnnamed_7 = 143;
pub const LXB_CSS_COLOR_MEDIUMPURPLE: C2RustUnnamed_7 = 142;
pub const LXB_CSS_COLOR_MEDIUMORCHID: C2RustUnnamed_7 = 141;
pub const LXB_CSS_COLOR_MEDIUMBLUE: C2RustUnnamed_7 = 140;
pub const LXB_CSS_COLOR_MEDIUMAQUAMARINE: C2RustUnnamed_7 = 139;
pub const LXB_CSS_COLOR_MAROON: C2RustUnnamed_7 = 138;
pub const LXB_CSS_COLOR_MAGENTA: C2RustUnnamed_7 = 137;
pub const LXB_CSS_COLOR_LINEN: C2RustUnnamed_7 = 136;
pub const LXB_CSS_COLOR_LIMEGREEN: C2RustUnnamed_7 = 135;
pub const LXB_CSS_COLOR_LIME: C2RustUnnamed_7 = 134;
pub const LXB_CSS_COLOR_LIGHTYELLOW: C2RustUnnamed_7 = 133;
pub const LXB_CSS_COLOR_LIGHTSTEELBLUE: C2RustUnnamed_7 = 132;
pub const LXB_CSS_COLOR_LIGHTSLATEGREY: C2RustUnnamed_7 = 131;
pub const LXB_CSS_COLOR_LIGHTSLATEGRAY: C2RustUnnamed_7 = 130;
pub const LXB_CSS_COLOR_LIGHTSKYBLUE: C2RustUnnamed_7 = 129;
pub const LXB_CSS_COLOR_LIGHTSEAGREEN: C2RustUnnamed_7 = 128;
pub const LXB_CSS_COLOR_LIGHTSALMON: C2RustUnnamed_7 = 127;
pub const LXB_CSS_COLOR_LIGHTPINK: C2RustUnnamed_7 = 126;
pub const LXB_CSS_COLOR_LIGHTGREY: C2RustUnnamed_7 = 125;
pub const LXB_CSS_COLOR_LIGHTGREEN: C2RustUnnamed_7 = 124;
pub const LXB_CSS_COLOR_LIGHTGRAY: C2RustUnnamed_7 = 123;
pub const LXB_CSS_COLOR_LIGHTGOLDENRODYELLOW: C2RustUnnamed_7 = 122;
pub const LXB_CSS_COLOR_LIGHTCYAN: C2RustUnnamed_7 = 121;
pub const LXB_CSS_COLOR_LIGHTCORAL: C2RustUnnamed_7 = 120;
pub const LXB_CSS_COLOR_LIGHTBLUE: C2RustUnnamed_7 = 119;
pub const LXB_CSS_COLOR_LEMONCHIFFON: C2RustUnnamed_7 = 118;
pub const LXB_CSS_COLOR_LAWNGREEN: C2RustUnnamed_7 = 117;
pub const LXB_CSS_COLOR_LAVENDERBLUSH: C2RustUnnamed_7 = 116;
pub const LXB_CSS_COLOR_LAVENDER: C2RustUnnamed_7 = 115;
pub const LXB_CSS_COLOR_KHAKI: C2RustUnnamed_7 = 114;
pub const LXB_CSS_COLOR_IVORY: C2RustUnnamed_7 = 113;
pub const LXB_CSS_COLOR_INDIGO: C2RustUnnamed_7 = 112;
pub const LXB_CSS_COLOR_INDIANRED: C2RustUnnamed_7 = 111;
pub const LXB_CSS_COLOR_HOTPINK: C2RustUnnamed_7 = 110;
pub const LXB_CSS_COLOR_HONEYDEW: C2RustUnnamed_7 = 109;
pub const LXB_CSS_COLOR_GREY: C2RustUnnamed_7 = 108;
pub const LXB_CSS_COLOR_GREENYELLOW: C2RustUnnamed_7 = 107;
pub const LXB_CSS_COLOR_GREEN: C2RustUnnamed_7 = 106;
pub const LXB_CSS_COLOR_GRAY: C2RustUnnamed_7 = 105;
pub const LXB_CSS_COLOR_GOLDENROD: C2RustUnnamed_7 = 104;
pub const LXB_CSS_COLOR_GOLD: C2RustUnnamed_7 = 103;
pub const LXB_CSS_COLOR_GHOSTWHITE: C2RustUnnamed_7 = 102;
pub const LXB_CSS_COLOR_GAINSBORO: C2RustUnnamed_7 = 101;
pub const LXB_CSS_COLOR_FUCHSIA: C2RustUnnamed_7 = 100;
pub const LXB_CSS_COLOR_FORESTGREEN: C2RustUnnamed_7 = 99;
pub const LXB_CSS_COLOR_FLORALWHITE: C2RustUnnamed_7 = 98;
pub const LXB_CSS_COLOR_FIREBRICK: C2RustUnnamed_7 = 97;
pub const LXB_CSS_COLOR_DODGERBLUE: C2RustUnnamed_7 = 96;
pub const LXB_CSS_COLOR_DIMGREY: C2RustUnnamed_7 = 95;
pub const LXB_CSS_COLOR_DIMGRAY: C2RustUnnamed_7 = 94;
pub const LXB_CSS_COLOR_DEEPSKYBLUE: C2RustUnnamed_7 = 93;
pub const LXB_CSS_COLOR_DEEPPINK: C2RustUnnamed_7 = 92;
pub const LXB_CSS_COLOR_DARKVIOLET: C2RustUnnamed_7 = 91;
pub const LXB_CSS_COLOR_DARKTURQUOISE: C2RustUnnamed_7 = 90;
pub const LXB_CSS_COLOR_DARKSLATEGREY: C2RustUnnamed_7 = 89;
pub const LXB_CSS_COLOR_DARKSLATEGRAY: C2RustUnnamed_7 = 88;
pub const LXB_CSS_COLOR_DARKSLATEBLUE: C2RustUnnamed_7 = 87;
pub const LXB_CSS_COLOR_DARKSEAGREEN: C2RustUnnamed_7 = 86;
pub const LXB_CSS_COLOR_DARKSALMON: C2RustUnnamed_7 = 85;
pub const LXB_CSS_COLOR_DARKRED: C2RustUnnamed_7 = 84;
pub const LXB_CSS_COLOR_DARKORCHID: C2RustUnnamed_7 = 83;
pub const LXB_CSS_COLOR_DARKORANGE: C2RustUnnamed_7 = 82;
pub const LXB_CSS_COLOR_DARKOLIVEGREEN: C2RustUnnamed_7 = 81;
pub const LXB_CSS_COLOR_DARKMAGENTA: C2RustUnnamed_7 = 80;
pub const LXB_CSS_COLOR_DARKKHAKI: C2RustUnnamed_7 = 79;
pub const LXB_CSS_COLOR_DARKGREY: C2RustUnnamed_7 = 78;
pub const LXB_CSS_COLOR_DARKGREEN: C2RustUnnamed_7 = 77;
pub const LXB_CSS_COLOR_DARKGRAY: C2RustUnnamed_7 = 76;
pub const LXB_CSS_COLOR_DARKGOLDENROD: C2RustUnnamed_7 = 75;
pub const LXB_CSS_COLOR_DARKCYAN: C2RustUnnamed_7 = 74;
pub const LXB_CSS_COLOR_DARKBLUE: C2RustUnnamed_7 = 73;
pub const LXB_CSS_COLOR_CYAN: C2RustUnnamed_7 = 72;
pub const LXB_CSS_COLOR_CRIMSON: C2RustUnnamed_7 = 71;
pub const LXB_CSS_COLOR_CORNSILK: C2RustUnnamed_7 = 70;
pub const LXB_CSS_COLOR_CORNFLOWERBLUE: C2RustUnnamed_7 = 69;
pub const LXB_CSS_COLOR_CORAL: C2RustUnnamed_7 = 68;
pub const LXB_CSS_COLOR_CHOCOLATE: C2RustUnnamed_7 = 67;
pub const LXB_CSS_COLOR_CHARTREUSE: C2RustUnnamed_7 = 66;
pub const LXB_CSS_COLOR_CADETBLUE: C2RustUnnamed_7 = 65;
pub const LXB_CSS_COLOR_BURLYWOOD: C2RustUnnamed_7 = 64;
pub const LXB_CSS_COLOR_BROWN: C2RustUnnamed_7 = 63;
pub const LXB_CSS_COLOR_BLUEVIOLET: C2RustUnnamed_7 = 62;
pub const LXB_CSS_COLOR_BLUE: C2RustUnnamed_7 = 61;
pub const LXB_CSS_COLOR_BLANCHEDALMOND: C2RustUnnamed_7 = 60;
pub const LXB_CSS_COLOR_BLACK: C2RustUnnamed_7 = 59;
pub const LXB_CSS_COLOR_BISQUE: C2RustUnnamed_7 = 58;
pub const LXB_CSS_COLOR_BEIGE: C2RustUnnamed_7 = 57;
pub const LXB_CSS_COLOR_AZURE: C2RustUnnamed_7 = 56;
pub const LXB_CSS_COLOR_AQUAMARINE: C2RustUnnamed_7 = 55;
pub const LXB_CSS_COLOR_AQUA: C2RustUnnamed_7 = 54;
pub const LXB_CSS_COLOR_ANTIQUEWHITE: C2RustUnnamed_7 = 53;
pub const LXB_CSS_COLOR_ALICEBLUE: C2RustUnnamed_7 = 52;
pub const LXB_CSS_COLOR_TRANSPARENT: C2RustUnnamed_7 = 50;
pub const LXB_CSS_COLOR_CURRENTCOLOR: C2RustUnnamed_7 = 49;
static mut str_per: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_lch: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_oklch: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_lab: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_oklab: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_hsl: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_hsla: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_hwb: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_rgb: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_rgba: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_hash: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut lxb_css_value_data: [lxb_css_data_t; 373] = [
    lxb_css_data_t {
        name: b"_undef\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"initial\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_INITIAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inherit\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_INHERIT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"unset\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_UNSET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"revert\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_REVERT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"flex-start\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_FLEX_START as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"flex-end\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_FLEX_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"center\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_CENTER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"space-between\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_SPACE_BETWEEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"space-around\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_SPACE_AROUND as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"stretch\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_STRETCH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"baseline\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_BASELINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"auto\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_AUTO as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"text-bottom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_TEXT_BOTTOM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"alphabetic\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_ALPHABETIC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ideographic\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_IDEOGRAPHIC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"middle\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_MIDDLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"central\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_CENTRAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mathematical\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_MATHEMATICAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"text-top\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_TEXT_TOP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"_length\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"_percentage\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sub\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_SUB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"super\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_SUPER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"top\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_TOP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"bottom\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_BOTTOM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"first\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_FIRST as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"last\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_LAST as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"thin\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_THIN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"medium\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_MEDIUM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"thick\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_THICK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"none\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_NONE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hidden\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_HIDDEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dotted\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_DOTTED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dashed\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_DASHED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"solid\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_SOLID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_DOUBLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"groove\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_GROOVE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ridge\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_RIDGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inset\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_INSET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"outset\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_OUTSET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"content-box\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_CONTENT_BOX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"border-box\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_BORDER_BOX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-start\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_INLINE_START as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-end\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_INLINE_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"block-start\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_BLOCK_START as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"block-end\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_BLOCK_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"left\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_LEFT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"right\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_RIGHT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"currentcolor\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_CURRENTCOLOR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"transparent\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_TRANSPARENT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hex\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_HEX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"aliceblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_ALICEBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"antiquewhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_ANTIQUEWHITE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"aqua\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_AQUA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"aquamarine\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_AQUAMARINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"azure\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_AZURE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"beige\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_BEIGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"bisque\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_BISQUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"black\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_BLACK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"blanchedalmond\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_BLANCHEDALMOND as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"blue\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_BLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"blueviolet\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_BLUEVIOLET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"brown\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_BROWN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"burlywood\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_BURLYWOOD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cadetblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_CADETBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"chartreuse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_CHARTREUSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"chocolate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_CHOCOLATE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"coral\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_CORAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cornflowerblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_CORNFLOWERBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cornsilk\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_CORNSILK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"crimson\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_CRIMSON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cyan\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_CYAN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_DARKBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkcyan\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_DARKCYAN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkgoldenrod\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_DARKGOLDENROD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkgray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_DARKGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_DARKGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkgrey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_DARKGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkkhaki\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_DARKKHAKI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkmagenta\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_DARKMAGENTA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkolivegreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_DARKOLIVEGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkorange\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_DARKORANGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkorchid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_DARKORCHID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkred\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_DARKRED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darksalmon\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_DARKSALMON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkseagreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_DARKSEAGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkslateblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_DARKSLATEBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkslategray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_DARKSLATEGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkslategrey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_DARKSLATEGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkturquoise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_DARKTURQUOISE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"darkviolet\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_DARKVIOLET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"deeppink\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_DEEPPINK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"deepskyblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_DEEPSKYBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dimgray\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_DIMGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dimgrey\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_DIMGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dodgerblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_DODGERBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"firebrick\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_FIREBRICK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"floralwhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_FLORALWHITE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"forestgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_FORESTGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"fuchsia\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_FUCHSIA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"gainsboro\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_GAINSBORO as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ghostwhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_GHOSTWHITE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"gold\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_GOLD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"goldenrod\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_GOLDENROD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"gray\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_GRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"green\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_GREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"greenyellow\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_GREENYELLOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"grey\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_GREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"honeydew\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_HONEYDEW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hotpink\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_HOTPINK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"indianred\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_INDIANRED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"indigo\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_INDIGO as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ivory\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_IVORY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"khaki\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_KHAKI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lavender\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_LAVENDER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lavenderblush\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_LAVENDERBLUSH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lawngreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LAWNGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lemonchiffon\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_LEMONCHIFFON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIGHTBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightcoral\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_LIGHTCORAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightcyan\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIGHTCYAN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightgoldenrodyellow\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 20 as size_t,
        unique: LXB_CSS_VALUE_LIGHTGOLDENRODYELLOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightgray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIGHTGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_LIGHTGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightgrey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIGHTGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightpink\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIGHTPINK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightsalmon\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSALMON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightseagreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSEAGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightskyblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSKYBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightslategray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSLATEGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightslategrey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSLATEGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightsteelblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_LIGHTSTEELBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lightyellow\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_LIGHTYELLOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lime\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_LIME as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"limegreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIMEGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"linen\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_LINEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"magenta\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_MAGENTA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"maroon\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_MAROON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumaquamarine\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 16 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMAQUAMARINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumorchid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMORCHID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumpurple\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMPURPLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumseagreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMSEAGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumslateblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMSLATEBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumspringgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 17 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMSPRINGGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumturquoise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMTURQUOISE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mediumvioletred\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_MEDIUMVIOLETRED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"midnightblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_MIDNIGHTBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mintcream\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_MINTCREAM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mistyrose\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_MISTYROSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"moccasin\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_MOCCASIN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"navajowhite\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_NAVAJOWHITE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"navy\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_NAVY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"oldlace\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_OLDLACE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"olive\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_OLIVE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"olivedrab\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_OLIVEDRAB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"orange\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_ORANGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"orangered\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_ORANGERED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"orchid\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_ORCHID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"palegoldenrod\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_PALEGOLDENROD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"palegreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_PALEGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"paleturquoise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_PALETURQUOISE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"palevioletred\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_PALEVIOLETRED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"papayawhip\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_PAPAYAWHIP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"peachpuff\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_PEACHPUFF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"peru\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_PERU as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pink\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_PINK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"plum\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_PLUM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"powderblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_POWDERBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"purple\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_PURPLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rebeccapurple\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_REBECCAPURPLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"red\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_RED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rosybrown\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_ROSYBROWN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"royalblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_ROYALBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"saddlebrown\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_SADDLEBROWN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"salmon\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_SALMON as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sandybrown\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_SANDYBROWN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"seagreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_SEAGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"seashell\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_SEASHELL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sienna\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_SIENNA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"silver\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_SILVER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"skyblue\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_SKYBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"slateblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_SLATEBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"slategray\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_SLATEGRAY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"slategrey\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_SLATEGREY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"snow\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_SNOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"springgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_SPRINGGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"steelblue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_STEELBLUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"tan\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_TAN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"teal\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_TEAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"thistle\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_THISTLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"tomato\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_TOMATO as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"turquoise\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_TURQUOISE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"violet\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_VIOLET as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"wheat\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_WHEAT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"white\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_WHITE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"whitesmoke\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_WHITESMOKE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"yellow\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_YELLOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"yellowgreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_YELLOWGREEN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Canvas\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_CANVAS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"CanvasText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_CANVASTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"LinkText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_LINKTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"VisitedText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_VISITEDTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ActiveText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_ACTIVETEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ButtonFace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_BUTTONFACE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ButtonText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_BUTTONTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ButtonBorder\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_BUTTONBORDER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Field\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_FIELD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"FieldText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_FIELDTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Highlight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_HIGHLIGHT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"HighlightText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_HIGHLIGHTTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"SelectedItem\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_SELECTEDITEM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"SelectedItemText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 16 as size_t,
        unique: LXB_CSS_VALUE_SELECTEDITEMTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Mark\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_MARK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"MarkText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_MARKTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"GrayText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_GRAYTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"AccentColor\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_ACCENTCOLOR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"AccentColorText\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_ACCENTCOLORTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rgb\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_RGB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rgba\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_RGBA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hsl\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_HSL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hsla\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_HSLA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hwb\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_HWB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lab\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_LAB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lch\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_LCH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"oklab\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_OKLAB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"oklch\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_OKLCH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"color\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_COLOR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ltr\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_LTR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rtl\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_RTL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"block\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_BLOCK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_INLINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"run-in\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_RUN_IN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"flow\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_FLOW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"flow-root\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_FLOW_ROOT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_TABLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"flex\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_FLEX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"grid\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_GRID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ruby\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_RUBY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"list-item\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LIST_ITEM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-row-group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_TABLE_ROW_GROUP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-header-group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 18 as size_t,
        unique: LXB_CSS_VALUE_TABLE_HEADER_GROUP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-footer-group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 18 as size_t,
        unique: LXB_CSS_VALUE_TABLE_FOOTER_GROUP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-row\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_TABLE_ROW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-cell\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_TABLE_CELL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-column-group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 18 as size_t,
        unique: LXB_CSS_VALUE_TABLE_COLUMN_GROUP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-column\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_TABLE_COLUMN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"table-caption\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_TABLE_CAPTION as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ruby-base\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_RUBY_BASE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ruby-text\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_RUBY_TEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ruby-base-container\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 19 as size_t,
        unique: LXB_CSS_VALUE_RUBY_BASE_CONTAINER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ruby-text-container\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 19 as size_t,
        unique: LXB_CSS_VALUE_RUBY_TEXT_CONTAINER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"contents\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_CONTENTS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-block\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_INLINE_BLOCK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-table\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_INLINE_TABLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-flex\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_INLINE_FLEX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inline-grid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_INLINE_GRID as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"hanging\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_HANGING as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"content\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_CONTENT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"row\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_ROW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"row-reverse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_ROW_REVERSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"column\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_COLUMN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"column-reverse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_COLUMN_REVERSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"_number\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"nowrap\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_NOWRAP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"wrap\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_WRAP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"wrap-reverse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_WRAP_REVERSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"snap-block\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_SNAP_BLOCK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"start\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_START as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"end\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"near\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_NEAR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"snap-inline\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_SNAP_INLINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"_integer\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE__INTEGER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"region\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_REGION as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"page\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_PAGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"serif\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_SERIF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sans-serif\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_SANS_SERIF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cursive\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_CURSIVE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"fantasy\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_FANTASY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"monospace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_MONOSPACE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"system-ui\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_SYSTEM_UI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"emoji\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_EMOJI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"math\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_MATH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"fangsong\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_FANGSONG as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ui-serif\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_UI_SERIF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ui-sans-serif\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_UI_SANS_SERIF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ui-monospace\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_UI_MONOSPACE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ui-rounded\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_UI_ROUNDED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"xx-small\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_XX_SMALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"x-small\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_X_SMALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"small\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_SMALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"large\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_LARGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"x-large\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_X_LARGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"xx-large\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_XX_LARGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"xxx-large\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_XXX_LARGE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"larger\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_LARGER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"smaller\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_SMALLER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"normal\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_NORMAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ultra-condensed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_ULTRA_CONDENSED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"extra-condensed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_EXTRA_CONDENSED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"condensed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_CONDENSED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"semi-condensed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_SEMI_CONDENSED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"semi-expanded\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_SEMI_EXPANDED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"expanded\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_EXPANDED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"extra-expanded\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_EXTRA_EXPANDED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ultra-expanded\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_ULTRA_EXPANDED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"italic\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_ITALIC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"oblique\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_OBLIQUE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"bold\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_BOLD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"bolder\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_BOLDER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lighter\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_LIGHTER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"force-end\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_FORCE_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"allow-end\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_ALLOW_END as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"min-content\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_MIN_CONTENT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"max-content\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_MAX_CONTENT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"_angle\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE__ANGLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"manual\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_MANUAL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"loose\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_LOOSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"strict\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_STRICT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"anywhere\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_ANYWHERE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"visible\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_VISIBLE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"clip\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_CLIP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"scroll\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_SCROLL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"break-word\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_BREAK_WORD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"static\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_STATIC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"relative\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_RELATIVE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"absolute\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_ABSOLUTE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sticky\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_STICKY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"fixed\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_FIXED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"justify\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_JUSTIFY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"match-parent\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_MATCH_PARENT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"justify-all\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_JUSTIFY_ALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"all\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_ALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"digits\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_VALUE_DIGITS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"underline\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_UNDERLINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"overline\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_OVERLINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"line-through\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_LINE_THROUGH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"blink\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_BLINK as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"wavy\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_WAVY as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"each-line\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_EACH_LINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inter-word\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_INTER_WORD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"inter-character\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 15 as size_t,
        unique: LXB_CSS_VALUE_INTER_CHARACTER as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mixed\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_MIXED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"upright\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_UPRIGHT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sideways\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_SIDEWAYS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ellipsis\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_ELLIPSIS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"capitalize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_CAPITALIZE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"uppercase\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_UPPERCASE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lowercase\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_LOWERCASE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"full-width\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 10 as size_t,
        unique: LXB_CSS_VALUE_FULL_WIDTH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"full-size-kana\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 14 as size_t,
        unique: LXB_CSS_VALUE_FULL_SIZE_KANA as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"embed\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_EMBED as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"isolate\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_ISOLATE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"bidi-override\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_BIDI_OVERRIDE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"isolate-override\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 16 as size_t,
        unique: LXB_CSS_VALUE_ISOLATE_OVERRIDE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"plaintext\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_PLAINTEXT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"collapse\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_COLLAPSE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pre\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_VALUE_PRE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pre-wrap\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_PRE_WRAP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"break-spaces\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 12 as size_t,
        unique: LXB_CSS_VALUE_BREAK_SPACES as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pre-line\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_PRE_LINE as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"keep-all\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 8 as size_t,
        unique: LXB_CSS_VALUE_KEEP_ALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"break-all\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 9 as size_t,
        unique: LXB_CSS_VALUE_BREAK_ALL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"both\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_VALUE_BOTH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"minimum\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_MINIMUM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"maximum\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 7 as size_t,
        unique: LXB_CSS_VALUE_MAXIMUM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"clear\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 5 as size_t,
        unique: LXB_CSS_VALUE_CLEAR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"horizontal-tb\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 13 as size_t,
        unique: LXB_CSS_VALUE_HORIZONTAL_TB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vertical-rl\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_VERTICAL_RL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vertical-lr\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_VERTICAL_LR as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sideways-rl\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_SIDEWAYS_RL as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"sideways-lr\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: 11 as size_t,
        unique: LXB_CSS_VALUE_SIDEWAYS_LR as ::core::ffi::c_int as uintptr_t,
    },
];
static mut lxb_css_value_shs: [lexbor_shs_entry_t; 373] = unsafe {
    [
        lexbor_shs_entry_t {
            key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            value: NULL,
            key_len: 253 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"salmon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SALMON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 2 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"canvas\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CANVAS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 4 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"allow-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ALLOW_END as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"static\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_STATIC as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 5 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sticky\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_STICKY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkviolet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKVIOLET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLUE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 1 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_END as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 24 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"middle\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MIDDLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 32 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rgb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RGB as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 59 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"baseline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BASELINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 69 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mistyrose\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MISTYROSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 71 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"expanded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EXPANDED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 92 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"space-between\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SPACE_BETWEEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumpurple\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMPURPLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 99 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bidi-override\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BIDI_OVERRIDE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BOLD as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 103 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mixed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MIXED as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 105 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"extra-expanded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EXTRA_EXPANDED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 119 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"auto\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_AUTO as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 129 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"teal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TEAL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 130 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lab\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LAB as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 131 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"break-word\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BREAK_WORD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"beige\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BEIGE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumorchid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMORCHID as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vertical-lr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_VERTICAL_LR as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-cell\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_CELL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 135 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pre-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PRE_WRAP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 136 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"super\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SUPER as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"silver\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SILVER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 137 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hsl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HSL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 140 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bisque\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BISQUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 53 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HEX as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkorange\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKORANGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 143 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightcoral\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTCORAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 145 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-row\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_ROW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ridge\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RIDGE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 149 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"violet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_VIOLET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 156 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"italic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ITALIC as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 157 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"relative\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RELATIVE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"royalblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ROYALBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 179 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"highlighttext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HIGHLIGHTTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"visitedtext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_VISITEDTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 193 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ideographic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_IDEOGRAPHIC as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"outset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OUTSET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 194 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"azure\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_AZURE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PINK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"near\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NEAR as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"magenta\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MAGENTA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 204 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"aliceblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ALICEBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"aquamarine\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_AQUAMARINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"seagreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SEAGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 55 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"antiquewhite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ANTIQUEWHITE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"contents\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CONTENTS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 56 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightpink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTPINK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"snap-block\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SNAP_BLOCK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"white\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WHITE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"embed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EMBED as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 66 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"first\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FIRST as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 211 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"groove\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GROOVE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 212 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NORMAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"whitesmoke\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WHITESMOKE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fieldtext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FIELDTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 221 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLEX_START as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 227 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"slategray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SLATEGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 67 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"slategrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SLATEGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 68 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkmagenta\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKMAGENTA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sandybrown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SANDYBROWN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"field\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FIELD as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 234 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"monospace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MONOSPACE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 78 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_COLOR as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 236 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"center\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CENTER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 240 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"force-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FORCE_END as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"solid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SOLID as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 243 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gold\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GOLD as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 248 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"peachpuff\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PEACHPUFF as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"saddlebrown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SADDLEBROWN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 86 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 254 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"isolate\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ISOLATE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"goldenrod\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GOLDENROD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cyan\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CYAN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 256 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"linen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LINEN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 257 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"column\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_COLUMN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 258 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"crimson\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CRIMSON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 259 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"springgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SPRINGGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lawngreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LAWNGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 260 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"plum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PLUM as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 262 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"initial\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INITIAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 264 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightseagreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSEAGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 93 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"activetext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ACTIVETEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 94 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"buttonface\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BUTTONFACE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 96 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"each-line\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EACH_LINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"greenyellow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GREENYELLOW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hanging\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HANGING as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hotpink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HOTPINK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"midnightblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MIDNIGHTBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"stretch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_STRETCH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIME as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 266 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"unset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UNSET as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 267 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_X_SMALL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"upright\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UPRIGHT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xx-small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_XX_SMALL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 108 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 270 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"aqua\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_AQUA as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 271 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumslateblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMSLATEBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 110 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightskyblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSKYBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumturquoise\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMTURQUOISE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 113 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"plaintext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PLAINTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 272 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"justify-all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_JUSTIFY_ALL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"accentcolortext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ACCENTCOLORTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tan\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TAN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 273 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"thin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_THIN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 274 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blueviolet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLUEVIOLET as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 275 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"run-in\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUN_IN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 276 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"match-parent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MATCH_PARENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumaquamarine\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMAQUAMARINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"snow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SNOW as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 280 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SMALL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sienna\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SIENNA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 283 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-column\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_COLUMN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"seashell\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SEASHELL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 286 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightslategray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSLATEGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 287 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUBY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sideways-rl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SIDEWAYS_RL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ALL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 288 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"extra-condensed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EXTRA_CONDENSED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"indigo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INDIGO as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"block-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLOCK_END as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 134 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bolder\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BOLDER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"forestgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FORESTGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"burlywood\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BURLYWOOD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blanchedalmond\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLANCHEDALMOND as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumvioletred\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMVIOLETRED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"papayawhip\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PAPAYAWHIP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"buttonborder\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BUTTONBORDER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"nowrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NOWRAP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"double\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DOUBLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 141 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"smaller\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SMALLER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 142 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cornsilk\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CORNSILK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dodgerblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DODGERBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 144 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sideways-lr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SIDEWAYS_LR as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"deepskyblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DEEPSKYBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"skyblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SKYBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gainsboro\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GAINSBORO as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"khaki\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_KHAKI as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 290 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"firebrick\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FIREBRICK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 153 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"snap-inline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SNAP_INLINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dotted\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DOTTED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 293 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLOW as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 295 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkslateblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKSLATEBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 154 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkturquoise\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKTURQUOISE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hwb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HWB as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 297 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"highlight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HIGHLIGHT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"palegoldenrod\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PALEGOLDENROD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 159 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"visible\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_VISIBLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 298 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"palevioletred\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PALEVIOLETRED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"green\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GREEN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 299 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hidden\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HIDDEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 300 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"emoji\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_EMOJI as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 301 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkgray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 303 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tomato\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TOMATO as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 304 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xx-large\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_XX_LARGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 305 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fangsong\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FANGSONG as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 306 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_START as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RIGHT as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 307 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"revert\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_REVERT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wavy\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WAVY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rgba\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RGBA as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 310 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"maroon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MAROON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 313 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"olive\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OLIVE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 314 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"orange\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ORANGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 315 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"oldlace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OLDLACE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 317 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OVERLINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 320 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pre\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PRE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 322 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LCH as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 323 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby-base\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUBY_BASE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"purple\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PURPLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 325 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rtl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RTL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 328 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BOTTOM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 329 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLEX as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 331 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"powderblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_POWDERBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ltr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LTR as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 334 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ultra-condensed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ULTRA_CONDENSED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"line-through\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LINE_THROUGH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 336 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sub\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SUB as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 337 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lighter\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 340 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lavender\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LAVENDER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 341 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-grid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_GRID as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"row\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ROW as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 343 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"row-reverse\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ROW_REVERSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rebeccapurple\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_REBECCAPURPLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CONTENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 344 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"red\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RED as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"selecteditem\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SELECTEDITEM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"oklch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OKLCH as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 346 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 348 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mark\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MARK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"black\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLACK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 349 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-block\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_BLOCK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"clip\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CLIP as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 352 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"anywhere\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ANYWHERE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 205 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"absolute\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ABSOLUTE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wheat\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WHEAT as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"underline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UNDERLINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 353 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TOP as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"alphabetic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ALPHABETIC as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ui-monospace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UI_MONOSPACE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkkhaki\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKKHAKI as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"graytext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GRAYTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 214 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"serif\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SERIF as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 354 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"list-item\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIST_ITEM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"coral\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CORAL as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 355 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ellipsis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ELLIPSIS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"central\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CENTRAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 357 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkcyan\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKCYAN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 358 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hsla\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HSLA as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 359 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darksalmon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKSALMON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 360 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flow-root\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLOW_ROOT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkseagreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKSEAGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-header-group\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_HEADER_GROUP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 361 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkolivegreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKOLIVEGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GRAY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 363 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"_angle\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE__ANGLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ghostwhite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GHOSTWHITE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 229 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"thick\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_THICK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wrap-reverse\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WRAP_REVERSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"math\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MATH as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 365 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"_length\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 366 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fuchsia\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FUCHSIA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_WRAP as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 367 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fixed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FIXED as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 235 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightyellow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTYELLOW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"clear\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CLEAR as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 237 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"deeppink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DEEPPINK as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"last\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LAST as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 368 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"full-size-kana\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FULL_SIZE_KANA as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLEX_END as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"palegreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PALEGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 370 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"linktext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LINKTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TEXT_BOTTOM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 245 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INSET as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-flex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_FLEX as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inherit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INHERIT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"navy\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NAVY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"grid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GRID as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 252 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby-base-container\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUBY_BASE_CONTAINER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 371 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"orchid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ORCHID as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_START as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-box\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BORDER_BOX as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"peru\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PERU as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 372 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"currentcolor\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CURRENTCOLOR as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 255 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightgoldenrodyellow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTGOLDENRODYELLOW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 20 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"space-around\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SPACE_AROUND as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"semi-expanded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SEMI_EXPANDED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"semi-condensed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SEMI_CONDENSED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-table\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_TABLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightcyan\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTCYAN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 261 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"limegreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIMEGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightsalmon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSALMON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 263 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"isolate-override\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ISOLATE_OVERRIDE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"keep-all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_KEEP_ALL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 265 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lemonchiffon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LEMONCHIFFON as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sideways\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SIDEWAYS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"large\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LARGE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 268 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"loose\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LOOSE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 269 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"honeydew\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HONEYDEW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lowercase\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LOWERCASE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"floralwhite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FLORALWHITE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightsteelblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSTEELBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"marktext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MARKTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"none\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NONE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"buttontext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BUTTONTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"region\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_REGION as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 277 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"block-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLOCK_START as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 278 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"min-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MIN_CONTENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 279 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"max-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MAX_CONTENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightgray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 281 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightgrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 282 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rosybrown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ROSYBROWN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"scroll\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SCROLL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 284 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"digits\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DIGITS as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 285 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"navajowhite\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_NAVAJOWHITE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-caption\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_CAPTION as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lightslategrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LIGHTSLATEGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"yellow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_YELLOW as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 289 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"break-spaces\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BREAK_SPACES as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"oklab\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OKLAB as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 291 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"slateblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SLATEBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 292 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"steelblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_STEELBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dashed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DASHED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 294 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"transparent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TRANSPARENT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkred\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKRED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 296 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"olivedrab\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OLIVEDRAB as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkorchid\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKORCHID as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkgoldenrod\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKGOLDENROD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"_number\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE__NUMBER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"_integer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE__INTEGER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dimgray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DIMGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 302 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dimgrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DIMGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkgrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-large\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_X_LARGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"horizontal-tb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_HORIZONTAL_TB as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xxx-large\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_XXX_LARGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"strict\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_STRICT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 308 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkslategray\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKSLATEGRAY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 309 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkslategrey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKSLATEGREY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"brown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BROWN as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 311 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"system-ui\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SYSTEM_UI as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 312 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"accentcolor\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ACCENTCOLOR as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby-text\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUBY_TEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cursive\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CURSIVE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"moccasin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MOCCASIN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 316 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"collapse\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_COLLAPSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"oblique\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_OBLIQUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 318 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cadetblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CADETBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 319 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"chocolate\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CHOCOLATE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"chartreuse\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CHARTREUSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 321 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"capitalize\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CAPITALIZE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"yellowgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_YELLOWGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"page\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PAGE as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 324 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"selecteditemtext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SELECTEDITEMTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cornflowerblue\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CORNFLOWERBLUE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 326 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumseagreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMSEAGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 327 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"column-reverse\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_COLUMN_REVERSE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ui-rounded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UI_ROUNDED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"medium\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 330 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pre-line\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PRE_LINE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"minimum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MINIMUM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 332 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"maximum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MAXIMUM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 333 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mediumspringgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MEDIUMSPRINGGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mintcream\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MINTCREAM as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 335 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ultra-expanded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ULTRA_EXPANDED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"paleturquoise\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_PALETURQUOISE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"larger\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LARGER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 338 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"content-box\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CONTENT_BOX as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 339 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lavenderblush\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LAVENDERBLUSH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"indianred\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INDIANRED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inline-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INLINE_END as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 342 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inter-word\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INTER_WORD as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"manual\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MANUAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"justify\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_JUSTIFY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 345 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"break-all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BREAK_ALL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"canvastext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CANVASTEXT as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 347 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mathematical\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_MATHEMATICAL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"full-width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FULL_WIDTH as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"block\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLOCK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 350 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"blink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BLINK as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 351 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"thistle\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_THISTLE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"turquoise\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TURQUOISE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"uppercase\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UPPERCASE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TEXT_TOP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ivory\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_IVORY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 356 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inter-character\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_INTER_CHARACTER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"fantasy\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_FANTASY as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sans-serif\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_SANS_SERIF as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"darkgreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_DARKGREEN as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-row-group\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_ROW_GROUP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-footer-group\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_FOOTER_GROUP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 362 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"table-column-group\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_TABLE_COLUMN_GROUP as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"grey\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_GREY as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 364 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vertical-rl\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_VERTICAL_RL as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"both\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_BOTH as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"_percentage\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE__PERCENTAGE as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ui-serif\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UI_SERIF as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_LEFT as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 369 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ui-sans-serif\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_UI_SANS_SERIF as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"condensed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_CONDENSED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ruby-text-container\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_RUBY_TEXT_CONTAINER as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"orangered\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: LXB_CSS_VALUE_ORANGERED as ::core::ffi::c_int
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
    ]
};
static mut lxb_css_value_str_ws: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut lxb_str_comma: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut lxb_str_alpha: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut lxb_str_rp: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_by_id(
    mut id: uintptr_t,
) -> *const lxb_css_data_t {
    if id < LXB_CSS_VALUE__LAST_ENTRY as ::core::ffi::c_int as uintptr_t {
        return (&raw const lxb_css_value_data as *const lxb_css_data_t)
            .offset(id as isize) as *const lxb_css_data_t;
    }
    return ::core::ptr::null::<lxb_css_data_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> lxb_css_value_type_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_value_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t;
    }
    return (*entry).value as uintptr_t as lxb_css_value_type_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_serialize(
    mut type_0: lxb_css_value_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    if type_0 >= LXB_CSS_VALUE__LAST_ENTRY as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    data = (&raw const lxb_css_value_data as *const lxb_css_data_t)
        .offset(type_0 as isize) as *const lxb_css_data_t;
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_percentage_sr(
    mut percent: *const lxb_css_value_percentage_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut status: lxb_status_t = 0;
    length = lexbor_conv_float_to_data(
        (*percent).num,
        &raw mut buf as *mut lxb_char_t,
        ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
    );
    status = cb
        .expect(
            "non-null function pointer",
        )(&raw mut buf as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")(str_per.data, str_per.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_length_sr(
    mut len: *const lxb_css_value_length_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut status: lxb_status_t = 0;
    let mut unit: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    length = lexbor_conv_float_to_data(
        (*len).num,
        &raw mut buf as *mut lxb_char_t,
        ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
    );
    status = cb
        .expect(
            "non-null function pointer",
        )(&raw mut buf as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*len).unit as ::core::ffi::c_uint
        == LXB_CSS_UNIT__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    unit = lxb_css_unit_by_id((*len).unit as lxb_css_type_t);
    if php_zend_type_core::ptr_is_absent(unit.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")((*unit).name, (*unit).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_number_sr(
    mut number: *const lxb_css_value_number_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut status: lxb_status_t = 0;
    length = lexbor_conv_float_to_data(
        (*number).num,
        &raw mut buf as *mut lxb_char_t,
        ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
    );
    status = cb
        .expect(
            "non-null function pointer",
        )(&raw mut buf as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_integer_sr(
    mut integer: *const lxb_css_value_integer_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut status: lxb_status_t = 0;
    length = lexbor_conv_long_to_data(
        (*integer).num,
        &raw mut buf as *mut lxb_char_t,
        ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
    );
    status = cb
        .expect(
            "non-null function pointer",
        )(&raw mut buf as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_length_percentage_sr(
    mut lp: *const lxb_css_value_length_percentage_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*lp).type_0 {
        20 | 264 => return lxb_css_value_length_sr(&raw const (*lp).u.length, cb, ctx),
        21 => return lxb_css_value_percentage_sr(&raw const (*lp).u.percentage, cb, ctx),
        0 => {}
        _ => return lxb_css_value_serialize((*lp).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_number_length_sr(
    mut nl: *const lxb_css_value_number_length_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*nl).type_0 {
        20 | 264 => return lxb_css_value_length_sr(&raw const (*nl).u.length, cb, ctx),
        _ => return lxb_css_value_serialize((*nl).type_0, cb, ctx),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_number_percentage_sr(
    mut np: *const lxb_css_value_number_percentage_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*np).type_0 {
        264 => return lxb_css_value_number_sr(&raw const (*np).u.number, cb, ctx),
        21 => return lxb_css_value_percentage_sr(&raw const (*np).u.percentage, cb, ctx),
        0 => {}
        _ => return lxb_css_value_serialize((*np).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_length_type_sr(
    mut lt: *const lxb_css_value_length_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*lt).type_0 {
        20 | 264 => return lxb_css_value_length_sr(&raw const (*lt).length, cb, ctx),
        0 => {}
        _ => return lxb_css_value_serialize((*lt).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_percentage_type_sr(
    mut pt: *const lxb_css_value_percentage_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*pt).type_0 {
        21 => return lxb_css_value_percentage_sr(&raw const (*pt).percentage, cb, ctx),
        0 => {}
        _ => return lxb_css_value_serialize((*pt).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_number_type_sr(
    mut num: *const lxb_css_value_number_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*num).type_0 {
        264 => return lxb_css_value_number_sr(&raw const (*num).number, cb, ctx),
        _ => return lxb_css_value_serialize((*num).type_0, cb, ctx),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_integer_type_sr(
    mut num: *const lxb_css_value_integer_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*num).type_0 {
        273 => return lxb_css_value_integer_sr(&raw const (*num).integer, cb, ctx),
        _ => return lxb_css_value_serialize((*num).type_0, cb, ctx),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_length_percentage_type_sr(
    mut lpt: *const lxb_css_value_length_percentage_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*lpt).type_0 {
        20 => {
            return lxb_css_value_length_percentage_sr(&raw const (*lpt).length, cb, ctx);
        }
        _ => return lxb_css_value_serialize((*lpt).type_0, cb, ctx),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_number_length_percentage_type_sr(
    mut nlp: *const lxb_css_value_number_length_percentage_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*nlp).type_0 {
        264 => return lxb_css_value_number_sr(&raw const (*nlp).u.number, cb, ctx),
        20 => return lxb_css_value_length_sr(&raw const (*nlp).u.length, cb, ctx),
        21 => return lxb_css_value_percentage_sr(&raw const (*nlp).u.percentage, cb, ctx),
        _ => return lxb_css_value_serialize((*nlp).type_0, cb, ctx),
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_angle_sr(
    mut angle: *const lxb_css_value_angle_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut buf: [lxb_char_t; 128] = [0; 128];
    let mut status: lxb_status_t = 0;
    let mut data: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    length = lexbor_conv_float_to_data(
        (*angle).num,
        &raw mut buf as *mut lxb_char_t,
        ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
    );
    status = cb
        .expect(
            "non-null function pointer",
        )(&raw mut buf as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    data = lxb_css_unit_by_id((*angle).unit as lxb_css_type_t);
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_hue_sr(
    mut hue: *const lxb_css_value_hue_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*hue).type_0 {
        264 => return lxb_css_value_number_sr(&raw const (*hue).u.number, cb, ctx),
        316 => return lxb_css_value_angle_sr(&raw const (*hue).u.angle, cb, ctx),
        0 => {}
        _ => return lxb_css_value_serialize((*hue).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_value_color_hex_sr(
    mut hex: *const lxb_css_value_color_hex_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut rgba: *const lxb_css_value_color_hex_rgba_t = &raw const (*hex).rgba;
    let mut hmo: *const lxb_char_t = &raw const lexbor_str_res_map_hex_to_char_lowercase
        as *const lxb_char_t;
    let mut hmt: *mut *const ::core::ffi::c_char = &raw mut lexbor_str_res_char_to_two_hex_value_lowercase
        as *mut *const ::core::ffi::c_char;
    status = cb.expect("non-null function pointer")(str_hash.data, str_hash.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    match (*hex).type_0 as ::core::ffi::c_uint {
        0 | 1 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                hmo.offset((*rgba).r as isize) as *const lxb_char_t as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                hmo.offset((*rgba).g as isize) as *const lxb_char_t as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                hmo.offset((*rgba).b as isize) as *const lxb_char_t as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if (*hex).type_0 as ::core::ffi::c_uint
                == LXB_CSS_PROPERTY_COLOR_HEX_TYPE_4 as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    hmo.offset((*rgba).a as isize) as *const lxb_char_t
                        as *mut lxb_char_t,
                    1 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
        }
        2 | 3 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(*hmt.offset((*rgba).r as isize) as *mut lxb_char_t, 2 as size_t, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(*hmt.offset((*rgba).g as isize) as *mut lxb_char_t, 2 as size_t, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = cb
                .expect(
                    "non-null function pointer",
                )(*hmt.offset((*rgba).b as isize) as *mut lxb_char_t, 2 as size_t, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if (*hex).type_0 as ::core::ffi::c_uint
                == LXB_CSS_PROPERTY_COLOR_HEX_TYPE_8 as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(
                    *hmt.offset((*rgba).a as isize) as *mut lxb_char_t,
                    2 as size_t,
                    ctx,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
        }
        _ => {}
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_css_value_color_rgb_sr(
    mut rgb: *const lxb_css_value_color_rgba_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_value_type_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut sep: *const lexbor_str_t = ::core::ptr::null::<lexbor_str_t>();
    if type_0 == LXB_CSS_COLOR_RGB as ::core::ffi::c_int as lxb_css_value_type_t {
        status = cb
            .expect("non-null function pointer")(str_rgb.data, str_rgb.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        status = cb
            .expect("non-null function pointer")(str_rgba.data, str_rgba.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    sep = if php_zend_type_core::value_is_nonzero((*rgb).old as ::core::ffi::c_int) {
        &raw const lxb_str_comma
    } else {
        &raw const lxb_css_value_str_ws
    };
    status = lxb_css_value_number_percentage_sr(&raw const (*rgb).r, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*rgb).g, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*rgb).b, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*rgb).a.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return cb
            .expect(
                "non-null function pointer",
            )(lxb_str_rp.data, lxb_str_rp.length, ctx);
    }
    sep = if php_zend_type_core::value_is_nonzero((*rgb).old as ::core::ffi::c_int) {
        &raw const lxb_str_comma
    } else {
        &raw const lxb_str_alpha
    };
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*rgb).a, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return cb
        .expect("non-null function pointer")(lxb_str_rp.data, lxb_str_rp.length, ctx);
}
unsafe extern "C" fn lxb_css_value_color_hsl_sr(
    mut hsl: *const lxb_css_value_color_hsla_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_value_type_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut sep: *const lexbor_str_t = ::core::ptr::null::<lexbor_str_t>();
    match type_0 {
        221 => {
            status = cb
                .expect("non-null function pointer")(str_hsl.data, str_hsl.length, ctx);
        }
        222 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_hsla.data, str_hsla.length, ctx);
        }
        223 => {
            status = cb
                .expect("non-null function pointer")(str_hwb.data, str_hwb.length, ctx);
        }
        _ => return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t,
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    sep = if php_zend_type_core::value_is_nonzero((*hsl).old as ::core::ffi::c_int) {
        &raw const lxb_str_comma
    } else {
        &raw const lxb_css_value_str_ws
    };
    status = lxb_css_value_hue_sr(&raw const (*hsl).h, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_percentage_type_sr(&raw const (*hsl).s, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_percentage_type_sr(&raw const (*hsl).l, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*hsl).a.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return cb
            .expect(
                "non-null function pointer",
            )(lxb_str_rp.data, lxb_str_rp.length, ctx);
    }
    sep = if php_zend_type_core::value_is_nonzero((*hsl).old as ::core::ffi::c_int) {
        &raw const lxb_str_comma
    } else {
        &raw const lxb_str_alpha
    };
    status = cb.expect("non-null function pointer")((*sep).data, (*sep).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*hsl).a, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return cb
        .expect("non-null function pointer")(lxb_str_rp.data, lxb_str_rp.length, ctx);
}
unsafe extern "C" fn lxb_css_value_color_lab_sr(
    mut lab: *const lxb_css_value_color_lab_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_value_type_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    match type_0 {
        224 => {
            status = cb
                .expect("non-null function pointer")(str_lab.data, str_lab.length, ctx);
        }
        226 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_oklab.data, str_oklab.length, ctx);
        }
        _ => return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t,
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lab).l, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_css_value_str_ws.data, lxb_css_value_str_ws.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lab).a, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_css_value_str_ws.data, lxb_css_value_str_ws.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lab).b, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*lab).alpha.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return cb
            .expect(
                "non-null function pointer",
            )(lxb_str_rp.data, lxb_str_rp.length, ctx);
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_str_alpha.data, lxb_str_alpha.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lab).alpha, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return cb
        .expect("non-null function pointer")(lxb_str_rp.data, lxb_str_rp.length, ctx);
}
unsafe extern "C" fn lxb_css_value_color_lch_sr(
    mut lch: *const lxb_css_value_color_lch_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_value_type_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    match type_0 {
        225 => {
            status = cb
                .expect("non-null function pointer")(str_lch.data, str_lch.length, ctx);
        }
        227 => {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_oklch.data, str_oklch.length, ctx);
        }
        _ => return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t,
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lch).l, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_css_value_str_ws.data, lxb_css_value_str_ws.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lch).c, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_css_value_str_ws.data, lxb_css_value_str_ws.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_hue_sr(&raw const (*lch).h, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*lch).a.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return cb
            .expect(
                "non-null function pointer",
            )(lxb_str_rp.data, lxb_str_rp.length, ctx);
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(lxb_str_alpha.data, lxb_str_alpha.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_number_percentage_sr(&raw const (*lch).a, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return cb
        .expect("non-null function pointer")(lxb_str_rp.data, lxb_str_rp.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_value_color_serialize(
    mut color: *const lxb_css_value_color_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    match (*color).type_0 {
        51 => return lxb_css_value_color_hex_sr(&raw const (*color).u.hex, cb, ctx),
        219 | 220 => {
            return lxb_css_value_color_rgb_sr(
                &raw const (*color).u.rgb,
                cb,
                ctx,
                (*color).type_0,
            );
        }
        221 | 222 | 223 => {
            return lxb_css_value_color_hsl_sr(
                &raw const (*color).u.hsl,
                cb,
                ctx,
                (*color).type_0,
            );
        }
        224 | 226 => {
            return lxb_css_value_color_lab_sr(
                &raw const (*color).u.lab,
                cb,
                ctx,
                (*color).type_0,
            );
        }
        225 | 227 => {
            return lxb_css_value_color_lch_sr(
                &raw const (*color).u.lch,
                cb,
                ctx,
                (*color).type_0,
            );
        }
        0 => {}
        _ => return lxb_css_value_serialize((*color).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn run_static_initializers() {
    str_per = lexbor_str_t {
        data: b"%\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_lch = lexbor_str_t {
        data: b"lch(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_oklch = lexbor_str_t {
        data: b"oklch(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_str_rp = lexbor_str_t {
        data: b")\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_str_alpha = lexbor_str_t {
        data: b" / \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_css_value_str_ws = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_lab = lexbor_str_t {
        data: b"lab(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_oklab = lexbor_str_t {
        data: b"oklab(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_hsl = lexbor_str_t {
        data: b"hsl(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_hsla = lexbor_str_t {
        data: b"hsla(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_hwb = lexbor_str_t {
        data: b"hwb(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_str_comma = lexbor_str_t {
        data: b", \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_rgb = lexbor_str_t {
        data: b"rgb(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_rgba = lexbor_str_t {
        data: b"rgba(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_hash = lexbor_str_t {
        data: b"#\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
