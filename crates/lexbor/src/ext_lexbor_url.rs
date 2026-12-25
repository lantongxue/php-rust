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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_create() -> *mut lexbor_mraw_t;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_destroy(
        mraw: *mut lexbor_mraw_t,
        destroy_self: bool,
    ) -> *mut lexbor_mraw_t;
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
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_init_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_realloc(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        new_size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_check_size(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        plus_len: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append_one(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: lxb_char_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_append_lowercase(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_plog_init(
        plog: *mut lexbor_plog_t,
        init_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_plog_destroy(
        plog: *mut lexbor_plog_t,
        self_destroy: bool,
    ) -> *mut lexbor_plog_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lxb_encoding_encode_iso_2022_jp_eof_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
    ) -> int8_t;
    fn lxb_encoding_decode_valid_utf_8_single(
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_valid_utf_8_single_reverse(
        end: *mut *const lxb_char_t,
        begin: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_data(encoding: lxb_encoding_t) -> *const lxb_encoding_data_t;
    fn lxb_unicode_idna_create() -> *mut lxb_unicode_idna_t;
    fn lxb_unicode_idna_init(idna: *mut lxb_unicode_idna_t) -> lxb_status_t;
    fn lxb_unicode_idna_clean(idna: *mut lxb_unicode_idna_t);
    fn lxb_unicode_idna_destroy(
        idna: *mut lxb_unicode_idna_t,
        self_destroy: bool,
    ) -> *mut lxb_unicode_idna_t;
    fn lxb_unicode_idna_to_ascii(
        idna: *mut lxb_unicode_idna_t,
        data: *const lxb_char_t,
        length: size_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
        flags: lxb_unicode_idna_flag_t,
    ) -> lxb_status_t;
    fn lxb_unicode_idna_to_unicode(
        idna: *mut lxb_unicode_idna_t,
        data: *const lxb_char_t,
        length: size_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
        flags: lxb_unicode_idna_flag_t,
    ) -> lxb_status_t;
    static lexbor_str_res_alphanumeric_character: [size_t; 256];
    static lexbor_str_res_alpha_character: [size_t; 256];
    static mut lexbor_str_res_char_to_two_hex_value: [*const ::core::ffi::c_char; 257];
    static lexbor_str_res_map_num: [lxb_char_t; 256];
    static lexbor_str_res_map_hex: [lxb_char_t; 256];
    fn lexbor_conv_int64_to_data(
        num: int64_t,
        buf: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
    fn lexbor_conv_dec_to_hex(
        number: uint32_t,
        out: *mut lxb_char_t,
        length: size_t,
        upper: bool,
    ) -> size_t;
}
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type size_t = usize;
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lexbor_callback_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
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
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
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
pub struct lexbor_plog_entry_t {
    pub data: *const lxb_char_t,
    pub context: *mut ::core::ffi::c_void,
    pub id: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_plog_t {
    pub list: lexbor_array_obj_t,
}
pub type lxb_encoding_t = ::core::ffi::c_uint;
pub const LXB_ENCODING_LAST_ENTRY: lxb_encoding_t = 43;
pub const LXB_ENCODING_X_USER_DEFINED: lxb_encoding_t = 42;
pub const LXB_ENCODING_X_MAC_CYRILLIC: lxb_encoding_t = 41;
pub const LXB_ENCODING_WINDOWS_874: lxb_encoding_t = 40;
pub const LXB_ENCODING_WINDOWS_1258: lxb_encoding_t = 39;
pub const LXB_ENCODING_WINDOWS_1257: lxb_encoding_t = 38;
pub const LXB_ENCODING_WINDOWS_1256: lxb_encoding_t = 37;
pub const LXB_ENCODING_WINDOWS_1255: lxb_encoding_t = 36;
pub const LXB_ENCODING_WINDOWS_1254: lxb_encoding_t = 35;
pub const LXB_ENCODING_WINDOWS_1253: lxb_encoding_t = 34;
pub const LXB_ENCODING_WINDOWS_1252: lxb_encoding_t = 33;
pub const LXB_ENCODING_WINDOWS_1251: lxb_encoding_t = 32;
pub const LXB_ENCODING_WINDOWS_1250: lxb_encoding_t = 31;
pub const LXB_ENCODING_REPLACEMENT: lxb_encoding_t = 30;
pub const LXB_ENCODING_MACINTOSH: lxb_encoding_t = 29;
pub const LXB_ENCODING_GB18030: lxb_encoding_t = 28;
pub const LXB_ENCODING_UTF_8: lxb_encoding_t = 27;
pub const LXB_ENCODING_UTF_16LE: lxb_encoding_t = 26;
pub const LXB_ENCODING_UTF_16BE: lxb_encoding_t = 25;
pub const LXB_ENCODING_SHIFT_JIS: lxb_encoding_t = 24;
pub const LXB_ENCODING_KOI8_U: lxb_encoding_t = 23;
pub const LXB_ENCODING_KOI8_R: lxb_encoding_t = 22;
pub const LXB_ENCODING_ISO_8859_8_I: lxb_encoding_t = 21;
pub const LXB_ENCODING_ISO_8859_8: lxb_encoding_t = 20;
pub const LXB_ENCODING_ISO_8859_7: lxb_encoding_t = 19;
pub const LXB_ENCODING_ISO_8859_6: lxb_encoding_t = 18;
pub const LXB_ENCODING_ISO_8859_5: lxb_encoding_t = 17;
pub const LXB_ENCODING_ISO_8859_4: lxb_encoding_t = 16;
pub const LXB_ENCODING_ISO_8859_3: lxb_encoding_t = 15;
pub const LXB_ENCODING_ISO_8859_2: lxb_encoding_t = 14;
pub const LXB_ENCODING_ISO_8859_16: lxb_encoding_t = 13;
pub const LXB_ENCODING_ISO_8859_15: lxb_encoding_t = 12;
pub const LXB_ENCODING_ISO_8859_14: lxb_encoding_t = 11;
pub const LXB_ENCODING_ISO_8859_13: lxb_encoding_t = 10;
pub const LXB_ENCODING_ISO_8859_10: lxb_encoding_t = 9;
pub const LXB_ENCODING_ISO_2022_JP: lxb_encoding_t = 8;
pub const LXB_ENCODING_IBM866: lxb_encoding_t = 7;
pub const LXB_ENCODING_GBK: lxb_encoding_t = 6;
pub const LXB_ENCODING_EUC_KR: lxb_encoding_t = 5;
pub const LXB_ENCODING_EUC_JP: lxb_encoding_t = 4;
pub const LXB_ENCODING_BIG5: lxb_encoding_t = 3;
pub const LXB_ENCODING_UNDEFINED: lxb_encoding_t = 2;
pub const LXB_ENCODING_AUTO: lxb_encoding_t = 1;
pub const LXB_ENCODING_DEFAULT: lxb_encoding_t = 0;
pub type C2RustUnnamed_0 = ::core::ffi::c_int;
pub const LXB_ENCODING_ENCODE_SMALL_BUFFER: C2RustUnnamed_0 = -2;
pub const LXB_ENCODING_ENCODE_ERROR: C2RustUnnamed_0 = -1;
pub const LXB_ENCODING_ENCODE_OK: C2RustUnnamed_0 = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_CONTINUE: C2RustUnnamed_1 = 3145727;
pub const LXB_ENCODING_DECODE_ERROR: C2RustUnnamed_1 = 2097151;
pub const LXB_ENCODING_DECODE_MAX_CODEPOINT: C2RustUnnamed_1 = 1114111;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_utf_8_t {
    pub need: ::core::ffi::c_uint,
    pub lower: lxb_char_t,
    pub upper: lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_gb18030_t {
    pub first: lxb_char_t,
    pub second: lxb_char_t,
    pub third: lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_euc_jp_t {
    pub lead: lxb_char_t,
    pub is_jis0212: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_ctx_2022_jp_t {
    pub lead: lxb_char_t,
    pub prepand: lxb_char_t,
    pub state: ::core::ffi::c_uint,
    pub out_state: ::core::ffi::c_uint,
    pub out_flag: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_data {
    pub encoding: lxb_encoding_t,
    pub encode: lxb_encoding_encode_f,
    pub decode: lxb_encoding_decode_f,
    pub encode_single: lxb_encoding_encode_single_f,
    pub decode_single: lxb_encoding_decode_single_f,
    pub name: *mut lxb_char_t,
}
pub type lxb_encoding_decode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_codepoint_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_decode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_codepoint_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_codepoint_t,
    pub replace_len: size_t,
    pub codepoint: lxb_codepoint_t,
    pub second_codepoint: lxb_codepoint_t,
    pub prepend: bool,
    pub have_error: bool,
    pub status: lxb_status_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub utf_8: lxb_encoding_ctx_utf_8_t,
    pub gb18030: lxb_encoding_ctx_gb18030_t,
    pub lead: ::core::ffi::c_uint,
    pub euc_jp: lxb_encoding_ctx_euc_jp_t,
    pub iso_2022_jp: lxb_encoding_ctx_2022_jp_t,
}
pub type lxb_encoding_data_t = lxb_encoding_data;
pub type lxb_encoding_encode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *mut lxb_char_t,
        *const lxb_char_t,
        lxb_codepoint_t,
    ) -> int8_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_encode_t {
    pub encoding_data: *const lxb_encoding_data_t,
    pub buffer_out: *mut lxb_char_t,
    pub buffer_length: size_t,
    pub buffer_used: size_t,
    pub replace_to: *const lxb_char_t,
    pub replace_len: size_t,
    pub state: ::core::ffi::c_uint,
}
pub type lxb_encoding_decode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_decode_t,
        *mut *const lxb_char_t,
        *const lxb_char_t,
    ) -> lxb_status_t,
>;
pub type lxb_encoding_encode_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *const lxb_codepoint_t,
        *const lxb_codepoint_t,
    ) -> lxb_status_t,
>;
pub type lxb_unicode_quick_type_t = uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_normalizer {
    pub decomposition: lxb_unicode_de_handler_f,
    pub composition: lxb_unicode_co_handler_f,
    pub starter: *mut lxb_unicode_buffer_t,
    pub buf: *mut lxb_unicode_buffer_t,
    pub end: *const lxb_unicode_buffer_t,
    pub p: *mut lxb_unicode_buffer_t,
    pub ican: *mut lxb_unicode_buffer_t,
    pub tmp: [lxb_char_t; 4],
    pub tmp_lenght: uint8_t,
    pub quick_ccc: uint8_t,
    pub quick_type: lxb_unicode_quick_type_t,
    pub flush_cp: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_buffer_t {
    pub cp: lxb_codepoint_t,
    pub ccc: uint8_t,
}
pub type lxb_unicode_co_handler_f = Option<
    unsafe extern "C" fn(
        *mut lxb_unicode_buffer_t,
        *mut lxb_unicode_buffer_t,
        *mut lxb_unicode_buffer_t,
    ) -> (),
>;
pub type lxb_unicode_de_handler_f = Option<
    unsafe extern "C" fn(
        *mut lxb_unicode_normalizer_t,
        lxb_codepoint_t,
        *mut *mut lxb_unicode_buffer_t,
        *mut *const lxb_unicode_buffer_t,
    ) -> *mut lxb_unicode_buffer_t,
>;
pub type lxb_unicode_normalizer_t = lxb_unicode_normalizer;
pub type lxb_unicode_idna_flag_t = ::core::ffi::c_uint;
pub const LXB_UNICODE_IDNA_FLAG_VERIFY_DNS_LENGTH: lxb_unicode_idna_flag_t = 64;
pub const LXB_UNICODE_IDNA_FLAG_TRANSITIONAL_PROCESSING: lxb_unicode_idna_flag_t = 32;
pub const LXB_UNICODE_IDNA_FLAG_CHECK_JOINERS: lxb_unicode_idna_flag_t = 16;
pub const LXB_UNICODE_IDNA_FLAG_CHECK_BIDI: lxb_unicode_idna_flag_t = 8;
pub const LXB_UNICODE_IDNA_FLAG_CHECK_HYPHENS: lxb_unicode_idna_flag_t = 4;
pub const LXB_UNICODE_IDNA_FLAG_USE_STD3ASCII_RULES: lxb_unicode_idna_flag_t = 2;
pub const LXB_UNICODE_IDNA_FLAG_UNDEF: lxb_unicode_idna_flag_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_idna_t {
    pub normalizer: lxb_unicode_normalizer_t,
}
pub type lxb_url_error_type_t = ::core::ffi::c_uint;
pub const LXB_URL_ERROR_TYPE__LAST_ENTRY: lxb_url_error_type_t = 29;
pub const LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER_HOST: lxb_url_error_type_t = 28;
pub const LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER: lxb_url_error_type_t = 27;
pub const LXB_URL_ERROR_TYPE_PORT_INVALID: lxb_url_error_type_t = 26;
pub const LXB_URL_ERROR_TYPE_PORT_OUT_OF_RANGE: lxb_url_error_type_t = 25;
pub const LXB_URL_ERROR_TYPE_HOST_MISSING: lxb_url_error_type_t = 24;
pub const LXB_URL_ERROR_TYPE_INVALID_CREDENTIALS: lxb_url_error_type_t = 23;
pub const LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS: lxb_url_error_type_t = 22;
pub const LXB_URL_ERROR_TYPE_MISSING_SCHEME_NON_RELATIVE_URL: lxb_url_error_type_t = 21;
pub const LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS: lxb_url_error_type_t = 20;
pub const LXB_URL_ERROR_TYPE_INVALID_URL_UNIT: lxb_url_error_type_t = 19;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_FEW_PARTS: lxb_url_error_type_t = 18;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_OUT_OF_RANGE_PART: lxb_url_error_type_t = 17;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT: lxb_url_error_type_t = 16;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_MANY_PIECES: lxb_url_error_type_t = 15;
pub const LXB_URL_ERROR_TYPE_IPV6_TOO_FEW_PIECES: lxb_url_error_type_t = 14;
pub const LXB_URL_ERROR_TYPE_IPV6_INVALID_CODE_POINT: lxb_url_error_type_t = 13;
pub const LXB_URL_ERROR_TYPE_IPV6_MULTIPLE_COMPRESSION: lxb_url_error_type_t = 12;
pub const LXB_URL_ERROR_TYPE_IPV6_TOO_MANY_PIECES: lxb_url_error_type_t = 11;
pub const LXB_URL_ERROR_TYPE_IPV6_INVALID_COMPRESSION: lxb_url_error_type_t = 10;
pub const LXB_URL_ERROR_TYPE_IPV6_UNCLOSED: lxb_url_error_type_t = 9;
pub const LXB_URL_ERROR_TYPE_IPV4_OUT_OF_RANGE_PART: lxb_url_error_type_t = 8;
pub const LXB_URL_ERROR_TYPE_IPV4_NON_DECIMAL_PART: lxb_url_error_type_t = 7;
pub const LXB_URL_ERROR_TYPE_IPV4_NON_NUMERIC_PART: lxb_url_error_type_t = 6;
pub const LXB_URL_ERROR_TYPE_IPV4_TOO_MANY_PARTS: lxb_url_error_type_t = 5;
pub const LXB_URL_ERROR_TYPE_IPV4_EMPTY_PART: lxb_url_error_type_t = 4;
pub const LXB_URL_ERROR_TYPE_HOST_INVALID_CODE_POINT: lxb_url_error_type_t = 3;
pub const LXB_URL_ERROR_TYPE_DOMAIN_INVALID_CODE_POINT: lxb_url_error_type_t = 2;
pub const LXB_URL_ERROR_TYPE_DOMAIN_TO_UNICODE: lxb_url_error_type_t = 1;
pub const LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII: lxb_url_error_type_t = 0;
pub type lxb_url_state_t = ::core::ffi::c_uint;
pub const LXB_URL_STATE_FRAGMENT_STATE: lxb_url_state_t = 21;
pub const LXB_URL_STATE_QUERY_STATE: lxb_url_state_t = 20;
pub const LXB_URL_STATE_OPAQUE_PATH_STATE: lxb_url_state_t = 19;
pub const LXB_URL_STATE_PATH_STATE: lxb_url_state_t = 18;
pub const LXB_URL_STATE_PATH_START_STATE: lxb_url_state_t = 17;
pub const LXB_URL_STATE_FILE_HOST_STATE: lxb_url_state_t = 16;
pub const LXB_URL_STATE_FILE_SLASH_STATE: lxb_url_state_t = 15;
pub const LXB_URL_STATE_FILE_STATE: lxb_url_state_t = 14;
pub const LXB_URL_STATE_PORT_STATE: lxb_url_state_t = 13;
pub const LXB_URL_STATE_HOSTNAME_STATE: lxb_url_state_t = 12;
pub const LXB_URL_STATE_HOST_STATE: lxb_url_state_t = 11;
pub const LXB_URL_STATE_AUTHORITY_STATE: lxb_url_state_t = 10;
pub const LXB_URL_STATE_SPECIAL_AUTHORITY_IGNORE_SLASHES_STATE: lxb_url_state_t = 9;
pub const LXB_URL_STATE_SPECIAL_AUTHORITY_SLASHES_STATE: lxb_url_state_t = 8;
pub const LXB_URL_STATE_RELATIVE_SLASH_STATE: lxb_url_state_t = 7;
pub const LXB_URL_STATE_RELATIVE_STATE: lxb_url_state_t = 6;
pub const LXB_URL_STATE_PATH_OR_AUTHORITY_STATE: lxb_url_state_t = 5;
pub const LXB_URL_STATE_SPECIAL_RELATIVE_OR_AUTHORITY_STATE: lxb_url_state_t = 4;
pub const LXB_URL_STATE_NO_SCHEME_STATE: lxb_url_state_t = 3;
pub const LXB_URL_STATE_SCHEME_STATE: lxb_url_state_t = 2;
pub const LXB_URL_STATE_SCHEME_START_STATE: lxb_url_state_t = 1;
pub const LXB_URL_STATE__UNDEF: lxb_url_state_t = 0;
pub type lxb_url_scheme_type_t = ::core::ffi::c_uint;
pub const LXB_URL_SCHEMEL_TYPE__LAST_ENTRY: lxb_url_scheme_type_t = 8;
pub const LXB_URL_SCHEMEL_TYPE_FILE: lxb_url_scheme_type_t = 7;
pub const LXB_URL_SCHEMEL_TYPE_FTP: lxb_url_scheme_type_t = 6;
pub const LXB_URL_SCHEMEL_TYPE_WSS: lxb_url_scheme_type_t = 5;
pub const LXB_URL_SCHEMEL_TYPE_WS: lxb_url_scheme_type_t = 4;
pub const LXB_URL_SCHEMEL_TYPE_HTTPS: lxb_url_scheme_type_t = 3;
pub const LXB_URL_SCHEMEL_TYPE_HTTP: lxb_url_scheme_type_t = 2;
pub const LXB_URL_SCHEMEL_TYPE__UNKNOWN: lxb_url_scheme_type_t = 1;
pub const LXB_URL_SCHEMEL_TYPE__UNDEF: lxb_url_scheme_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_scheme_data_t {
    pub name: lexbor_str_t,
    pub port: uint16_t,
    pub type_0: lxb_url_scheme_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_scheme_t {
    pub name: lexbor_str_t,
    pub type_0: lxb_url_scheme_type_t,
}
pub type lxb_url_host_type_t = ::core::ffi::c_uint;
pub const LXB_URL_HOST_TYPE_EMPTY: lxb_url_host_type_t = 5;
pub const LXB_URL_HOST_TYPE_IPV6: lxb_url_host_type_t = 4;
pub const LXB_URL_HOST_TYPE_IPV4: lxb_url_host_type_t = 3;
pub const LXB_URL_HOST_TYPE_OPAQUE: lxb_url_host_type_t = 2;
pub const LXB_URL_HOST_TYPE_DOMAIN: lxb_url_host_type_t = 1;
pub const LXB_URL_HOST_TYPE__UNDEF: lxb_url_host_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_host_t {
    pub type_0: lxb_url_host_type_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub ipv6: [uint16_t; 8],
    pub ipv4: uint32_t,
    pub opaque: lexbor_str_t,
    pub domain: lexbor_str_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_path_t {
    pub str_0: lexbor_str_t,
    pub length: size_t,
    pub opaque: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_t {
    pub scheme: lxb_url_scheme_t,
    pub host: lxb_url_host_t,
    pub username: lexbor_str_t,
    pub password: lexbor_str_t,
    pub port: uint16_t,
    pub has_port: bool,
    pub path: lxb_url_path_t,
    pub query: lexbor_str_t,
    pub fragment: lexbor_str_t,
    pub mraw: *mut lexbor_mraw_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_parser_t {
    pub url: *mut lxb_url_t,
    pub mraw: *mut lexbor_mraw_t,
    pub log: *mut lexbor_plog_t,
    pub idna: *mut lxb_unicode_idna_t,
    pub buffer: *mut lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_search_entry {
    pub name: lexbor_str_t,
    pub value: lexbor_str_t,
    pub next: *mut lxb_url_search_entry_t,
    pub prev: *mut lxb_url_search_entry_t,
}
pub type lxb_url_search_entry_t = lxb_url_search_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_search_params_t {
    pub first: *mut lxb_url_search_entry_t,
    pub last: *mut lxb_url_search_entry_t,
    pub mraw: *mut lexbor_mraw_t,
    pub length: size_t,
}
pub type lxb_url_search_params_match_f = Option<
    unsafe extern "C" fn(
        *mut lxb_url_search_params_t,
        *mut lxb_url_search_entry_t,
        *mut ::core::ffi::c_void,
    ) -> lexbor_action_t,
>;
pub type lxb_url_map_type_t = ::core::ffi::c_uint;
pub const LXB_URL_MAP_ALL: lxb_url_map_type_t = 255;
pub const LXB_URL_MAP_X_WWW_FORM: lxb_url_map_type_t = 128;
pub const LXB_URL_MAP_COMPONENT: lxb_url_map_type_t = 64;
pub const LXB_URL_MAP_USERINFO: lxb_url_map_type_t = 32;
pub const LXB_URL_MAP_PATH: lxb_url_map_type_t = 16;
pub const LXB_URL_MAP_SPECIAL_QUERY: lxb_url_map_type_t = 8;
pub const LXB_URL_MAP_QUERY: lxb_url_map_type_t = 4;
pub const LXB_URL_MAP_FRAGMENT: lxb_url_map_type_t = 2;
pub const LXB_URL_MAP_C0: lxb_url_map_type_t = 1;
pub const LXB_URL_MAP_UNDEF: lxb_url_map_type_t = 0;
pub type lxb_url_host_opt_t = ::core::ffi::c_uint;
pub const LXB_URL_HOST_OPT_IDNA: lxb_url_host_opt_t = 4;
pub const LXB_URL_HOST_OPT_DECODE: lxb_url_host_opt_t = 2;
pub const LXB_URL_HOST_OPT_NOT_SPECIAL: lxb_url_host_opt_t = 1;
pub const LXB_URL_HOST_OPT_UNDEF: lxb_url_host_opt_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_idna_ctx_t {
    pub mraw: *mut lexbor_mraw_t,
    pub str_0: *mut lexbor_str_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_search_params_ctx_t {
    pub out_buf: *mut *mut lexbor_str_t,
    pub out_length: size_t,
    pub out_size: size_t,
}
static mut mp_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut lh_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut esc_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut colon_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut dsol_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut at_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut dt_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut qm_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut hs_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut ob_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
static mut cb_str: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null_mut::<lxb_char_t>(),
    length: 0,
};
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn lexbor_mraw_data_size(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return *((data as *mut uint8_t)
        .offset(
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
#[inline]
unsafe extern "C" fn lexbor_str_size(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_mraw_data_size((*str).data as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lexbor_plog_create() -> *mut lexbor_plog_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_plog_t>() as size_t)
        as *mut lexbor_plog_t;
}
#[inline]
unsafe extern "C" fn lexbor_plog_clean(mut plog: *mut lexbor_plog_t) {
    lexbor_array_obj_clean(&raw mut (*plog).list);
}
#[inline]
unsafe extern "C" fn lexbor_plog_push(
    mut plog: *mut lexbor_plog_t,
    mut data: *const lxb_char_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut id: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut lexbor_plog_entry_t = ::core::ptr::null_mut::<
        lexbor_plog_entry_t,
    >();
    if php_zend_type_core::ptr_is_absent(plog.is_null()) {
        return NULL;
    }
    entry = lexbor_array_obj_push(&raw mut (*plog).list) as *mut lexbor_plog_entry_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return NULL;
    }
    (*entry).data = data;
    (*entry).context = ctx;
    (*entry).id = id;
    return entry as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_init_single(
    mut encode: *mut lxb_encoding_encode_t,
    mut encoding_data: *const lxb_encoding_data_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        encode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_encode_t>() as size_t,
    );
    (*encode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
pub const LXB_URL_BUFFER_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const LXB_URL_BUFFER_NUM_SIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
static mut lxb_url_map: [uint8_t; 256] = [
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_FRAGMENT as ::core::ffi::c_int
        | LXB_URL_MAP_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_FRAGMENT as ::core::ffi::c_int
        | LXB_URL_MAP_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int | LXB_URL_MAP_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_FRAGMENT as ::core::ffi::c_int
        | LXB_URL_MAP_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_FRAGMENT as ::core::ffi::c_int
        | LXB_URL_MAP_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_SPECIAL_QUERY as ::core::ffi::c_int
        | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_PATH as ::core::ffi::c_int | LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int | LXB_URL_MAP_PATH as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_PATH as ::core::ffi::c_int | LXB_URL_MAP_FRAGMENT as ::core::ffi::c_int
        | LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_UNDEF as ::core::ffi::c_int as uint8_t,
    (LXB_URL_MAP_PATH as ::core::ffi::c_int | LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    (LXB_URL_MAP_PATH as ::core::ffi::c_int | LXB_URL_MAP_USERINFO as ::core::ffi::c_int
        | LXB_URL_MAP_COMPONENT as ::core::ffi::c_int
        | LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int) as uint8_t,
    LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
    LXB_URL_MAP_ALL as ::core::ffi::c_int as uint8_t,
];
static mut lxb_url_map_forbidden_domain_cp: [lxb_char_t; 128] = [
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0x8 as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xb as ::core::ffi::c_int as lxb_char_t,
    0xc as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xe as ::core::ffi::c_int as lxb_char_t,
    0xf as ::core::ffi::c_int as lxb_char_t,
    0x10 as ::core::ffi::c_int as lxb_char_t,
    0x11 as ::core::ffi::c_int as lxb_char_t,
    0x12 as ::core::ffi::c_int as lxb_char_t,
    0x13 as ::core::ffi::c_int as lxb_char_t,
    0x14 as ::core::ffi::c_int as lxb_char_t,
    0x15 as ::core::ffi::c_int as lxb_char_t,
    0x16 as ::core::ffi::c_int as lxb_char_t,
    0x17 as ::core::ffi::c_int as lxb_char_t,
    0x18 as ::core::ffi::c_int as lxb_char_t,
    0x19 as ::core::ffi::c_int as lxb_char_t,
    0x1a as ::core::ffi::c_int as lxb_char_t,
    0x1b as ::core::ffi::c_int as lxb_char_t,
    0x1c as ::core::ffi::c_int as lxb_char_t,
    0x1d as ::core::ffi::c_int as lxb_char_t,
    0x1e as ::core::ffi::c_int as lxb_char_t,
    0x1f as ::core::ffi::c_int as lxb_char_t,
    0x20 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x23 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x25 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x2f as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3a as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3c as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3e as ::core::ffi::c_int as lxb_char_t,
    0x3f as ::core::ffi::c_int as lxb_char_t,
    0x40 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x5b as ::core::ffi::c_int as lxb_char_t,
    0x5c as ::core::ffi::c_int as lxb_char_t,
    0x5d as ::core::ffi::c_int as lxb_char_t,
    0x5e as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x7c as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x7f as ::core::ffi::c_int as lxb_char_t,
];
static mut lxb_url_map_forbidden_host_cp: [lxb_char_t; 128] = [
    0 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x20 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x23 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x2f as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3a as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3c as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3e as ::core::ffi::c_int as lxb_char_t,
    0x3f as ::core::ffi::c_int as lxb_char_t,
    0x40 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x5b as ::core::ffi::c_int as lxb_char_t,
    0x5c as ::core::ffi::c_int as lxb_char_t,
    0x5d as ::core::ffi::c_int as lxb_char_t,
    0x5e as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x7c as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
static mut lxb_url_map_num_8: [lxb_char_t; 256] = [
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
static mut lxb_url_codepoint_alphanumeric: [lxb_char_t; 160] = [
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x21 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x24 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x26 as ::core::ffi::c_int as lxb_char_t,
    0x27 as ::core::ffi::c_int as lxb_char_t,
    0x28 as ::core::ffi::c_int as lxb_char_t,
    0x29 as ::core::ffi::c_int as lxb_char_t,
    0x2a as ::core::ffi::c_int as lxb_char_t,
    0x2b as ::core::ffi::c_int as lxb_char_t,
    0x2c as ::core::ffi::c_int as lxb_char_t,
    0x2d as ::core::ffi::c_int as lxb_char_t,
    0x2e as ::core::ffi::c_int as lxb_char_t,
    0x2f as ::core::ffi::c_int as lxb_char_t,
    0x30 as ::core::ffi::c_int as lxb_char_t,
    0x31 as ::core::ffi::c_int as lxb_char_t,
    0x32 as ::core::ffi::c_int as lxb_char_t,
    0x33 as ::core::ffi::c_int as lxb_char_t,
    0x34 as ::core::ffi::c_int as lxb_char_t,
    0x35 as ::core::ffi::c_int as lxb_char_t,
    0x36 as ::core::ffi::c_int as lxb_char_t,
    0x37 as ::core::ffi::c_int as lxb_char_t,
    0x38 as ::core::ffi::c_int as lxb_char_t,
    0x39 as ::core::ffi::c_int as lxb_char_t,
    0x3a as ::core::ffi::c_int as lxb_char_t,
    0x3b as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3d as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x3f as ::core::ffi::c_int as lxb_char_t,
    0x40 as ::core::ffi::c_int as lxb_char_t,
    0x41 as ::core::ffi::c_int as lxb_char_t,
    0x42 as ::core::ffi::c_int as lxb_char_t,
    0x43 as ::core::ffi::c_int as lxb_char_t,
    0x44 as ::core::ffi::c_int as lxb_char_t,
    0x45 as ::core::ffi::c_int as lxb_char_t,
    0x46 as ::core::ffi::c_int as lxb_char_t,
    0x47 as ::core::ffi::c_int as lxb_char_t,
    0x48 as ::core::ffi::c_int as lxb_char_t,
    0x49 as ::core::ffi::c_int as lxb_char_t,
    0x4a as ::core::ffi::c_int as lxb_char_t,
    0x4b as ::core::ffi::c_int as lxb_char_t,
    0x4c as ::core::ffi::c_int as lxb_char_t,
    0x4d as ::core::ffi::c_int as lxb_char_t,
    0x4e as ::core::ffi::c_int as lxb_char_t,
    0x4f as ::core::ffi::c_int as lxb_char_t,
    0x50 as ::core::ffi::c_int as lxb_char_t,
    0x51 as ::core::ffi::c_int as lxb_char_t,
    0x52 as ::core::ffi::c_int as lxb_char_t,
    0x53 as ::core::ffi::c_int as lxb_char_t,
    0x54 as ::core::ffi::c_int as lxb_char_t,
    0x55 as ::core::ffi::c_int as lxb_char_t,
    0x56 as ::core::ffi::c_int as lxb_char_t,
    0x57 as ::core::ffi::c_int as lxb_char_t,
    0x58 as ::core::ffi::c_int as lxb_char_t,
    0x59 as ::core::ffi::c_int as lxb_char_t,
    0x5a as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x5f as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x61 as ::core::ffi::c_int as lxb_char_t,
    0x62 as ::core::ffi::c_int as lxb_char_t,
    0x63 as ::core::ffi::c_int as lxb_char_t,
    0x64 as ::core::ffi::c_int as lxb_char_t,
    0x65 as ::core::ffi::c_int as lxb_char_t,
    0x66 as ::core::ffi::c_int as lxb_char_t,
    0x67 as ::core::ffi::c_int as lxb_char_t,
    0x68 as ::core::ffi::c_int as lxb_char_t,
    0x69 as ::core::ffi::c_int as lxb_char_t,
    0x6a as ::core::ffi::c_int as lxb_char_t,
    0x6b as ::core::ffi::c_int as lxb_char_t,
    0x6c as ::core::ffi::c_int as lxb_char_t,
    0x6d as ::core::ffi::c_int as lxb_char_t,
    0x6e as ::core::ffi::c_int as lxb_char_t,
    0x6f as ::core::ffi::c_int as lxb_char_t,
    0x70 as ::core::ffi::c_int as lxb_char_t,
    0x71 as ::core::ffi::c_int as lxb_char_t,
    0x72 as ::core::ffi::c_int as lxb_char_t,
    0x73 as ::core::ffi::c_int as lxb_char_t,
    0x74 as ::core::ffi::c_int as lxb_char_t,
    0x75 as ::core::ffi::c_int as lxb_char_t,
    0x76 as ::core::ffi::c_int as lxb_char_t,
    0x77 as ::core::ffi::c_int as lxb_char_t,
    0x78 as ::core::ffi::c_int as lxb_char_t,
    0x79 as ::core::ffi::c_int as lxb_char_t,
    0x7a as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0x7e as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
static mut lxb_url_path_map: [lxb_char_t; 256] = [
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
];
static mut lxb_url_scheme_res: [lxb_url_scheme_data_t; 8] = [lxb_url_scheme_data_t {
    name: lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    },
    port: 0,
    type_0: LXB_URL_SCHEMEL_TYPE__UNDEF,
}; 8];
static mut lxb_url_scheme_length: size_t = 0;
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parser_create() -> *mut lxb_url_parser_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_url_parser_t>() as size_t,
    ) as *mut lxb_url_parser_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parser_init(
    mut parser: *mut lxb_url_parser_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut itmy: bool = false;
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    itmy = false_0 != 0;
    if php_zend_type_core::ptr_is_absent(mraw.is_null()) {
        mraw = lexbor_mraw_create();
        status = lexbor_mraw_init(mraw, LXB_URL_BUFFER_SIZE as size_t);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            if itmy {
                lexbor_mraw_destroy(mraw, true_0 != 0);
            }
            memset(
                parser as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<lxb_url_parser_t>() as size_t,
            );
            return status;
        } else {
            itmy = true_0 != 0;
        }
    }
    (*parser).mraw = mraw;
    (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
    (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
    (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parser_clean(mut parser: *mut lxb_url_parser_t) {
    (*parser).url = ::core::ptr::null_mut::<lxb_url_t>();
    if php_zend_type_core::ptr_is_present((*parser).log.is_null()) {
        lexbor_plog_clean((*parser).log);
    }
    if php_zend_type_core::ptr_is_present((*parser).buffer.is_null()) {
        (*parser).buffer = lexbor_free((*parser).buffer as *mut ::core::ffi::c_void)
            as *mut lxb_char_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parser_destroy(
    mut parser: *mut lxb_url_parser_t,
    mut destroy_self: bool,
) -> *mut lxb_url_parser_t {
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_parser_t>();
    }
    (*parser).log = lexbor_plog_destroy((*parser).log, true_0 != 0);
    (*parser).idna = lxb_unicode_idna_destroy((*parser).idna, true_0 != 0);
    if php_zend_type_core::ptr_is_present((*parser).buffer.is_null()) {
        (*parser).buffer = lexbor_free((*parser).buffer as *mut ::core::ffi::c_void)
            as *mut lxb_char_t;
    }
    if destroy_self {
        return lexbor_free(parser as *mut ::core::ffi::c_void) as *mut lxb_url_parser_t;
    }
    return parser;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parser_memory_destroy(
    mut parser: *mut lxb_url_parser_t,
) {
    (*parser).mraw = lexbor_mraw_destroy((*parser).mraw, true_0 != 0);
}
unsafe extern "C" fn lxb_url_log_append(
    mut parser: *mut lxb_url_parser_t,
    mut pos: *const lxb_char_t,
    mut type_0: lxb_url_error_type_t,
) -> lxb_status_t {
    let mut entry: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent((*parser).log.is_null()) {
        (*parser).log = lexbor_plog_create();
        status = lexbor_plog_init(
            (*parser).log,
            5 as size_t,
            ::core::mem::size_of::<lexbor_plog_entry_t>() as size_t,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    entry = lexbor_plog_push((*parser).log, pos, NULL, type_0 as ::core::ffi::c_uint);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_str_init(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut size: size_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        p = lexbor_str_init(str, mraw, length);
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    } else {
        size = (*str).length.wrapping_add(length);
        if size > lexbor_str_size(str) {
            p = lexbor_str_realloc(str, mraw, size);
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_str_copy(
    mut src: *const lexbor_str_t,
    mut dst: *mut lexbor_str_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*src).data.is_null()) {
        *dst = *src;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_present((*dst).data.is_null()) {
        if (*dst).length >= (*src).length {
            memcpy(
                (*dst).data as *mut ::core::ffi::c_void,
                (*src).data as *const ::core::ffi::c_void,
                (*src).length.wrapping_add(1 as size_t),
            );
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        lexbor_str_destroy(dst, dst_mraw, false_0 != 0);
    }
    lexbor_str_init_append(dst, dst_mraw, (*src).data, (*src).length);
    return (if php_zend_type_core::ptr_is_present((*dst).data.is_null()) {
        LXB_STATUS_OK as ::core::ffi::c_int
    } else {
        LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
    }) as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_url_is_noncharacter(mut cp: lxb_codepoint_t) -> bool {
    if cp >= 0xfdd0 as lxb_codepoint_t && cp <= 0xfdef as lxb_codepoint_t {
        return true_0 != 0;
    }
    match cp {
        65534 | 65535 | 131070 | 131071 | 196606 | 196607 | 262142 | 262143 | 327678
        | 327679 | 393214 | 393215 | 458750 | 458751 | 524286 | 524287 | 589822 | 589823
        | 655358 | 655359 | 720894 | 720895 | 786430 | 786431 | 851966 | 851967 | 917502
        | 917503 | 983038 | 983039 | 1048574 | 1048575 | 1114110 | 1114111 => {
            return true_0 != 0;
        }
        _ => {}
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_url_is_url_codepoint(mut cp: lxb_codepoint_t) -> bool {
    if cp >= 0xa0 as lxb_codepoint_t && cp <= 0x1fffff as lxb_codepoint_t {
        if cp >= 0xd800 as lxb_codepoint_t && cp <= 0xdfff as lxb_codepoint_t {
            return false_0 != 0;
        }
        return !(cp > 0x10ffff as lxb_codepoint_t
            || php_zend_type_core::value_is_nonzero(lxb_url_is_noncharacter(cp) as ::core::ffi::c_int));
    }
    return lxb_url_codepoint_alphanumeric[cp as lxb_char_t as usize]
        as ::core::ffi::c_int != 0xff as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn lxb_url_is_special(mut url: *const lxb_url_t) -> bool {
    return (*url).scheme.type_0 as ::core::ffi::c_uint
        != LXB_URL_SCHEMEL_TYPE__UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn lxb_url_scheme_by_type(
    mut type_0: lxb_url_scheme_type_t,
) -> *const lxb_url_scheme_data_t {
    return (&raw const lxb_url_scheme_res as *const lxb_url_scheme_data_t)
        .offset(type_0 as isize) as *const lxb_url_scheme_data_t;
}
#[inline]
unsafe extern "C" fn lxb_url_scheme_is_special(
    mut scheme: *const lxb_url_scheme_data_t,
) -> bool {
    return (*scheme).type_0 as ::core::ffi::c_uint
        != LXB_URL_SCHEMEL_TYPE__UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn lxb_url_scheme_is_equal(
    mut first: *const lxb_url_scheme_t,
    mut second: *const lxb_url_scheme_t,
) -> bool {
    if (*first).type_0 as ::core::ffi::c_uint != (*second).type_0 as ::core::ffi::c_uint
    {
        return false_0 != 0;
    }
    if (*first).type_0 as ::core::ffi::c_uint
        == LXB_URL_SCHEMEL_TYPE__UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*first).name.length != (*second).name.length {
            return false_0 != 0;
        }
        return memcmp(
            (*first).name.data as *const ::core::ffi::c_void,
            (*second).name.data as *const ::core::ffi::c_void,
            (*first).name.length,
        ) == 0 as ::core::ffi::c_int;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_url_scheme_equal_port(
    mut type_0: lxb_url_scheme_type_t,
    mut port: uint16_t,
) -> bool {
    return lxb_url_scheme_res[type_0 as usize].port as ::core::ffi::c_int
        == port as ::core::ffi::c_int;
}
unsafe extern "C" fn lxb_url_scheme_copy(
    mut src: *const lxb_url_scheme_t,
    mut dst: *mut lxb_url_scheme_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    (*dst).type_0 = (*src).type_0;
    return lxb_url_str_copy(&raw const (*src).name, &raw mut (*dst).name, dst_mraw);
}
unsafe extern "C" fn lxb_url_scheme_copy_special(
    mut src: *const lxb_url_scheme_data_t,
    mut dst: *mut lxb_url_scheme_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    (*dst).type_0 = (*src).type_0;
    return lxb_url_str_copy(&raw const (*src).name, &raw mut (*dst).name, dst_mraw);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_path_set_null(mut url: *mut lxb_url_t) {
    if php_zend_type_core::ptr_is_absent((*url).path.str_0.data.is_null()) {
        return;
    }
    lexbor_str_destroy(&raw mut (*url).path.str_0, (*url).mraw, false_0 != 0);
    (*url).path.str_0.length = 0 as size_t;
    (*url).path.length = 0 as size_t;
    (*url).path.opaque = false_0 != 0;
}
unsafe extern "C" fn lxb_url_path_copy(
    mut src: *const lxb_url_t,
    mut dst: *mut lxb_url_t,
) -> lxb_status_t {
    let mut to: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut str: *const lexbor_str_t = ::core::ptr::null::<lexbor_str_t>();
    if php_zend_type_core::ptr_is_present((*dst).path.str_0.data.is_null()) {
        lxb_url_path_set_null(dst);
    }
    (*dst).path.opaque = (*src).path.opaque;
    if php_zend_type_core::ptr_is_absent((*src).path.str_0.data.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    (*dst).path.length = (*src).path.length;
    str = &raw const (*src).path.str_0;
    to = &raw mut (*dst).path.str_0;
    (*to).data = lexbor_mraw_alloc((*dst).mraw, (*str).length.wrapping_add(1 as size_t))
        as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent((*to).data.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        (*to).data as *mut ::core::ffi::c_void,
        (*str).data as *const ::core::ffi::c_void,
        (*str).length.wrapping_add(1 as size_t),
    );
    (*to).length = (*str).length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_path_shorten(mut url: *mut lxb_url_t) {
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    str = &raw mut (*url).path.str_0;
    if (*url).scheme.type_0 as ::core::ffi::c_uint
        == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_one((*url).path.length)
    {
        if (*str).length >= 3 as size_t
            && (*(*str).data.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int >= 'a' as i32
                && *(*str).data.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int <= 'z' as i32
                || *(*str).data.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int >= 'A' as i32
                    && *(*str).data.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int <= 'Z' as i32)
            && *(*str).data.offset(2 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == ':' as i32
        {
            return;
        }
    }
    if php_zend_type_core::value_is_zero((*url).path.length) || php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        return;
    }
    (*url).path.length = (*url).path.length.wrapping_sub(1 as size_t);
    begin = (*str).data;
    p = begin.offset((*str).length as isize);
    while p > begin {
        p = p.offset(-(1 as ::core::ffi::c_int as isize));
        if !(*p as ::core::ffi::c_int == '/' as i32) {
            continue;
        }
        *p = '\0' as i32 as lxb_char_t;
        break;
    }
    (*str).length = p.offset_from(begin) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn lxb_url_path_append_wo_slash(
    mut url: *mut lxb_url_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if php_zend_type_core::ptr_is_absent((*url).path.str_0.data.is_null()) {
        p = lexbor_str_init(&raw mut (*url).path.str_0, (*url).mraw, length);
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    p = lexbor_str_append(&raw mut (*url).path.str_0, (*url).mraw, data, length);
    return (if php_zend_type_core::ptr_is_present(p.is_null()) {
        LXB_STATUS_OK as ::core::ffi::c_int
    } else {
        LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
    }) as lxb_status_t;
}
unsafe extern "C" fn lxb_url_path_append(
    mut url: *mut lxb_url_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    str = &raw mut (*url).path.str_0;
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        p = lexbor_str_init(str, (*url).mraw, length.wrapping_add(1 as size_t));
    } else {
        p = lexbor_str_check_size(str, (*url).mraw, length.wrapping_add(2 as size_t));
    }
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    begin = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    *begin.offset(0 as ::core::ffi::c_int as isize) = '/' as i32 as lxb_char_t;
    if php_zend_type_core::value_is_positive(length) {
        memcpy(
            begin.offset(1 as ::core::ffi::c_int as isize) as *mut lxb_char_t
                as *mut ::core::ffi::c_void,
            data as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(length),
        );
    }
    (*str).length = (*str).length.wrapping_add(length.wrapping_add(1 as size_t));
    *(*str).data.offset((*str).length as isize) = '\0' as i32 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_path_list_push(
    mut url: *mut lxb_url_t,
    mut data: *mut lexbor_str_t,
) -> lxb_status_t {
    return lxb_url_path_append_wo_slash(url, (*data).data, (*data).length);
}
#[inline]
unsafe extern "C" fn lxb_url_query_copy(
    mut src: *const lexbor_str_t,
    mut dst: *mut lexbor_str_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    return lxb_url_str_copy(src, dst, dst_mraw);
}
#[inline]
unsafe extern "C" fn lxb_url_username_copy(
    mut src: *const lexbor_str_t,
    mut dst: *mut lexbor_str_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    return lxb_url_str_copy(src, dst, dst_mraw);
}
#[inline]
unsafe extern "C" fn lxb_url_password_copy(
    mut src: *const lexbor_str_t,
    mut dst: *mut lexbor_str_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    return lxb_url_str_copy(src, dst, dst_mraw);
}
unsafe extern "C" fn lxb_url_host_copy(
    mut src: *const lxb_url_host_t,
    mut dst: *mut lxb_url_host_t,
    mut dst_mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    if (*dst).type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*src).type_0 as ::core::ffi::c_uint
            == LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*dst).type_0 as ::core::ffi::c_uint
                <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                lexbor_str_destroy(&raw mut (*dst).u.domain, dst_mraw, false_0 != 0);
            }
            (*dst).type_0 = LXB_URL_HOST_TYPE__UNDEF;
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        if (*dst).type_0 as ::core::ffi::c_uint
            <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*src).type_0 as ::core::ffi::c_uint
                <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*dst).type_0 = (*src).type_0;
                return lxb_url_str_copy(
                    &raw const (*src).u.domain,
                    &raw mut (*dst).u.domain,
                    dst_mraw,
                );
            }
            lexbor_str_destroy(&raw mut (*dst).u.domain, dst_mraw, false_0 != 0);
        }
    }
    (*dst).type_0 = (*src).type_0;
    if (*src).type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*src).type_0 as ::core::ffi::c_uint
            == LXB_URL_HOST_TYPE_EMPTY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if (*src).type_0 as ::core::ffi::c_uint
        <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_url_str_copy(
            &raw const (*src).u.domain,
            &raw mut (*dst).u.domain,
            dst_mraw,
        );
    }
    if (*src).type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_IPV6 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        memcpy(
            &raw mut (*dst).u.ipv6 as *mut uint16_t as *mut ::core::ffi::c_void,
            &raw const (*src).u.ipv6 as *const uint16_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint16_t; 8]>() as size_t,
        );
    } else {
        (*dst).u.ipv4 = (*src).u.ipv4;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_url_host_destroy(
    mut host: *mut lxb_url_host_t,
    mut mraw: *mut lexbor_mraw_t,
) {
    if (*host).type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*host).type_0 as ::core::ffi::c_uint
            <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            lexbor_str_destroy(&raw mut (*host).u.domain, mraw, false_0 != 0);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_host_set_empty(
    mut host: *mut lxb_url_host_t,
    mut mraw: *mut lexbor_mraw_t,
) {
    lxb_url_host_destroy(host, mraw);
    (*host).type_0 = LXB_URL_HOST_TYPE_EMPTY;
}
#[inline]
unsafe extern "C" fn lxb_url_host_is_empty(mut host: *const lxb_url_host_t) -> bool {
    if (*host).type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_EMPTY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return true_0 != 0;
    }
    if (*host).type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_DOMAIN as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return php_zend_type_core::value_is_zero((*host).u.domain.length);
    }
    if (*host).type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return php_zend_type_core::value_is_zero((*host).u.opaque.length);
    }
    return false_0 != 0;
}
unsafe extern "C" fn lxb_url_host_eq(
    mut host: *mut lxb_url_host_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> bool {
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    if (*host).type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*host).type_0 as ::core::ffi::c_uint
            <= LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            str = &raw mut (*host).u.domain;
            return (*str).length == length
                && memcmp(
                    data as *const ::core::ffi::c_void,
                    (*str).data as *const ::core::ffi::c_void,
                    length,
                ) == 0 as ::core::ffi::c_int;
        }
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn lxb_url_port_set(mut url: *mut lxb_url_t, mut port: uint16_t) {
    (*url).port = port;
    (*url).has_port = true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_query_set_null(mut url: *mut lxb_url_t) {
    if php_zend_type_core::ptr_is_present((*url).query.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_fragment_set_null(mut url: *mut lxb_url_t) {
    if php_zend_type_core::ptr_is_present((*url).fragment.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).fragment, (*url).mraw, false_0 != 0);
    }
}
#[inline]
unsafe extern "C" fn lxb_url_includes_credentials(mut url: *const lxb_url_t) -> bool {
    return php_zend_type_core::value_is_nonzero((*url).username.length)
        || php_zend_type_core::value_is_nonzero((*url).password.length);
}
#[inline]
unsafe extern "C" fn lxb_url_encoding_init(
    mut encoding: *const lxb_encoding_data_t,
    mut encode: *mut lxb_encoding_encode_t,
) {
    lxb_encoding_encode_init_single(encode, encoding);
}
#[inline]
unsafe extern "C" fn lxb_url_output_encoding(
    mut encoding: lxb_encoding_t,
) -> lxb_encoding_t {
    match encoding as ::core::ffi::c_uint {
        0 | 1 | 2 | 30 | 25 | 26 => return LXB_ENCODING_UTF_8,
        _ => return encoding,
    };
}
unsafe extern "C" fn lxb_url_start_windows_drive_letter(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    let mut length: size_t = end.offset_from(data) as ::core::ffi::c_long as size_t;
    if length < 2 as size_t {
        return false_0 != 0;
    }
    if !(*data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        >= 'a' as i32
        && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            <= 'z' as i32
        || *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >= 'A' as i32
            && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                <= 'Z' as i32)
        || *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != ':' as i32
            && *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '|' as i32
    {
        return false_0 != 0;
    }
    if length > 2 as size_t
        && !(*data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            || *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\\' as i32
            || *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '?' as i32
            || *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '#' as i32)
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn lxb_url_windows_drive_letter(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    let mut length: size_t = end.offset_from(data) as ::core::ffi::c_long as size_t;
    if length < 2 as size_t {
        return false_0 != 0;
    }
    return (*data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        >= 'a' as i32
        && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            <= 'z' as i32
        || *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >= 'A' as i32
            && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                <= 'Z' as i32)
        && (*data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
            || *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '|' as i32);
}
unsafe extern "C" fn lxb_url_normalized_windows_drive_letter(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    let mut length: size_t = end.offset_from(data) as ::core::ffi::c_long as size_t;
    if length < 2 as size_t {
        return false_0 != 0;
    }
    return (*data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        >= 'a' as i32
        && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            <= 'z' as i32
        || *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >= 'A' as i32
            && *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                <= 'Z' as i32)
        && *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32;
}
unsafe extern "C" fn lxb_url_cannot_have_user_pass_port(
    mut url: *mut lxb_url_t,
) -> bool {
    return php_zend_type_core::value_is_nonzero(lxb_url_host_is_empty(&raw mut (*url).host) as ::core::ffi::c_int)
        || (*url).host.type_0 as ::core::ffi::c_uint
            == LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*url).scheme.type_0 as ::core::ffi::c_uint
            == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parse(
    mut parser: *mut lxb_url_parser_t,
    mut base_url: *const lxb_url_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_url_t {
    lxb_url_parse_basic(
        parser,
        ::core::ptr::null_mut::<lxb_url_t>(),
        base_url,
        data,
        length,
        LXB_URL_STATE__UNDEF,
        LXB_ENCODING_AUTO,
    );
    return (*parser).url;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_parse_basic(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut base_url: *const lxb_url_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut override_state: lxb_url_state_t,
    mut encoding: lxb_encoding_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    status = lxb_url_parse_basic_h(
        parser,
        url,
        base_url,
        data,
        length,
        override_state,
        encoding,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if (*parser).url != url {
            (*parser).url = lxb_url_destroy((*parser).url);
        }
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_parse_basic_h(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut base_url: *const lxb_url_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut override_state: lxb_url_state_t,
    mut encoding: lxb_encoding_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut at_sign: bool = false;
    let mut inside_bracket: bool = false;
    let mut len: size_t = 0;
    let mut port: uint32_t = 0;
    let mut status: lxb_status_t = 0;
    let mut tmp_str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    let mut state: lxb_url_state_t = LXB_URL_STATE__UNDEF;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut tmp: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut pswd: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut buf: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut orig_data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut c: lxb_char_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut map_type: lxb_url_map_type_t = LXB_URL_MAP_UNDEF;
    let mut schm: *const lxb_url_scheme_data_t = ::core::ptr::null::<
        lxb_url_scheme_data_t,
    >();
    let mut enc: *const lxb_encoding_data_t = ::core::ptr::null::<lxb_encoding_data_t>();
    let mut opt: lxb_url_host_opt_t = LXB_URL_HOST_OPT_UNDEF;
    if php_zend_type_core::ptr_is_absent(url.is_null()) {
        url = lexbor_mraw_calloc(
            (*parser).mraw,
            ::core::mem::size_of::<lxb_url_t>() as size_t,
        ) as *mut lxb_url_t;
        if php_zend_type_core::ptr_is_absent(url.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        (*url).mraw = (*parser).mraw;
        status = lxb_url_leading_trailing(parser, &raw mut data, &raw mut length);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    (*parser).url = url;
    orig_data = data;
    buf = lxb_url_remove_tab_newline(parser, data, &raw mut length);
    if buf != data {
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        data = buf;
    }
    state = LXB_URL_STATE_SCHEME_START_STATE;
    if override_state as ::core::ffi::c_uint
        != LXB_URL_STATE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        state = override_state;
    }
    encoding = lxb_url_output_encoding(encoding);
    enc = lxb_encoding_data(encoding);
    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
        if buf != orig_data {
            (*parser).buffer = buf as *mut lxb_char_t;
        }
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    inside_bracket = false_0 != 0;
    p = data;
    end = data.offset(length as isize);
    schm = lxb_url_scheme_by_type(LXB_URL_SCHEMEL_TYPE__UNDEF);
    '_again: loop {
        match state as ::core::ffi::c_uint {
            1 => {
                if p >= end
                    || lexbor_str_res_alpha_character[*p as usize] == 0xff as size_t
                {
                    if override_state as ::core::ffi::c_uint
                        == LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        state = LXB_URL_STATE_NO_SCHEME_STATE;
                        continue;
                    } else {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                }
            }
            2 => {}
            3 => {
                if php_zend_type_core::ptr_is_absent(base_url.is_null()) {
                    current_block = 13876844087623644953;
                    break;
                }
                if (*base_url).path.opaque {
                    if p >= end || *p as ::core::ffi::c_int != '#' as i32 {
                        current_block = 13876844087623644953;
                        break;
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    status = lxb_url_scheme_copy(
                        &raw const (*base_url).scheme,
                        &raw mut (*url).scheme,
                        (*url).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    status = lxb_url_path_copy(base_url, url);
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    status = lxb_url_query_copy(
                        &raw const (*base_url).query,
                        &raw mut (*url).query,
                        (*url).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    lxb_url_fragment_set_null(url);
                    state = LXB_URL_STATE_FRAGMENT_STATE;
                    continue;
                } else if (*base_url).scheme.type_0 as ::core::ffi::c_uint
                    != LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    state = LXB_URL_STATE_RELATIVE_STATE;
                    continue;
                } else {
                    state = LXB_URL_STATE_FILE_STATE;
                    continue;
                }
            }
            4 => {
                if end.offset_from(p) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
                    && *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32
                    && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32
                {
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_SPECIAL_AUTHORITY_IGNORE_SLASHES_STATE;
                    continue;
                } else {
                    status = lxb_url_log_append(
                        parser,
                        p,
                        LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    state = LXB_URL_STATE_RELATIVE_STATE;
                    continue;
                }
            }
            5 => {
                if p < end && *p as ::core::ffi::c_int == '/' as i32 {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_AUTHORITY_STATE;
                } else {
                    state = LXB_URL_STATE_PATH_STATE;
                }
                continue;
            }
            6 => {
                status = lxb_url_scheme_copy(
                    &raw const (*base_url).scheme,
                    &raw mut (*url).scheme,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                if end.offset_from(p) as ::core::ffi::c_long >= 1 as ::core::ffi::c_long
                {
                    if *p as ::core::ffi::c_int == '/' as i32 {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                        state = LXB_URL_STATE_RELATIVE_SLASH_STATE;
                        continue;
                    } else if php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
                        && *p as ::core::ffi::c_int == '\\' as i32
                    {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        state = LXB_URL_STATE_RELATIVE_SLASH_STATE;
                        continue;
                    }
                }
                status = lxb_url_username_copy(
                    &raw const (*base_url).username,
                    &raw mut (*url).username,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                status = lxb_url_password_copy(
                    &raw const (*base_url).password,
                    &raw mut (*url).password,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                status = lxb_url_host_copy(
                    &raw const (*base_url).host,
                    &raw mut (*url).host,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                if (*base_url).has_port {
                    lxb_url_port_set(url, (*base_url).port);
                }
                status = lxb_url_path_copy(base_url, url);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                status = lxb_url_query_copy(
                    &raw const (*base_url).query,
                    &raw mut (*url).query,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                if php_zend_type_core::value_is_zero(end.offset_from(p) as ::core::ffi::c_long)
                {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                if *p as ::core::ffi::c_int == '?' as i32 {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
                    state = LXB_URL_STATE_QUERY_STATE;
                    continue;
                } else if *p as ::core::ffi::c_int == '#' as i32 {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    lexbor_str_destroy(
                        &raw mut (*url).fragment,
                        (*url).mraw,
                        false_0 != 0,
                    );
                    state = LXB_URL_STATE_FRAGMENT_STATE;
                    continue;
                } else {
                    lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
                    lxb_url_path_shorten(url);
                    state = LXB_URL_STATE_PATH_STATE;
                    continue;
                }
            }
            7 => {
                c = (if end.offset_from(p) as ::core::ffi::c_long
                    >= 1 as ::core::ffi::c_long
                {
                    *p as ::core::ffi::c_int
                } else {
                    '\0' as i32
                }) as lxb_char_t;
                if php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
                    && (c as ::core::ffi::c_int == '/' as i32
                        || c as ::core::ffi::c_int == '\\' as i32)
                {
                    if c as ::core::ffi::c_int == '\\' as i32 {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_SPECIAL_AUTHORITY_IGNORE_SLASHES_STATE;
                    continue;
                } else if c as ::core::ffi::c_int == '/' as i32 {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_AUTHORITY_STATE;
                    continue;
                } else {
                    status = lxb_url_username_copy(
                        &raw const (*base_url).username,
                        &raw mut (*url).username,
                        (*url).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    status = lxb_url_password_copy(
                        &raw const (*base_url).password,
                        &raw mut (*url).password,
                        (*url).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    status = lxb_url_host_copy(
                        &raw const (*base_url).host,
                        &raw mut (*url).host,
                        (*url).mraw,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    if (*base_url).has_port {
                        lxb_url_port_set(url, (*base_url).port);
                    }
                    state = LXB_URL_STATE_PATH_STATE;
                    continue;
                }
            }
            8 => {
                state = LXB_URL_STATE_SPECIAL_AUTHORITY_IGNORE_SLASHES_STATE;
                if end.offset_from(p) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
                    && *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32
                    && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32
                {
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                } else {
                    status = lxb_url_log_append(
                        parser,
                        p,
                        LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                }
                continue;
            }
            9 => {
                if p >= end
                    || *p as ::core::ffi::c_int != '/' as i32
                        && *p as ::core::ffi::c_int != '\\' as i32
                {
                    state = LXB_URL_STATE_AUTHORITY_STATE;
                    continue;
                } else {
                    status = lxb_url_log_append(
                        parser,
                        p,
                        LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    continue;
                }
            }
            10 => {
                begin = p;
                pswd = ::core::ptr::null::<lxb_char_t>();
                at_sign = false_0 != 0;
                while p < end {
                    c = *p;
                    match c as ::core::ffi::c_int {
                        64 => {
                            status = lxb_url_log_append(
                                parser,
                                p,
                                LXB_URL_ERROR_TYPE_INVALID_CREDENTIALS,
                            );
                            if status
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return status;
                            }
                            if p == begin {
                                at_sign = true_0 != 0;
                            } else {
                                tmp = if php_zend_type_core::ptr_is_present(pswd.is_null()) {
                                    pswd.offset(-(1 as ::core::ffi::c_int as isize))
                                } else {
                                    p
                                };
                                if tmp > begin {
                                    status = lxb_url_percent_encode_after_utf_8(
                                        begin,
                                        tmp,
                                        &raw mut (*url).username,
                                        (*url).mraw,
                                        LXB_URL_MAP_USERINFO,
                                        false_0 != 0,
                                    );
                                    if status
                                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                    {
                                        if buf != orig_data {
                                            (*parser).buffer = buf as *mut lxb_char_t;
                                        }
                                        return status;
                                    }
                                }
                                if php_zend_type_core::ptr_is_present(pswd.is_null()) && p > pswd {
                                    status = lxb_url_percent_encode_after_utf_8(
                                        pswd,
                                        p,
                                        &raw mut (*url).password,
                                        (*url).mraw,
                                        LXB_URL_MAP_USERINFO,
                                        false_0 != 0,
                                    );
                                    if status
                                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                    {
                                        if buf != orig_data {
                                            (*parser).buffer = buf as *mut lxb_char_t;
                                        }
                                        return status;
                                    }
                                    pswd = p;
                                }
                                at_sign = true_0 != 0;
                                begin = p;
                            }
                        }
                        58 => {
                            if php_zend_type_core::ptr_is_absent(pswd.is_null()) {
                                pswd = p.offset(1 as ::core::ffi::c_int as isize);
                            }
                        }
                        47 | 92 | 63 | 35 => {
                            if !(c as ::core::ffi::c_int == '\\' as i32) {
                                break;
                            }
                            if lxb_url_is_special(url) {
                                break;
                            }
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            continue;
                        }
                        _ => {}
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                }
                if at_sign {
                    if begin == p
                        || begin == p.offset(-(1 as ::core::ffi::c_int as isize))
                    {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_HOST_MISSING,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    begin = begin.offset(1 as ::core::ffi::c_int as isize);
                }
                p = begin;
                state = LXB_URL_STATE_HOST_STATE;
                continue;
            }
            11 | 12 => {
                begin = p;
                if override_state as ::core::ffi::c_uint
                    != LXB_URL_STATE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*url).scheme.type_0 as ::core::ffi::c_uint
                        == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                {
                    state = LXB_URL_STATE_FILE_HOST_STATE;
                    continue;
                } else {
                    opt = !lxb_url_is_special(url) as ::core::ffi::c_int
                        as lxb_url_host_opt_t;
                    while p < end {
                        c = *p;
                        match c as ::core::ffi::c_int {
                            47 | 63 | 35 => {
                                break;
                            }
                            92 => {
                                if lxb_url_is_special(url) {
                                    break;
                                }
                            }
                            58 => {
                                if !inside_bracket {
                                    if p == begin {
                                        current_block = 13579527806571410707;
                                        break '_again;
                                    }
                                    if override_state as ::core::ffi::c_uint
                                        == LXB_URL_STATE_HOSTNAME_STATE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        if buf != orig_data {
                                            (*parser).buffer = buf as *mut lxb_char_t;
                                        }
                                        return LXB_STATUS_ERROR as ::core::ffi::c_int
                                            as lxb_status_t;
                                    }
                                    status = lxb_url_host_parse(
                                        parser,
                                        begin,
                                        p,
                                        &raw mut (*url).host,
                                        (*url).mraw,
                                        opt,
                                    );
                                    if status
                                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                    {
                                        if buf != orig_data {
                                            (*parser).buffer = buf as *mut lxb_char_t;
                                        }
                                        return status;
                                    }
                                    p = p.offset(1 as ::core::ffi::c_int as isize);
                                    state = LXB_URL_STATE_PORT_STATE;
                                    continue '_again;
                                }
                            }
                            91 => {
                                inside_bracket = true_0 != 0;
                            }
                            93 => {
                                inside_bracket = false_0 != 0;
                            }
                            37 => {
                                opt = ::core::mem::transmute::<
                                    ::core::ffi::c_uint,
                                    lxb_url_host_opt_t,
                                >(
                                    opt as ::core::ffi::c_uint
                                        | LXB_URL_HOST_OPT_DECODE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint,
                                );
                            }
                            88 | 120 => {
                                if p.offset(4 as ::core::ffi::c_int as isize) <= end
                                    && (*p.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == 'n' as i32
                                        || *p.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int == 'N' as i32)
                                    && *p.offset(2 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == '-' as i32
                                    && *p.offset(3 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == '-' as i32
                                {
                                    opt = ::core::mem::transmute::<
                                        ::core::ffi::c_uint,
                                        lxb_url_host_opt_t,
                                    >(
                                        opt as ::core::ffi::c_uint
                                            | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                as ::core::ffi::c_uint,
                                    );
                                    p = p.offset(3 as ::core::ffi::c_int as isize);
                                }
                            }
                            _ => {
                                if c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                                    opt = ::core::mem::transmute::<
                                        ::core::ffi::c_uint,
                                        lxb_url_host_opt_t,
                                    >(
                                        opt as ::core::ffi::c_uint
                                            | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                as ::core::ffi::c_uint,
                                    );
                                }
                            }
                        }
                        p = p.offset(1);
                    }
                    if begin == p && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int) {
                        current_block = 13579527806571410707;
                        break;
                    }
                    if override_state as ::core::ffi::c_uint
                        != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint && begin == p
                        && (php_zend_type_core::value_is_nonzero(lxb_url_includes_credentials(url) as ::core::ffi::c_int)
                            || php_zend_type_core::value_is_nonzero((*url).has_port as ::core::ffi::c_int))
                    {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                    }
                    status = lxb_url_host_parse(
                        parser,
                        begin,
                        p,
                        &raw mut (*url).host,
                        (*url).mraw,
                        opt,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    if override_state as ::core::ffi::c_uint
                        != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                    }
                    state = LXB_URL_STATE_PATH_START_STATE;
                    continue;
                }
            }
            13 => {
                begin = p;
                loop {
                    c = (if p < end { *p as ::core::ffi::c_int } else { '\0' as i32 })
                        as lxb_char_t;
                    if c as ::core::ffi::c_int >= '0' as i32
                        && c as ::core::ffi::c_int <= '9' as i32
                    {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                    } else if p >= end || c as ::core::ffi::c_int == '/' as i32
                        || c as ::core::ffi::c_int == '?' as i32
                        || c as ::core::ffi::c_int == '#' as i32
                        || php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
                            && c as ::core::ffi::c_int == '\\' as i32
                        || override_state as ::core::ffi::c_uint
                            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                    {
                        if begin == p {
                            if override_state as ::core::ffi::c_uint
                                != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            state = LXB_URL_STATE_PATH_START_STATE;
                            continue '_again;
                        } else {
                            port = 0 as uint32_t;
                            while begin < p {
                                let fresh0 = begin;
                                begin = begin.offset(1);
                                port = (lexbor_str_res_map_num[*fresh0 as usize]
                                    as uint32_t)
                                    .wrapping_add(port.wrapping_mul(10 as uint32_t));
                                if port > 65535 as uint32_t {
                                    status = lxb_url_log_append(
                                        parser,
                                        p,
                                        LXB_URL_ERROR_TYPE_PORT_OUT_OF_RANGE,
                                    );
                                    if status
                                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                    {
                                        if buf != orig_data {
                                            (*parser).buffer = buf as *mut lxb_char_t;
                                        }
                                        return status;
                                    }
                                    if buf != orig_data {
                                        (*parser).buffer = buf as *mut lxb_char_t;
                                    }
                                    return LXB_STATUS_ERROR_UNEXPECTED_DATA
                                        as ::core::ffi::c_int as lxb_status_t;
                                }
                            }
                            if !lxb_url_is_special(url)
                                || !lxb_url_scheme_equal_port(
                                    (*url).scheme.type_0,
                                    port as uint16_t,
                                )
                            {
                                (*url).port = port as uint16_t;
                                (*url).has_port = true_0 != 0;
                            } else {
                                (*url).port = 0 as uint16_t;
                                (*url).has_port = false_0 != 0;
                            }
                            if override_state as ::core::ffi::c_uint
                                != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            state = LXB_URL_STATE_PATH_START_STATE;
                            continue '_again;
                        }
                    } else {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_PORT_INVALID,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                }
            }
            14 => {
                schm = lxb_url_scheme_by_type(LXB_URL_SCHEMEL_TYPE_FILE);
                status = lxb_url_scheme_copy_special(
                    schm,
                    &raw mut (*url).scheme,
                    (*url).mraw,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
                lxb_url_host_set_empty(&raw mut (*url).host, (*url).mraw);
                c = (if p < end { *p as ::core::ffi::c_int } else { '\0' as i32 })
                    as lxb_char_t;
                if c as ::core::ffi::c_int == '/' as i32
                    || c as ::core::ffi::c_int == '\\' as i32
                {
                    if c as ::core::ffi::c_int == '\\' as i32 {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_FILE_SLASH_STATE;
                    continue;
                } else {
                    if php_zend_type_core::ptr_is_present(base_url.is_null())
                        && (*base_url).scheme.type_0 as ::core::ffi::c_uint
                            == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                    {
                        status = lxb_url_host_copy(
                            &raw const (*base_url).host,
                            &raw mut (*url).host,
                            (*url).mraw,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        status = lxb_url_path_copy(base_url, url);
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        status = lxb_url_query_copy(
                            &raw const (*base_url).query,
                            &raw mut (*url).query,
                            (*url).mraw,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if c as ::core::ffi::c_int == '?' as i32 {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            lexbor_str_destroy(
                                &raw mut (*url).query,
                                (*url).mraw,
                                false_0 != 0,
                            );
                            state = LXB_URL_STATE_QUERY_STATE;
                            continue;
                        } else if c as ::core::ffi::c_int == '#' as i32 {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            lexbor_str_destroy(
                                &raw mut (*url).fragment,
                                (*url).mraw,
                                false_0 != 0,
                            );
                            state = LXB_URL_STATE_FRAGMENT_STATE;
                            continue;
                        } else {
                            if p >= end {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            lexbor_str_destroy(
                                &raw mut (*url).query,
                                (*url).mraw,
                                false_0 != 0,
                            );
                            if !lxb_url_start_windows_drive_letter(p, end) {
                                lxb_url_path_shorten(url);
                            } else {
                                status = lxb_url_log_append(
                                    parser,
                                    p,
                                    LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER,
                                );
                                if status
                                    != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                {
                                    if buf != orig_data {
                                        (*parser).buffer = buf as *mut lxb_char_t;
                                    }
                                    return status;
                                }
                                lxb_url_path_set_null(url);
                            }
                        }
                    }
                    state = LXB_URL_STATE_PATH_STATE;
                    continue;
                }
            }
            15 => {
                c = (if p < end { *p as ::core::ffi::c_int } else { '\0' as i32 })
                    as lxb_char_t;
                if c as ::core::ffi::c_int == '/' as i32
                    || c as ::core::ffi::c_int == '\\' as i32
                {
                    if c as ::core::ffi::c_int == '\\' as i32 {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                    }
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    state = LXB_URL_STATE_FILE_HOST_STATE;
                    continue;
                } else {
                    if php_zend_type_core::ptr_is_present(base_url.is_null())
                        && (*base_url).scheme.type_0 as ::core::ffi::c_uint
                            == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                    {
                        status = lxb_url_host_copy(
                            &raw const (*base_url).host,
                            &raw mut (*url).host,
                            (*url).mraw,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if !lxb_url_start_windows_drive_letter(p, end)
                            && !(*base_url).path.opaque
                            && (*base_url).path.length >= 1 as size_t
                        {
                            tmp = lxb_url_path_part_by_index(
                                base_url,
                                (*(*base_url)
                                    .path
                                    .str_0
                                    .data
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int == '/' as i32) as ::core::ffi::c_int
                                    as size_t,
                                &raw mut len,
                            );
                            if php_zend_type_core::ptr_is_present(tmp.is_null())
                                && lxb_url_normalized_windows_drive_letter(
                                    tmp,
                                    tmp.offset(len as isize),
                                ) as ::core::ffi::c_int != 0
                            {
                                len = tmp
                                    .offset(len as isize)
                                    .offset_from((*base_url).path.str_0.data)
                                    as ::core::ffi::c_long as size_t;
                                status = lxb_url_path_append_wo_slash(
                                    url,
                                    (*base_url).path.str_0.data,
                                    len,
                                );
                                if status
                                    != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                {
                                    if buf != orig_data {
                                        (*parser).buffer = buf as *mut lxb_char_t;
                                    }
                                    return status;
                                }
                                (*url).path.length = (*url)
                                    .path
                                    .length
                                    .wrapping_add(1 as size_t);
                            }
                        }
                    }
                    state = LXB_URL_STATE_PATH_STATE;
                    continue;
                }
            }
            16 => {
                begin = p;
                opt = !lxb_url_is_special(url) as ::core::ffi::c_int
                    as lxb_url_host_opt_t;
                loop {
                    if p < end {
                        match *p as ::core::ffi::c_int {
                            47 | 92 | 63 | 35 => {}
                            37 => {
                                current_block = 13589160046733451419;
                                match current_block {
                                    13589160046733451419 => {
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        opt = ::core::mem::transmute::<
                                            ::core::ffi::c_uint,
                                            lxb_url_host_opt_t,
                                        >(
                                            opt as ::core::ffi::c_uint
                                                | LXB_URL_HOST_OPT_DECODE as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint,
                                        );
                                        continue;
                                    }
                                    17098077273159837533 => {
                                        if p.offset(4 as ::core::ffi::c_int as isize) <= end
                                            && (*p.offset(1 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == 'n' as i32
                                                || *p.offset(1 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_int == 'N' as i32)
                                            && *p.offset(2 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                            && *p.offset(3 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                        {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                            p = p.offset(3 as ::core::ffi::c_int as isize);
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                    _ => {
                                        if *p as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                }
                            }
                            88 | 120 => {
                                current_block = 17098077273159837533;
                                match current_block {
                                    13589160046733451419 => {
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        opt = ::core::mem::transmute::<
                                            ::core::ffi::c_uint,
                                            lxb_url_host_opt_t,
                                        >(
                                            opt as ::core::ffi::c_uint
                                                | LXB_URL_HOST_OPT_DECODE as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint,
                                        );
                                        continue;
                                    }
                                    17098077273159837533 => {
                                        if p.offset(4 as ::core::ffi::c_int as isize) <= end
                                            && (*p.offset(1 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == 'n' as i32
                                                || *p.offset(1 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_int == 'N' as i32)
                                            && *p.offset(2 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                            && *p.offset(3 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                        {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                            p = p.offset(3 as ::core::ffi::c_int as isize);
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                    _ => {
                                        if *p as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                }
                            }
                            _ => {
                                current_block = 16187251066110019812;
                                match current_block {
                                    13589160046733451419 => {
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        opt = ::core::mem::transmute::<
                                            ::core::ffi::c_uint,
                                            lxb_url_host_opt_t,
                                        >(
                                            opt as ::core::ffi::c_uint
                                                | LXB_URL_HOST_OPT_DECODE as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint,
                                        );
                                        continue;
                                    }
                                    17098077273159837533 => {
                                        if p.offset(4 as ::core::ffi::c_int as isize) <= end
                                            && (*p.offset(1 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == 'n' as i32
                                                || *p.offset(1 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_int == 'N' as i32)
                                            && *p.offset(2 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                            && *p.offset(3 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int == '-' as i32
                                        {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                            p = p.offset(3 as ::core::ffi::c_int as isize);
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                    _ => {
                                        if *p as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                                            opt = ::core::mem::transmute::<
                                                ::core::ffi::c_uint,
                                                lxb_url_host_opt_t,
                                            >(
                                                opt as ::core::ffi::c_uint
                                                    | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint,
                                            );
                                        }
                                        p = p.offset(1 as ::core::ffi::c_int as isize);
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    if override_state as ::core::ffi::c_uint
                        == LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                        && p.offset_from(begin) as ::core::ffi::c_long
                            == 2 as ::core::ffi::c_long
                        && lxb_url_windows_drive_letter(begin, p) as ::core::ffi::c_int
                            != 0
                    {
                        status = lxb_url_log_append(
                            parser,
                            begin,
                            LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER_HOST,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        p = begin;
                        state = LXB_URL_STATE_PATH_STATE;
                        continue '_again;
                    } else if p == begin {
                        lxb_url_host_set_empty(&raw mut (*url).host, (*url).mraw);
                        if override_state as ::core::ffi::c_uint
                            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                        }
                        state = LXB_URL_STATE_PATH_START_STATE;
                        continue '_again;
                    } else {
                        status = lxb_url_host_parse(
                            parser,
                            begin,
                            p,
                            &raw mut (*url).host,
                            (*url).mraw,
                            opt,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if lxb_url_host_eq(
                            &raw mut (*url).host,
                            lh_str.data,
                            lh_str.length,
                        ) {
                            lxb_url_host_set_empty(&raw mut (*url).host, (*url).mraw);
                        }
                        if override_state as ::core::ffi::c_uint
                            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                        }
                        state = LXB_URL_STATE_PATH_START_STATE;
                        continue '_again;
                    }
                }
            }
            17 => {
                c = (if p < end { *p as ::core::ffi::c_int } else { '\0' as i32 })
                    as lxb_char_t;
                if lxb_url_is_special(url) {
                    if c as ::core::ffi::c_int == '\\' as i32 {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                    } else if c as ::core::ffi::c_int == '/' as i32 {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                    }
                    state = LXB_URL_STATE_PATH_STATE;
                    continue;
                } else {
                    if override_state as ::core::ffi::c_uint
                        == LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        if c as ::core::ffi::c_int == '?' as i32 {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            state = LXB_URL_STATE_QUERY_STATE;
                            continue;
                        } else if c as ::core::ffi::c_int == '#' as i32 {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            state = LXB_URL_STATE_FRAGMENT_STATE;
                            continue;
                        }
                    }
                    if p < end {
                        if c as ::core::ffi::c_int == '/' as i32 {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                        }
                        state = LXB_URL_STATE_PATH_STATE;
                        continue;
                    } else {
                        if override_state as ::core::ffi::c_uint
                            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                            && (*url).host.type_0 as ::core::ffi::c_uint
                                == LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                        {
                            status = lxb_url_path_append(
                                url,
                                mp_str.data,
                                mp_str.length,
                            );
                            if status
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return status;
                            }
                            (*url).path.length = (*url)
                                .path
                                .length
                                .wrapping_add(1 as size_t);
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                        }
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                    }
                }
            }
            18 => {
                p = lxb_url_path_fast_path(
                    parser,
                    url,
                    p,
                    end,
                    override_state as ::core::ffi::c_uint
                        == LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                            as ::core::ffi::c_uint,
                );
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                if p >= end {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                match *p as ::core::ffi::c_int {
                    63 => {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                        state = LXB_URL_STATE_QUERY_STATE;
                    }
                    35 => {
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                        state = LXB_URL_STATE_FRAGMENT_STATE;
                    }
                    _ => {}
                }
                continue;
            }
            19 => {
                begin = p;
                (*url).path.opaque = true_0 != 0;
                loop {
                    if p >= end {
                        tmp_str.data = ::core::ptr::null_mut::<lxb_char_t>();
                        status = lxb_url_percent_encode_after_utf_8(
                            begin,
                            p,
                            &raw mut tmp_str,
                            (*url).mraw,
                            LXB_URL_MAP_C0,
                            false_0 != 0,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        status = lxb_url_path_list_push(url, &raw mut tmp_str);
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return status;
                    }
                    c = *p;
                    if c as ::core::ffi::c_int == '#' as i32
                        || c as ::core::ffi::c_int == '?' as i32
                    {
                        tmp_str.data = ::core::ptr::null_mut::<lxb_char_t>();
                        status = lxb_url_percent_encode_after_utf_8(
                            begin,
                            p,
                            &raw mut tmp_str,
                            (*url).mraw,
                            LXB_URL_MAP_C0,
                            false_0 != 0,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if p > begin
                            && *p.offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_int == ' ' as i32
                        {
                            tmp_str.length = tmp_str.length.wrapping_sub(1);
                            if lexbor_str_append(
                                    &raw mut tmp_str,
                                    (*url).mraw,
                                    b"%20\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const lxb_char_t,
                                    3 as size_t,
                                )
                                .is_null()
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                    as ::core::ffi::c_int as lxb_status_t;
                            }
                        }
                        status = lxb_url_path_list_push(url, &raw mut tmp_str);
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        p = p.offset(1 as ::core::ffi::c_int as isize);
                        if c as ::core::ffi::c_int == '#' as i32 {
                            state = LXB_URL_STATE_FRAGMENT_STATE;
                        } else {
                            state = LXB_URL_STATE_QUERY_STATE;
                        }
                        continue '_again;
                    } else {
                        tmp = p;
                        cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
                        if !lxb_url_is_url_codepoint(cp)
                            && cp != '%' as i32 as lxb_codepoint_t
                            || cp == '%' as i32 as lxb_codepoint_t
                                && ((end.offset_from(p) as ::core::ffi::c_long)
                                    < 2 as ::core::ffi::c_long
                                    || lexbor_str_res_map_hex[*p
                                        .offset(0 as ::core::ffi::c_int as isize) as usize]
                                        as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                                    || lexbor_str_res_map_hex[*p
                                        .offset(1 as ::core::ffi::c_int as isize) as usize]
                                        as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
                        {
                            status = lxb_url_log_append(
                                parser,
                                tmp,
                                LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                            );
                            if status
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return status;
                            }
                        }
                    }
                }
            }
            20 => {
                if encoding as ::core::ffi::c_uint
                    != LXB_ENCODING_UTF_8 as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (!lxb_url_is_special(url)
                        || (*schm).type_0 as ::core::ffi::c_uint
                            == LXB_URL_SCHEMEL_TYPE_WS as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        || (*schm).type_0 as ::core::ffi::c_uint
                            == LXB_URL_SCHEMEL_TYPE_WSS as ::core::ffi::c_int
                                as ::core::ffi::c_uint)
                {
                    encoding = LXB_ENCODING_UTF_8;
                    enc = lxb_encoding_data(encoding);
                    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
                        if buf != orig_data {
                            (*parser).buffer = buf as *mut lxb_char_t;
                        }
                        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                }
                begin = p;
                loop {
                    c = (if p < end { *p as ::core::ffi::c_int } else { '\0' as i32 })
                        as lxb_char_t;
                    if p >= end
                        || override_state as ::core::ffi::c_uint
                            == LXB_URL_STATE__UNDEF as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                            && *p as ::core::ffi::c_int == '#' as i32
                    {
                        if lxb_url_is_special(url) {
                            map_type = LXB_URL_MAP_SPECIAL_QUERY;
                        } else {
                            map_type = LXB_URL_MAP_QUERY;
                        }
                        status = lxb_url_percent_encode_after_encoding(
                            begin,
                            p,
                            &raw mut (*url).query,
                            (*url).mraw,
                            enc,
                            map_type,
                            false_0 != 0,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                        if p < end {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            state = LXB_URL_STATE_FRAGMENT_STATE;
                            continue '_again;
                        } else {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                        }
                    } else {
                        tmp = p;
                        cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
                        if !lxb_url_is_url_codepoint(cp)
                            && cp != '%' as i32 as lxb_codepoint_t
                            || cp == '%' as i32 as lxb_codepoint_t
                                && ((end.offset_from(p) as ::core::ffi::c_long)
                                    < 2 as ::core::ffi::c_long
                                    || lexbor_str_res_map_hex[*p
                                        .offset(0 as ::core::ffi::c_int as isize) as usize]
                                        as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                                    || lexbor_str_res_map_hex[*p
                                        .offset(1 as ::core::ffi::c_int as isize) as usize]
                                        as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
                        {
                            status = lxb_url_log_append(
                                parser,
                                tmp,
                                LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                            );
                            if status
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                            {
                                if buf != orig_data {
                                    (*parser).buffer = buf as *mut lxb_char_t;
                                }
                                return status;
                            }
                        }
                    }
                }
            }
            21 => {
                begin = p;
                while p < end {
                    tmp = p;
                    cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
                    if !lxb_url_is_url_codepoint(cp)
                        && cp != '%' as i32 as lxb_codepoint_t
                        || cp == '%' as i32 as lxb_codepoint_t
                            && ((end.offset_from(p) as ::core::ffi::c_long)
                                < 2 as ::core::ffi::c_long
                                || lexbor_str_res_map_hex[*p
                                    .offset(0 as ::core::ffi::c_int as isize) as usize]
                                    as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                                || lexbor_str_res_map_hex[*p
                                    .offset(1 as ::core::ffi::c_int as isize) as usize]
                                    as ::core::ffi::c_int == 0xff as ::core::ffi::c_int)
                    {
                        status = lxb_url_log_append(
                            parser,
                            tmp,
                            LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            if buf != orig_data {
                                (*parser).buffer = buf as *mut lxb_char_t;
                            }
                            return status;
                        }
                    }
                }
                status = lxb_url_percent_encode_after_utf_8(
                    begin,
                    p,
                    &raw mut (*url).fragment,
                    (*url).mraw,
                    LXB_URL_MAP_FRAGMENT,
                    false_0 != 0,
                );
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return status;
            }
            _ => {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
        }
        loop {
            p = p.offset(1);
            if !(p < end
                && (lexbor_str_res_alphanumeric_character[*p as usize] != 0xff as size_t
                    || *p as ::core::ffi::c_int == '+' as i32
                    || *p as ::core::ffi::c_int == '-' as i32
                    || *p as ::core::ffi::c_int == '.' as i32))
            {
                break;
            }
        }
        if p >= end || *p as ::core::ffi::c_int != ':' as i32 {
            if override_state as ::core::ffi::c_uint
                == LXB_URL_STATE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                p = data;
                state = LXB_URL_STATE_NO_SCHEME_STATE;
                continue;
            } else if p < end
                || override_state as ::core::ffi::c_uint
                    != LXB_URL_STATE_SCHEME_START_STATE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
            {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
        schm = lxb_url_scheme_find(
            data,
            p.offset_from(data) as ::core::ffi::c_long as size_t,
        );
        if override_state as ::core::ffi::c_uint
            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if lxb_url_is_special(url) as ::core::ffi::c_int
                != lxb_url_scheme_is_special(schm) as ::core::ffi::c_int
            {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
            if php_zend_type_core::value_is_nonzero((*url).has_port as ::core::ffi::c_int)
                || php_zend_type_core::value_is_nonzero(lxb_url_includes_credentials(url) as ::core::ffi::c_int)
            {
                if (*schm).type_0 as ::core::ffi::c_uint
                    == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
            }
            if (*url).scheme.type_0 as ::core::ffi::c_uint
                == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*url).host.type_0 as ::core::ffi::c_uint
                    == LXB_URL_HOST_TYPE_EMPTY as ::core::ffi::c_int
                        as ::core::ffi::c_uint
            {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        }
        (*url).scheme.type_0 = (*schm).type_0;
        (*url).scheme.name.length = 0 as size_t;
        status = lxb_url_str_init(
            &raw mut (*url).scheme.name,
            (*url).mraw,
            p.offset_from(data) as ::core::ffi::c_long as size_t,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            if buf != orig_data {
                (*parser).buffer = buf as *mut lxb_char_t;
            }
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        lexbor_str_append_lowercase(
            &raw mut (*url).scheme.name,
            (*url).mraw,
            data,
            p.offset_from(data) as ::core::ffi::c_long as size_t,
        );
        p = p.offset(1 as ::core::ffi::c_int as isize);
        if override_state as ::core::ffi::c_uint
            != LXB_URL_STATE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::value_is_nonzero((*url).has_port as ::core::ffi::c_int)
                && (*url).port as ::core::ffi::c_int
                    == (*schm).port as ::core::ffi::c_int
            {
                (*url).port = 0 as uint16_t;
                (*url).has_port = false_0 != 0;
            }
            if buf != orig_data {
                (*parser).buffer = buf as *mut lxb_char_t;
            }
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        if (*schm).type_0 as ::core::ffi::c_uint
            == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (end.offset_from(p) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long
                || *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '/' as i32
                || *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '/' as i32
            {
                status = lxb_url_log_append(
                    parser,
                    p,
                    LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    if buf != orig_data {
                        (*parser).buffer = buf as *mut lxb_char_t;
                    }
                    return status;
                }
            }
            state = LXB_URL_STATE_FILE_STATE;
        } else if lxb_url_scheme_is_special(schm) {
            if php_zend_type_core::ptr_is_present(base_url.is_null())
                && lxb_url_scheme_is_equal(
                    &raw mut (*url).scheme,
                    &raw const (*base_url).scheme,
                ) as ::core::ffi::c_int != 0
            {
                state = LXB_URL_STATE_SPECIAL_RELATIVE_OR_AUTHORITY_STATE;
            } else {
                state = LXB_URL_STATE_SPECIAL_AUTHORITY_SLASHES_STATE;
            }
        } else if p < end && *p as ::core::ffi::c_int == '/' as i32 {
            p = p.offset(1 as ::core::ffi::c_int as isize);
            state = LXB_URL_STATE_PATH_OR_AUTHORITY_STATE;
        } else {
            lxb_url_path_set_null(url);
            state = LXB_URL_STATE_OPAQUE_PATH_STATE;
        }
    }
    match current_block {
        13579527806571410707 => {
            status = lxb_url_log_append(parser, p, LXB_URL_ERROR_TYPE_HOST_MISSING);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return status;
            }
            if buf != orig_data {
                (*parser).buffer = buf as *mut lxb_char_t;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        _ => {
            status = lxb_url_log_append(
                parser,
                p,
                LXB_URL_ERROR_TYPE_MISSING_SCHEME_NON_RELATIVE_URL,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                if buf != orig_data {
                    (*parser).buffer = buf as *mut lxb_char_t;
                }
                return status;
            }
            if buf != orig_data {
                (*parser).buffer = buf as *mut lxb_char_t;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
    };
}
unsafe extern "C" fn lxb_url_path_fast_path(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut p: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut bqs: bool,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut count: size_t = 0;
    let mut x: lxb_char_t = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut last: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    begin = p;
    last = p;
    count = (*url).path.length;
    loop {
        if !(p < end) {
            current_block = 9007357115414505193;
            break;
        }
        c = *p;
        x = lxb_url_path_map[c as usize];
        if php_zend_type_core::value_is_nonzero(x as ::core::ffi::c_int) {
            if c as ::core::ffi::c_int == '/' as i32 {
                count = count.wrapping_add(1 as size_t);
                last = p.offset(1 as ::core::ffi::c_int as isize);
            } else if c as ::core::ffi::c_int == '%' as i32 {
                if (end.offset_from(p) as ::core::ffi::c_long) < 3 as ::core::ffi::c_long
                    || lexbor_str_res_map_hex[*p.offset(1 as ::core::ffi::c_int as isize)
                        as usize] as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                    || lexbor_str_res_map_hex[*p.offset(2 as ::core::ffi::c_int as isize)
                        as usize] as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                {
                    current_block = 4145359221418185018;
                    break;
                }
                if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '2' as i32
                    && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 'e' as i32
                        || *p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == 'E' as i32)
                    && (p == begin
                        || *p.offset(-(1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == '/' as i32
                        || *p.offset(-(1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == '\\' as i32
                            && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int))
                {
                    (*url).path.length = count;
                    status = lxb_url_path_try_dot(
                        parser,
                        url,
                        &raw mut begin,
                        &raw mut last,
                        &raw mut p,
                        end,
                        bqs,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                    count = (*url).path.length;
                } else {
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                }
            } else {
                if (c as ::core::ffi::c_int == '?' as i32
                    || c as ::core::ffi::c_int == '#' as i32)
                    && php_zend_type_core::value_is_nonzero(bqs as ::core::ffi::c_int)
                {
                    current_block = 9007357115414505193;
                    break;
                }
                if c as ::core::ffi::c_int == '\\' as i32
                    && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
                {
                    count = count.wrapping_add(1 as size_t);
                    status = lxb_url_log_append(
                        parser,
                        p,
                        LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                    status = lxb_url_path_append(
                        url,
                        begin,
                        p.offset_from(begin) as ::core::ffi::c_long as size_t,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                    begin = p.offset(1 as ::core::ffi::c_int as isize);
                    last = p.offset(1 as ::core::ffi::c_int as isize);
                } else {
                    if !(c as ::core::ffi::c_int == '.' as i32) {
                        current_block = 4145359221418185018;
                        break;
                    }
                    if p == begin
                        || *p.offset(-(1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == '/' as i32
                        || *p.offset(-(1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == '\\' as i32
                            && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
                    {
                        (*url).path.length = count;
                        status = lxb_url_path_try_dot(
                            parser,
                            url,
                            &raw mut begin,
                            &raw mut last,
                            &raw mut p,
                            end,
                            bqs,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                        count = (*url).path.length;
                    }
                }
            }
        }
        p = p.offset(1);
    }
    match current_block {
        4145359221418185018 => {
            (*url).path.length = count;
            if last > begin {
                status = lxb_url_path_append(
                    url,
                    begin,
                    last.offset(-(1 as ::core::ffi::c_int as isize)).offset_from(begin)
                        as ::core::ffi::c_long as size_t,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
            return lxb_url_path_slow_path(parser, url, last, end, bqs);
        }
        _ => {
            status = lxb_url_path_append(
                url,
                begin,
                p.offset_from(begin) as ::core::ffi::c_long as size_t,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return ::core::ptr::null::<lxb_char_t>();
            }
            (*url).path.length = count.wrapping_add(1 as size_t);
            return p;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_path_slow_path(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut bqs: bool,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut len: size_t = 0;
    let mut count: size_t = 0;
    let mut c: lxb_char_t = 0;
    let mut last: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut sbuf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut sbuf_begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut tmp: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut sbuf_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut sbuffer: [lxb_char_t; 1024] = [0; 1024];
    p = data;
    sbuf = &raw mut sbuffer as *mut lxb_char_t;
    sbuf_begin = &raw mut sbuffer as *mut lxb_char_t;
    sbuf_end = (&raw mut sbuffer as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 1024]>() as usize as isize);
    c = '\0' as i32 as lxb_char_t;
    if php_zend_type_core::value_is_nonzero((*url).path.str_0.length) {
        str = &raw mut (*url).path.str_0;
        if sbuf.offset((*str).length.wrapping_add(2 as size_t) as isize)
            > sbuf_end as *mut lxb_char_t
        {
            len = (*str)
                .length
                .wrapping_add(::core::mem::size_of::<[lxb_char_t; 1024]>() as size_t);
            sbuf_begin = lexbor_malloc(len) as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(sbuf_begin.is_null()) {
                return ::core::ptr::null::<lxb_char_t>();
            }
            sbuf = sbuf_begin;
            sbuf_end = sbuf.offset(len as isize);
        }
        memcpy(
            sbuf as *mut ::core::ffi::c_void,
            (*str).data as *const ::core::ffi::c_void,
            (*str).length,
        );
        sbuf = sbuf.offset((*str).length as isize);
        (*str).length = 0 as size_t;
    }
    let fresh8 = sbuf;
    sbuf = sbuf.offset(1);
    *fresh8 = '/' as i32 as lxb_char_t;
    last = sbuf;
    count = (*url).path.length;
    loop {
        if !(p < end) {
            current_block = 17809788131590720680;
            break;
        }
        c = *p;
        if c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
            tmp = p;
            cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
            if !lxb_url_is_url_codepoint(cp) {
                status = lxb_url_log_append(
                    parser,
                    tmp,
                    LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    current_block = 11793203419515964144;
                    break;
                }
            }
            len = (p.offset_from(tmp) as ::core::ffi::c_long * 3 as ::core::ffi::c_long)
                as size_t;
            if sbuf.offset(len as isize).offset(1 as ::core::ffi::c_int as isize)
                >= sbuf_end as *mut lxb_char_t
            {
                let mut new_len: size_t = 0;
                let mut offset: size_t = 0;
                let mut lst: size_t = 0;
                let mut tmp_0: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
                lst = last.offset_from(sbuf_begin) as ::core::ffi::c_long as size_t;
                offset = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long as size_t;
                new_len = offset << 1 as ::core::ffi::c_int;
                if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                    tmp_0 = lexbor_malloc(new_len) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent(tmp_0.is_null()) {
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                    memcpy(
                        tmp_0 as *mut ::core::ffi::c_void,
                        sbuf_begin as *const ::core::ffi::c_void,
                        offset,
                    );
                } else {
                    tmp_0 = lexbor_realloc(
                        sbuf_begin as *mut ::core::ffi::c_void,
                        new_len,
                    ) as *mut lxb_char_t;
                    if php_zend_type_core::ptr_is_absent(tmp_0.is_null()) {
                        lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                        return ::core::ptr::null::<lxb_char_t>();
                    }
                }
                sbuf = tmp_0.offset(offset as isize);
                last = tmp_0.offset(lst as isize);
                sbuf_begin = tmp_0;
                sbuf_end = tmp_0.offset(new_len as isize);
            }
            while tmp < p {
                let fresh9 = tmp;
                tmp = tmp.offset(1);
                c = *fresh9;
                let fresh10 = sbuf;
                sbuf = sbuf.offset(1);
                *fresh10 = '%' as i32 as lxb_char_t;
                let fresh11 = sbuf;
                sbuf = sbuf.offset(1);
                *fresh11 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                    .offset(0 as ::core::ffi::c_int as isize) as lxb_char_t;
                let fresh12 = sbuf;
                sbuf = sbuf.offset(1);
                *fresh12 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                    .offset(1 as ::core::ffi::c_int as isize) as lxb_char_t;
            }
        } else {
            if c as ::core::ffi::c_int == '/' as i32 {
                let fresh13 = sbuf;
                sbuf = sbuf.offset(1);
                *fresh13 = '/' as i32 as lxb_char_t;
                if sbuf >= sbuf_end as *mut lxb_char_t {
                    let mut new_len_0: size_t = 0;
                    let mut offset_0: size_t = 0;
                    let mut lst_0: size_t = 0;
                    let mut tmp_1: *mut lxb_char_t = ::core::ptr::null_mut::<
                        lxb_char_t,
                    >();
                    lst_0 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                        as size_t;
                    offset_0 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                        as size_t;
                    new_len_0 = offset_0 << 1 as ::core::ffi::c_int;
                    if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                        tmp_1 = lexbor_malloc(new_len_0) as *mut lxb_char_t;
                        if php_zend_type_core::ptr_is_absent(tmp_1.is_null()) {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                        memcpy(
                            tmp_1 as *mut ::core::ffi::c_void,
                            sbuf_begin as *const ::core::ffi::c_void,
                            offset_0,
                        );
                    } else {
                        tmp_1 = lexbor_realloc(
                            sbuf_begin as *mut ::core::ffi::c_void,
                            new_len_0,
                        ) as *mut lxb_char_t;
                        if php_zend_type_core::ptr_is_absent(tmp_1.is_null()) {
                            lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    sbuf = tmp_1.offset(offset_0 as isize);
                    last = tmp_1.offset(lst_0 as isize);
                    sbuf_begin = tmp_1;
                    sbuf_end = tmp_1.offset(new_len_0 as isize);
                }
                lxb_url_path_fix_windows_drive(url, last, sbuf, count);
                count = count.wrapping_add(1 as size_t);
                last = sbuf;
            } else if c as ::core::ffi::c_int == '\\' as i32
                && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
            {
                status = lxb_url_log_append(
                    parser,
                    p,
                    LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    current_block = 11793203419515964144;
                    break;
                }
                let fresh14 = sbuf;
                sbuf = sbuf.offset(1);
                *fresh14 = '/' as i32 as lxb_char_t;
                if sbuf >= sbuf_end as *mut lxb_char_t {
                    let mut new_len_1: size_t = 0;
                    let mut offset_1: size_t = 0;
                    let mut lst_1: size_t = 0;
                    let mut tmp_2: *mut lxb_char_t = ::core::ptr::null_mut::<
                        lxb_char_t,
                    >();
                    lst_1 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                        as size_t;
                    offset_1 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                        as size_t;
                    new_len_1 = offset_1 << 1 as ::core::ffi::c_int;
                    if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                        tmp_2 = lexbor_malloc(new_len_1) as *mut lxb_char_t;
                        if php_zend_type_core::ptr_is_absent(tmp_2.is_null()) {
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                        memcpy(
                            tmp_2 as *mut ::core::ffi::c_void,
                            sbuf_begin as *const ::core::ffi::c_void,
                            offset_1,
                        );
                    } else {
                        tmp_2 = lexbor_realloc(
                            sbuf_begin as *mut ::core::ffi::c_void,
                            new_len_1,
                        ) as *mut lxb_char_t;
                        if php_zend_type_core::ptr_is_absent(tmp_2.is_null()) {
                            lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                            return ::core::ptr::null::<lxb_char_t>();
                        }
                    }
                    sbuf = tmp_2.offset(offset_1 as isize);
                    last = tmp_2.offset(lst_1 as isize);
                    sbuf_begin = tmp_2;
                    sbuf_end = tmp_2.offset(new_len_1 as isize);
                }
                lxb_url_path_fix_windows_drive(url, last, sbuf, count);
                count = count.wrapping_add(1 as size_t);
                last = sbuf;
            } else {
                if (c as ::core::ffi::c_int == '?' as i32
                    || c as ::core::ffi::c_int == '#' as i32)
                    && php_zend_type_core::value_is_nonzero(bqs as ::core::ffi::c_int)
                {
                    current_block = 17809788131590720680;
                    break;
                }
                if php_zend_type_core::flags_any_set(lxb_url_map[c as usize] as ::core::ffi::c_int, LXB_URL_MAP_PATH as ::core::ffi::c_int)
                {
                    if sbuf.offset(4 as ::core::ffi::c_int as isize)
                        >= sbuf_end as *mut lxb_char_t
                    {
                        let mut new_len_2: size_t = 0;
                        let mut offset_2: size_t = 0;
                        let mut lst_2: size_t = 0;
                        let mut tmp_3: *mut lxb_char_t = ::core::ptr::null_mut::<
                            lxb_char_t,
                        >();
                        lst_2 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        offset_2 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        new_len_2 = offset_2 << 1 as ::core::ffi::c_int;
                        if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                            tmp_3 = lexbor_malloc(new_len_2) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_3.is_null()) {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                            memcpy(
                                tmp_3 as *mut ::core::ffi::c_void,
                                sbuf_begin as *const ::core::ffi::c_void,
                                offset_2,
                            );
                        } else {
                            tmp_3 = lexbor_realloc(
                                sbuf_begin as *mut ::core::ffi::c_void,
                                new_len_2,
                            ) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_3.is_null()) {
                                lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        sbuf = tmp_3.offset(offset_2 as isize);
                        last = tmp_3.offset(lst_2 as isize);
                        sbuf_begin = tmp_3;
                        sbuf_end = tmp_3.offset(new_len_2 as isize);
                    }
                    let fresh15 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh15 = '%' as i32 as lxb_char_t;
                    let fresh16 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh16 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                        .offset(0 as ::core::ffi::c_int as isize) as lxb_char_t;
                    let fresh17 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh17 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                        .offset(1 as ::core::ffi::c_int as isize) as lxb_char_t;
                    status = lxb_url_log_append(
                        parser,
                        p,
                        LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        current_block = 11793203419515964144;
                        break;
                    }
                } else if c as ::core::ffi::c_int == '.' as i32 {
                    if last == sbuf {
                        tmp = lxb_url_path_dot_count(
                            parser,
                            url,
                            p,
                            end,
                            sbuf_begin,
                            &raw mut sbuf,
                            &raw mut last,
                            &raw mut count,
                            bqs,
                        );
                        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                            current_block = 11793203419515964144;
                            break;
                        }
                        if tmp != p {
                            if tmp < end && *tmp as ::core::ffi::c_int != '?' as i32
                                && *tmp as ::core::ffi::c_int != '#' as i32
                            {
                                tmp = tmp.offset(1 as ::core::ffi::c_int as isize);
                            }
                            p = tmp;
                            continue;
                        }
                    }
                    let fresh18 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh18 = '.' as i32 as lxb_char_t;
                    if sbuf >= sbuf_end as *mut lxb_char_t {
                        let mut new_len_3: size_t = 0;
                        let mut offset_3: size_t = 0;
                        let mut lst_3: size_t = 0;
                        let mut tmp_4: *mut lxb_char_t = ::core::ptr::null_mut::<
                            lxb_char_t,
                        >();
                        lst_3 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        offset_3 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        new_len_3 = offset_3 << 1 as ::core::ffi::c_int;
                        if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                            tmp_4 = lexbor_malloc(new_len_3) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_4.is_null()) {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                            memcpy(
                                tmp_4 as *mut ::core::ffi::c_void,
                                sbuf_begin as *const ::core::ffi::c_void,
                                offset_3,
                            );
                        } else {
                            tmp_4 = lexbor_realloc(
                                sbuf_begin as *mut ::core::ffi::c_void,
                                new_len_3,
                            ) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_4.is_null()) {
                                lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        sbuf = tmp_4.offset(offset_3 as isize);
                        last = tmp_4.offset(lst_3 as isize);
                        sbuf_begin = tmp_4;
                        sbuf_end = tmp_4.offset(new_len_3 as isize);
                    }
                } else if c as ::core::ffi::c_int == '%' as i32 {
                    if (end.offset_from(p) as ::core::ffi::c_long)
                        < 3 as ::core::ffi::c_long
                        || lexbor_str_res_map_hex[*p
                            .offset(1 as ::core::ffi::c_int as isize) as usize]
                            as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                        || lexbor_str_res_map_hex[*p
                            .offset(2 as ::core::ffi::c_int as isize) as usize]
                            as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                    {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            current_block = 11793203419515964144;
                            break;
                        }
                    } else if *p.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '2' as i32
                        && (*p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == 'e' as i32
                            || *p.offset(2 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == 'E' as i32) && last == sbuf
                    {
                        tmp = lxb_url_path_dot_count(
                            parser,
                            url,
                            p,
                            end,
                            sbuf_begin,
                            &raw mut sbuf,
                            &raw mut last,
                            &raw mut count,
                            bqs,
                        );
                        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                            current_block = 11793203419515964144;
                            break;
                        }
                        if tmp != p {
                            if tmp < end && *tmp as ::core::ffi::c_int != '?' as i32
                                && *tmp as ::core::ffi::c_int != '#' as i32
                            {
                                tmp = tmp.offset(1 as ::core::ffi::c_int as isize);
                            }
                            p = tmp;
                            continue;
                        }
                    }
                    let fresh19 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh19 = '%' as i32 as lxb_char_t;
                    if sbuf >= sbuf_end as *mut lxb_char_t {
                        let mut new_len_4: size_t = 0;
                        let mut offset_4: size_t = 0;
                        let mut lst_4: size_t = 0;
                        let mut tmp_5: *mut lxb_char_t = ::core::ptr::null_mut::<
                            lxb_char_t,
                        >();
                        lst_4 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        offset_4 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        new_len_4 = offset_4 << 1 as ::core::ffi::c_int;
                        if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                            tmp_5 = lexbor_malloc(new_len_4) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_5.is_null()) {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                            memcpy(
                                tmp_5 as *mut ::core::ffi::c_void,
                                sbuf_begin as *const ::core::ffi::c_void,
                                offset_4,
                            );
                        } else {
                            tmp_5 = lexbor_realloc(
                                sbuf_begin as *mut ::core::ffi::c_void,
                                new_len_4,
                            ) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_5.is_null()) {
                                lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        sbuf = tmp_5.offset(offset_4 as isize);
                        last = tmp_5.offset(lst_4 as isize);
                        sbuf_begin = tmp_5;
                        sbuf_end = tmp_5.offset(new_len_4 as isize);
                    }
                } else {
                    if lxb_url_codepoint_alphanumeric[c as usize] as ::core::ffi::c_int
                        == 0xff as ::core::ffi::c_int
                    {
                        status = lxb_url_log_append(
                            parser,
                            p,
                            LXB_URL_ERROR_TYPE_INVALID_URL_UNIT,
                        );
                        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                        {
                            current_block = 11793203419515964144;
                            break;
                        }
                    }
                    let fresh20 = sbuf;
                    sbuf = sbuf.offset(1);
                    *fresh20 = c;
                    if sbuf >= sbuf_end as *mut lxb_char_t {
                        let mut new_len_5: size_t = 0;
                        let mut offset_5: size_t = 0;
                        let mut lst_5: size_t = 0;
                        let mut tmp_6: *mut lxb_char_t = ::core::ptr::null_mut::<
                            lxb_char_t,
                        >();
                        lst_5 = last.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        offset_5 = sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long
                            as size_t;
                        new_len_5 = offset_5 << 1 as ::core::ffi::c_int;
                        if sbuf_begin == &raw mut sbuffer as *mut lxb_char_t {
                            tmp_6 = lexbor_malloc(new_len_5) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_6.is_null()) {
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                            memcpy(
                                tmp_6 as *mut ::core::ffi::c_void,
                                sbuf_begin as *const ::core::ffi::c_void,
                                offset_5,
                            );
                        } else {
                            tmp_6 = lexbor_realloc(
                                sbuf_begin as *mut ::core::ffi::c_void,
                                new_len_5,
                            ) as *mut lxb_char_t;
                            if php_zend_type_core::ptr_is_absent(tmp_6.is_null()) {
                                lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                                return ::core::ptr::null::<lxb_char_t>();
                            }
                        }
                        sbuf = tmp_6.offset(offset_5 as isize);
                        last = tmp_6.offset(lst_5 as isize);
                        sbuf_begin = tmp_6;
                        sbuf_end = tmp_6.offset(new_len_5 as isize);
                    }
                }
            }
            p = p.offset(1 as ::core::ffi::c_int as isize);
        }
    }
    match current_block {
        17809788131590720680 => {
            lxb_url_path_fix_windows_drive(url, last, sbuf, count);
            (*url).path.length = count.wrapping_add(1 as size_t);
            status = lxb_url_path_append_wo_slash(
                url,
                sbuf_begin,
                sbuf.offset_from(sbuf_begin) as ::core::ffi::c_long as size_t,
            );
            if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                if sbuf_begin != &raw mut sbuffer as *mut lxb_char_t {
                    lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
                }
                return p;
            }
        }
        _ => {}
    }
    if sbuf_begin != &raw mut sbuffer as *mut lxb_char_t {
        lexbor_free(sbuf_begin as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null::<lxb_char_t>();
}
unsafe extern "C" fn lxb_url_path_try_dot(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut begin: *mut *const lxb_char_t,
    mut last: *mut *const lxb_char_t,
    mut start: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut bqs: bool,
) -> lxb_status_t {
    let mut count: ::core::ffi::c_uint = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = *start;
    count = 0 as ::core::ffi::c_uint;
    while p < end {
        c = *p;
        if c as ::core::ffi::c_int == '/' as i32
            || c as ::core::ffi::c_int == '\\' as i32
                && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
            || (c as ::core::ffi::c_int == '?' as i32
                || c as ::core::ffi::c_int == '#' as i32)
                && php_zend_type_core::value_is_nonzero(bqs as ::core::ffi::c_int)
        {
            break;
        }
        if c as ::core::ffi::c_int == '.' as i32 {
            count = count.wrapping_add(1 as ::core::ffi::c_uint);
        } else if c as ::core::ffi::c_int == '%' as i32 {
            if p.offset(3 as ::core::ffi::c_int as isize) <= end
                && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '2' as i32
                && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 'e' as i32
                    || *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 'E' as i32)
            {
                count = count.wrapping_add(1 as ::core::ffi::c_uint);
            } else {
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
            }
            p = p.offset(2 as ::core::ffi::c_int as isize);
        } else {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
        }
        p = p.offset(1);
    }
    if count == 0 as ::core::ffi::c_uint || count > 2 as ::core::ffi::c_uint {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *start > *begin {
        status = lxb_url_path_append(
            url,
            *begin,
            ((*start).offset_from(*begin) as ::core::ffi::c_long
                - 1 as ::core::ffi::c_long) as size_t,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if count == 2 as ::core::ffi::c_uint {
        lxb_url_path_shorten(url);
    }
    if p >= end {
        *start = end.offset(-(1 as ::core::ffi::c_int as isize));
        *begin = end;
        *last = end;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *p as ::core::ffi::c_int == '?' as i32 || *p as ::core::ffi::c_int == '#' as i32 {
        *start = p.offset(-(1 as ::core::ffi::c_int as isize));
        *begin = p;
        *last = p;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *p as ::core::ffi::c_int == '\\' as i32 {
        status = lxb_url_log_append(
            parser,
            p,
            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    *start = p;
    *begin = p.offset(1 as ::core::ffi::c_int as isize);
    *last = *begin;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_path_dot_count(
    mut parser: *mut lxb_url_parser_t,
    mut url: *mut lxb_url_t,
    mut p: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut sbuf_begin: *const lxb_char_t,
    mut sbuf: *mut *mut lxb_char_t,
    mut last: *mut *mut lxb_char_t,
    mut path_count: *mut size_t,
    mut bqs: bool,
) -> *const lxb_char_t {
    let mut count: ::core::ffi::c_uint = 0;
    let mut c: lxb_char_t = 0;
    let mut last_p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    count = 0 as ::core::ffi::c_uint;
    begin = p;
    while p < end {
        c = *p;
        if c as ::core::ffi::c_int == '/' as i32
            || c as ::core::ffi::c_int == '\\' as i32
                && php_zend_type_core::value_is_nonzero(lxb_url_is_special(url) as ::core::ffi::c_int)
            || (c as ::core::ffi::c_int == '?' as i32
                || c as ::core::ffi::c_int == '#' as i32)
                && php_zend_type_core::value_is_nonzero(bqs as ::core::ffi::c_int)
        {
            break;
        }
        if c as ::core::ffi::c_int == '.' as i32 {
            count = count.wrapping_add(1 as ::core::ffi::c_uint);
        } else if c as ::core::ffi::c_int == '%' as i32 {
            if p.offset(3 as ::core::ffi::c_int as isize) <= end
                && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '2' as i32
                && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 'e' as i32
                    || *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 'E' as i32)
            {
                count = count.wrapping_add(1 as ::core::ffi::c_uint);
            } else {
                return begin
            }
            p = p.offset(2 as ::core::ffi::c_int as isize);
        } else {
            return begin
        }
        p = p.offset(1);
    }
    if count == 0 as ::core::ffi::c_uint || count > 2 as ::core::ffi::c_uint {
        return begin;
    }
    if p < end && *p as ::core::ffi::c_int == '\\' as i32 {
        status = lxb_url_log_append(
            parser,
            p,
            LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return ::core::ptr::null::<lxb_char_t>();
        }
    }
    if (*url).scheme.type_0 as ::core::ffi::c_uint
        == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
        && *path_count == 1 as size_t
        && lxb_url_normalized_windows_drive_letter(
            sbuf_begin.offset(1 as ::core::ffi::c_int as isize),
            (*last).offset(-(1 as ::core::ffi::c_int as isize)),
        ) as ::core::ffi::c_int != 0
    {
        return p;
    }
    if count == 2 as ::core::ffi::c_uint {
        if *path_count > 0 as size_t {
            *path_count = (*path_count).wrapping_sub(1 as size_t);
            last_p = (*last).offset(-(1 as ::core::ffi::c_int as isize));
            while last_p > sbuf_begin as *mut lxb_char_t {
                last_p = last_p.offset(-(1 as ::core::ffi::c_int as isize));
                if !(*last_p as ::core::ffi::c_int == '/' as i32) {
                    continue;
                }
                *sbuf = last_p.offset(1 as ::core::ffi::c_int as isize);
                break;
            }
            *last = *sbuf;
        }
    }
    return p;
}
unsafe extern "C" fn lxb_url_path_fix_windows_drive(
    mut url: *mut lxb_url_t,
    mut sbuf: *mut lxb_char_t,
    mut last: *const lxb_char_t,
    mut count: size_t,
) {
    if (*url).scheme.type_0 as ::core::ffi::c_uint
        == LXB_URL_SCHEMEL_TYPE_FILE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_zero(count)
        && (last.offset_from(sbuf) as ::core::ffi::c_long == 3 as ::core::ffi::c_long
            && *last.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                == '/' as i32
            || last.offset_from(sbuf) as ::core::ffi::c_long == 2 as ::core::ffi::c_long)
        && php_zend_type_core::value_is_nonzero(lxb_url_windows_drive_letter(sbuf, last) as ::core::ffi::c_int)
    {
        *sbuf.offset(1 as ::core::ffi::c_int as isize) = ':' as i32 as lxb_char_t;
    }
}
unsafe extern "C" fn lxb_url_leading_trailing(
    mut parser: *mut lxb_url_parser_t,
    mut data: *mut *const lxb_char_t,
    mut length: *mut size_t,
) -> lxb_status_t {
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut tmp: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = *data;
    end = p.offset(*length as isize);
    while p < end {
        c = *p;
        if c as ::core::ffi::c_int > 0x1f as ::core::ffi::c_int
            && (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
            && c as ::core::ffi::c_int != 0x20 as ::core::ffi::c_int
        {
            break;
        }
        if c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
            tmp = p;
            cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
            if !(cp > 0x1f as lxb_codepoint_t
                && cp
                    != LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                        as lxb_codepoint_t)
            {
                continue;
            }
            p = tmp;
            break;
        } else {
            p = p.offset(1 as ::core::ffi::c_int as isize);
        }
    }
    if p != *data {
        status = lxb_url_log_append(parser, *data, LXB_URL_ERROR_TYPE_INVALID_URL_UNIT);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    while end > p {
        tmp = end;
        cp = lxb_encoding_decode_valid_utf_8_single_reverse(&raw mut end, p);
        if !(cp > 0x1f as lxb_codepoint_t && cp != 0x20 as lxb_codepoint_t
            && cp != LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t)
        {
            continue;
        }
        end = tmp;
        break;
    }
    if end != (*data).offset(*length as isize) {
        status = lxb_url_log_append(parser, end, LXB_URL_ERROR_TYPE_INVALID_URL_UNIT);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    *data = p;
    *length = end.offset_from(p) as ::core::ffi::c_long as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_remove_tab_newline(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut length: *mut size_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut len: size_t = 0;
    let mut c: lxb_char_t = 0;
    let mut buf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut p_buf: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = data;
    end = data.offset(*length as isize);
    p = lexbor_swar_seek3(
        p,
        end,
        '\n' as i32 as lxb_char_t,
        '\r' as i32 as lxb_char_t,
        '\t' as i32 as lxb_char_t,
    );
    loop {
        if !(p < end) {
            current_block = 7351195479953500246;
            break;
        }
        c = *p;
        if c as ::core::ffi::c_int == '\n' as i32
            || c as ::core::ffi::c_int == '\r' as i32
            || c as ::core::ffi::c_int == '\t' as i32
        {
            current_block = 13009184401400939758;
            break;
        }
        p = p.offset(1 as ::core::ffi::c_int as isize);
    }
    match current_block {
        7351195479953500246 => return data,
        _ => {
            status = lxb_url_log_append(parser, p, LXB_URL_ERROR_TYPE_INVALID_URL_UNIT);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return ::core::ptr::null::<lxb_char_t>();
            }
            buf = lexbor_malloc((*length).wrapping_add(1 as size_t)) as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                return ::core::ptr::null::<lxb_char_t>();
            }
            p_buf = buf;
            len = p.offset_from(data) as ::core::ffi::c_long as size_t;
            p_buf = p_buf.offset(len as isize);
            memcpy(
                buf as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                len,
            );
            p = p.offset(1 as ::core::ffi::c_int as isize);
            while p < end {
                c = *p;
                if c as ::core::ffi::c_int == '\n' as i32
                    || c as ::core::ffi::c_int == '\r' as i32
                    || c as ::core::ffi::c_int == '\t' as i32
                {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                } else {
                    let fresh30 = p_buf;
                    p_buf = p_buf.offset(1);
                    *fresh30 = c;
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                }
            }
            *length = p_buf.offset_from(buf) as ::core::ffi::c_long as size_t;
            *buf.offset(*length as isize) = '\0' as i32 as lxb_char_t;
            return buf;
        }
    };
}
unsafe extern "C" fn lxb_url_scheme_find(
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_url_scheme_data_t {
    let mut schm: *const lxb_url_scheme_data_t = ::core::ptr::null::<
        lxb_url_scheme_data_t,
    >();
    let mut i: size_t = (LXB_URL_SCHEMEL_TYPE__UNKNOWN as ::core::ffi::c_int
        + 1 as ::core::ffi::c_int) as size_t;
    while i < lxb_url_scheme_length {
        schm = (&raw const lxb_url_scheme_res as *const lxb_url_scheme_data_t)
            .offset(i as isize) as *const lxb_url_scheme_data_t;
        if (*schm).name.length == length {
            if lexbor_str_data_ncasecmp((*schm).name.data, data, length) {
                return schm;
            }
        }
        i = i.wrapping_add(1);
    }
    return (&raw const lxb_url_scheme_res as *const lxb_url_scheme_data_t)
        .offset(LXB_URL_SCHEMEL_TYPE__UNKNOWN as ::core::ffi::c_int as isize)
        as *const lxb_url_scheme_data_t;
}
unsafe extern "C" fn lxb_url_percent_encode_after_encoding(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut encoding: *const lxb_encoding_data_t,
    mut enmap: lxb_url_map_type_t,
    mut space_as_plus: bool,
) -> lxb_status_t {
    let mut len: int8_t = 0;
    let mut length: size_t = 0;
    let mut size: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut pb: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut encode: lxb_encoding_encode_t = lxb_encoding_encode_t {
        encoding_data: ::core::ptr::null::<lxb_encoding_data_t>(),
        buffer_out: ::core::ptr::null_mut::<lxb_char_t>(),
        buffer_length: 0,
        buffer_used: 0,
        replace_to: ::core::ptr::null::<lxb_char_t>(),
        replace_len: 0,
        state: 0,
    };
    let mut c: lxb_char_t = 0;
    let mut buffer: [lxb_char_t; 128] = [0; 128];
    let mut percent: [lxb_char_t; 3] = [0; 3];
    let mut buf: *mut lxb_char_t = &raw mut buffer as *mut lxb_char_t;
    let mut buf_end: *const lxb_char_t = buf
        .offset(::core::mem::size_of::<[lxb_char_t; 128]>() as usize as isize);
    if lxb_url_output_encoding((*encoding).encoding) as ::core::ffi::c_uint
        == LXB_ENCODING_UTF_8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_url_percent_encode_after_utf_8(
            data,
            end,
            str,
            mraw,
            enmap,
            space_as_plus,
        );
    }
    lxb_url_encoding_init(encoding, &raw mut encode);
    p = data;
    length = end.offset_from(p) as ::core::ffi::c_long as size_t;
    while p < end {
        let fresh7 = p;
        p = p.offset(1);
        if lxb_url_map[*fresh7 as usize] as ::core::ffi::c_uint
            & enmap as ::core::ffi::c_uint != 0
        {
            length = length.wrapping_add(2 as size_t);
        }
    }
    status = lxb_url_str_init(str, mraw, length.wrapping_add(1 as size_t));
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    p = data;
    percent[0 as ::core::ffi::c_int as usize] = '%' as i32 as lxb_char_t;
    loop {
        if p < end {
            cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
            if cp
                > LXB_ENCODING_DECODE_MAX_CODEPOINT as ::core::ffi::c_int
                    as lxb_codepoint_t
            {
                continue;
            }
            len = (*encoding)
                .encode_single
                .expect(
                    "non-null function pointer",
                )(&raw mut encode, &raw mut buf, buf_end, cp);
            if (len as ::core::ffi::c_int) < LXB_ENCODING_ENCODE_OK as ::core::ffi::c_int
            {
                size = lexbor_conv_int64_to_data(
                    cp as int64_t,
                    &raw mut buffer as *mut lxb_char_t,
                    ::core::mem::size_of::<[lxb_char_t; 128]>() as size_t,
                );
                if lexbor_str_append(str, mraw, esc_str.data, esc_str.length).is_null() {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                if lexbor_str_append(str, mraw, &raw mut buffer as *mut lxb_char_t, size)
                    .is_null()
                {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                percent[1 as ::core::ffi::c_int as usize] = '3' as i32 as lxb_char_t;
                percent[2 as ::core::ffi::c_int as usize] = 'B' as i32 as lxb_char_t;
                if lexbor_str_append(
                        str,
                        mraw,
                        &raw mut percent as *mut lxb_char_t,
                        3 as size_t,
                    )
                    .is_null()
                {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
                continue;
            }
        } else {
            if !((*encoding).encoding as ::core::ffi::c_uint
                == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                break;
            }
            len = lxb_encoding_encode_iso_2022_jp_eof_single(
                &raw mut encode,
                &raw mut buf,
                buf_end,
            );
            if !(php_zend_type_core::value_is_nonzero(len as ::core::ffi::c_int)) {
                break;
            }
        }
        pb = &raw mut buffer as *mut lxb_char_t;
        while pb < buf as *const lxb_char_t {
            c = *pb;
            if php_zend_type_core::value_is_nonzero(space_as_plus as ::core::ffi::c_int)
                && c as ::core::ffi::c_int == ' ' as i32
            {
                pb = pb.offset(1 as ::core::ffi::c_int as isize);
                if lexbor_str_append_one(str, mraw, '+' as i32 as lxb_char_t).is_null() {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            } else if lxb_url_map[c as usize] as ::core::ffi::c_uint
                & enmap as ::core::ffi::c_uint != 0
            {
                percent[1 as ::core::ffi::c_int as usize] = *lexbor_str_res_char_to_two_hex_value[c
                        as usize]
                    .offset(0 as ::core::ffi::c_int as isize) as lxb_char_t;
                percent[2 as ::core::ffi::c_int as usize] = *lexbor_str_res_char_to_two_hex_value[c
                        as usize]
                    .offset(1 as ::core::ffi::c_int as isize) as lxb_char_t;
                if lexbor_str_append(
                        str,
                        mraw,
                        &raw mut percent as *mut lxb_char_t,
                        3 as size_t,
                    )
                    .is_null()
                {
                    return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                        as lxb_status_t;
                }
            } else if lexbor_str_append_one(str, mraw, c).is_null() {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t
            }
            pb = pb.offset(1);
        }
        buf = &raw mut buffer as *mut lxb_char_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_percent_encode_after_utf_8(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut enmap: lxb_url_map_type_t,
    mut space_as_plus: bool,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut c: lxb_char_t = 0;
    let mut pd: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    p = data;
    length = end.offset_from(p) as ::core::ffi::c_long as size_t;
    while p < end {
        let fresh1 = p;
        p = p.offset(1);
        if lxb_url_map[*fresh1 as usize] as ::core::ffi::c_uint
            & enmap as ::core::ffi::c_uint != 0
        {
            length = length.wrapping_add(2 as size_t);
        }
    }
    status = lxb_url_str_init(str, mraw, length.wrapping_add(1 as size_t));
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    p = data;
    pd = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    while p < end {
        c = *p;
        if php_zend_type_core::value_is_nonzero(space_as_plus as ::core::ffi::c_int)
            && c as ::core::ffi::c_int == ' ' as i32
        {
            let fresh2 = pd;
            pd = pd.offset(1);
            *fresh2 = '+' as i32 as lxb_char_t;
        } else if lxb_url_map[c as usize] as ::core::ffi::c_uint
            & enmap as ::core::ffi::c_uint != 0
        {
            let fresh3 = pd;
            pd = pd.offset(1);
            *fresh3 = '%' as i32 as lxb_char_t;
            let fresh4 = pd;
            pd = pd.offset(1);
            *fresh4 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                .offset(0 as ::core::ffi::c_int as isize) as lxb_char_t;
            let fresh5 = pd;
            pd = pd.offset(1);
            *fresh5 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                .offset(1 as ::core::ffi::c_int as isize) as lxb_char_t;
        } else {
            let fresh6 = pd;
            pd = pd.offset(1);
            *fresh6 = c;
        }
        p = p.offset(1 as ::core::ffi::c_int as isize);
    }
    *pd = '\0' as i32 as lxb_char_t;
    (*str).length = (*str)
        .length
        .wrapping_add(
            pd.offset_from((*str).data.offset((*str).length as isize) as *mut lxb_char_t)
                as ::core::ffi::c_long as size_t,
        );
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_host_parse(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut host: *mut lxb_url_host_t,
    mut mraw: *mut lexbor_mraw_t,
    mut opt: lxb_url_host_opt_t,
) -> lxb_status_t {
    let mut ipv4: uint32_t = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut domain: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut context: lxb_url_idna_ctx_t = lxb_url_idna_ctx_t {
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        str_0: ::core::ptr::null_mut::<lexbor_str_t>(),
    };
    if data < end && *data as ::core::ffi::c_int == '[' as i32 {
        if *end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            != ']' as i32
        {
            status = lxb_url_log_append(
                parser,
                end.offset(-(1 as ::core::ffi::c_int) as isize) as *const lxb_char_t,
                LXB_URL_ERROR_TYPE_IPV6_UNCLOSED,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        data = data.offset(1 as ::core::ffi::c_int as isize);
        end = end.offset(-(1 as ::core::ffi::c_int as isize));
        (*host).type_0 = LXB_URL_HOST_TYPE_IPV6;
        return lxb_url_ipv6_parse(
            parser,
            data,
            end,
            &raw mut (*host).u.ipv6 as *mut uint16_t,
        );
    }
    if opt as ::core::ffi::c_uint
        & LXB_URL_HOST_OPT_NOT_SPECIAL as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        return lxb_url_opaque_host_parse(parser, data, end, host, mraw);
    }
    domain = &raw mut (*host).u.domain;
    if opt as ::core::ffi::c_uint
        & LXB_URL_HOST_OPT_DECODE as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        status = lxb_url_percent_decode(data, end, domain, mraw, &raw mut opt);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else {
        status = lxb_url_str_init(
            domain,
            mraw,
            (end.offset_from(data) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                as size_t,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if opt as ::core::ffi::c_uint
            & LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int as ::core::ffi::c_uint != 0
        {
            (*domain).length = end.offset_from(data) as ::core::ffi::c_long as size_t;
            memcpy(
                (*domain).data as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                (*domain).length,
            );
            *(*domain).data.offset((*domain).length as isize) = '\0' as i32
                as lxb_char_t;
        } else {
            lexbor_str_append_lowercase(
                domain,
                mraw,
                data,
                end.offset_from(data) as ::core::ffi::c_long as size_t,
            );
        }
    }
    if opt as ::core::ffi::c_uint
        & LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        if php_zend_type_core::ptr_is_absent((*parser).idna.is_null()) {
            (*parser).idna = lxb_unicode_idna_create();
            status = lxb_unicode_idna_init((*parser).idna);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        context.str_0 = domain;
        context.mraw = mraw;
        status = lxb_unicode_idna_to_ascii(
            (*parser).idna,
            (*domain).data,
            (*domain).length,
            Some(
                lxb_url_host_idna_cb
                    as unsafe extern "C" fn(
                        *const lxb_char_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
            (LXB_UNICODE_IDNA_FLAG_CHECK_BIDI as ::core::ffi::c_int
                | LXB_UNICODE_IDNA_FLAG_CHECK_JOINERS as ::core::ffi::c_int)
                as lxb_unicode_idna_flag_t,
        );
        lxb_unicode_idna_clean((*parser).idna);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if php_zend_type_core::value_is_zero((*domain).length) {
        return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
    }
    p = (*domain).data;
    end = p.offset((*domain).length as isize);
    while p < end {
        let fresh21 = p;
        p = p.offset(1);
        c = *fresh21;
        if (c as ::core::ffi::c_int) < 128 as ::core::ffi::c_int
            && lxb_url_map_forbidden_domain_cp[c as usize] as ::core::ffi::c_int
                != 0xff as ::core::ffi::c_int
        {
            status = lxb_url_log_append(
                parser,
                p.offset(-(1 as ::core::ffi::c_int as isize)),
                LXB_URL_ERROR_TYPE_DOMAIN_INVALID_CODE_POINT,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    if lxb_url_is_ipv4(parser, (*domain).data, end) {
        status = lxb_url_ipv4_parse(parser, (*domain).data, end, &raw mut ipv4);
        lexbor_str_destroy(domain, mraw, false_0 != 0);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        (*host).u.ipv4 = ipv4;
        (*host).type_0 = LXB_URL_HOST_TYPE_IPV4;
        return status;
    }
    (*host).type_0 = LXB_URL_HOST_TYPE_DOMAIN;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_host_idna_cb(
    mut data: *const lxb_char_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut idna: *mut lxb_url_idna_ctx_t = ctx as *mut lxb_url_idna_ctx_t;
    if lexbor_str_size((*idna).str_0) < len.wrapping_add(1 as size_t) {
        p = lexbor_str_realloc(
            (*idna).str_0,
            (*idna).mraw,
            len.wrapping_add(1 as size_t),
        );
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    memcpy(
        (*(*idna).str_0).data as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        len,
    );
    (*(*idna).str_0).length = len;
    *(*(*idna).str_0).data.offset(len as isize) = 0 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_url_ipv4_append(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut ipv: *mut uint64_t,
    mut out_of: *mut ::core::ffi::c_int,
    mut i: ::core::ffi::c_uint,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut type_0: lxb_url_error_type_t = LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII;
    status = lxb_url_ipv4_number_parse(
        data,
        end,
        ipv.offset(i as isize) as *mut uint64_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if status == LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t {
            type_0 = LXB_URL_ERROR_TYPE_IPV4_NON_NUMERIC_PART;
            status = lxb_url_log_append(parser, data, type_0);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        } else {
            status = lxb_url_log_append(
                parser,
                data,
                LXB_URL_ERROR_TYPE_IPV4_NON_DECIMAL_PART,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    }
    if *ipv.offset(i as isize) > 255 as uint64_t {
        status = lxb_url_log_append(
            parser,
            data,
            LXB_URL_ERROR_TYPE_IPV4_OUT_OF_RANGE_PART,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if *out_of != -(1 as ::core::ffi::c_int) {
            *out_of = i as ::core::ffi::c_int;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_ipv4_parse(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut ipv4: *mut uint32_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut out_of: ::core::ffi::c_int = 0;
    let mut ip: uint32_t = 0;
    let mut parts: [uint64_t; 5] = [0; 5];
    let mut i: ::core::ffi::c_uint = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut begin: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut type_0: lxb_url_error_type_t = LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII;
    static mut st: [uint64_t; 6] = [
        0 as ::core::ffi::c_int as uint64_t,
        256 as ::core::ffi::c_int as uint64_t,
        65536 as ::core::ffi::c_int as uint64_t,
        16777216 as ::core::ffi::c_int as uint64_t,
        1u64 << 32,
        0 as ::core::ffi::c_int as uint64_t,
    ];
    if data >= end {
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    i = 0 as ::core::ffi::c_uint;
    p = data;
    begin = data;
    out_of = -(1 as ::core::ffi::c_int);
    parts[0 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    loop {
        if !(p < end) {
            current_block = 5143058163439228106;
            break;
        }
        if *p as ::core::ffi::c_int == '.' as i32 {
            if i == 4 as ::core::ffi::c_uint {
                type_0 = LXB_URL_ERROR_TYPE_IPV4_TOO_MANY_PARTS;
                current_block = 7000457834914358038;
                break;
            } else {
                i = i.wrapping_add(1);
                status = lxb_url_ipv4_append(
                    parser,
                    begin,
                    p,
                    &raw mut parts as *mut uint64_t,
                    &raw mut out_of,
                    i,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
                begin = p.offset(1 as ::core::ffi::c_int as isize);
            }
        }
        p = p.offset(1 as ::core::ffi::c_int as isize);
    }
    match current_block {
        5143058163439228106 => {
            if begin < p {
                if i == 4 as ::core::ffi::c_uint {
                    type_0 = LXB_URL_ERROR_TYPE_IPV4_TOO_MANY_PARTS;
                    current_block = 7000457834914358038;
                } else {
                    i = i.wrapping_add(1);
                    status = lxb_url_ipv4_append(
                        parser,
                        begin,
                        p,
                        &raw mut parts as *mut uint64_t,
                        &raw mut out_of,
                        i,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                    current_block = 14763689060501151050;
                }
            } else {
                if *p.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    == '.' as i32
                {
                    status = lxb_url_log_append(
                        parser,
                        begin,
                        LXB_URL_ERROR_TYPE_IPV4_EMPTY_PART,
                    );
                    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                        return status;
                    }
                }
                current_block = 14763689060501151050;
            }
            match current_block {
                7000457834914358038 => {}
                _ => {
                    if out_of != -(1 as ::core::ffi::c_int)
                        && out_of != i as ::core::ffi::c_int
                    {
                        return LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    if parts[i as usize]
                        >= st[(5 as ::core::ffi::c_uint).wrapping_sub(i) as usize]
                    {
                        return LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    let fresh22 = i;
                    i = i.wrapping_sub(1);
                    ip = parts[fresh22 as usize] as uint32_t;
                    let mut j: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
                    while j <= i {
                        if parts[j as usize] > 255 as uint64_t {
                            return LXB_STATUS_ERROR_OVERFLOW as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        ip = (ip as uint64_t)
                            .wrapping_add(
                                parts[j as usize]
                                    .wrapping_mul(
                                        st[(3 as ::core::ffi::c_uint)
                                            .wrapping_sub(j.wrapping_sub(1 as ::core::ffi::c_uint))
                                            as usize],
                                    ),
                            ) as uint32_t as uint32_t;
                        j = j.wrapping_add(1);
                    }
                    *ipv4 = ip;
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
            }
        }
        _ => {}
    }
    status = lxb_url_log_append(parser, begin, type_0);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_ipv4_number_parse(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut num: *mut uint64_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut n: uint64_t = 0;
    let mut r: ::core::ffi::c_uint = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut str_map: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if !(data >= end) {
        r = 10 as ::core::ffi::c_uint;
        str_map = &raw const lexbor_str_res_map_num as *const lxb_char_t;
        status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        if data.offset(1 as ::core::ffi::c_int as isize) < end {
            if *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '0' as i32
            {
                if *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 'x' as i32
                    || *data.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == 'X' as i32
                {
                    data = data.offset(2 as ::core::ffi::c_int as isize);
                    r = 16 as ::core::ffi::c_uint;
                    str_map = &raw const lexbor_str_res_map_hex as *const lxb_char_t;
                } else {
                    data = data.offset(1 as ::core::ffi::c_int as isize);
                    r = 8 as ::core::ffi::c_uint;
                    str_map = &raw const lxb_url_map_num_8 as *const lxb_char_t;
                }
                if data >= end {
                    *num = 0 as uint64_t;
                    return LXB_STATUS_WARNING as ::core::ffi::c_int as lxb_status_t;
                }
                status = LXB_STATUS_WARNING as ::core::ffi::c_int as lxb_status_t;
            }
        }
        n = 0 as uint64_t;
        loop {
            if !(data < end) {
                current_block = 13472856163611868459;
                break;
            }
            let fresh23 = data;
            data = data.offset(1);
            c = *fresh23;
            if *str_map.offset(c as isize) as ::core::ffi::c_int
                == 0xff as ::core::ffi::c_int
            {
                current_block = 6961504131788732965;
                break;
            }
            n = (*str_map.offset(c as isize) as uint64_t)
                .wrapping_add(n.wrapping_mul(r as uint64_t));
            if n > UINT32_MAX as uint64_t {
                current_block = 13472856163611868459;
                break;
            }
        }
        match current_block {
            6961504131788732965 => {}
            _ => {
                *num = n;
                return status;
            }
        }
    }
    *num = 0 as uint64_t;
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_is_ipv4(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> bool {
    let mut isit: bool = false;
    let mut first: bool = false;
    let mut num: uint64_t = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = end;
    if data >= end {
        return false_0 != 0;
    }
    isit = true_0 != 0;
    first = true_0 != 0;
    let mut current_block_16: u64;
    loop {
        p = p.offset(-(1 as ::core::ffi::c_int as isize));
        c = *p;
        if lexbor_str_res_map_hex[c as usize] as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
        {
            if c as ::core::ffi::c_int == '.' as i32 {
                if p == end.offset(-(1 as ::core::ffi::c_int as isize)) {
                    if first {
                        end = p;
                        first = false_0 != 0;
                    } else {
                        return false_0 != 0
                    }
                } else {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    break;
                }
                current_block_16 = 15240798224410183470;
            } else {
                if c as ::core::ffi::c_int != 'x' as i32
                    && c as ::core::ffi::c_int != 'X' as i32
                {
                    return false_0 != 0;
                }
                current_block_16 = 5143058163439228106;
            }
        } else {
            current_block_16 = 5143058163439228106;
        }
        match current_block_16 {
            5143058163439228106 => {
                if (c as ::core::ffi::c_int) < '0' as i32
                    || c as ::core::ffi::c_int > '9' as i32
                {
                    isit = false_0 != 0;
                }
            }
            _ => {}
        }
        if !(p > data) {
            break;
        }
    }
    if p == end {
        return false_0 != 0;
    }
    if isit {
        return true_0 != 0;
    }
    status = lxb_url_ipv4_number_parse(p, end, &raw mut num);
    return status != LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_ipv6_parse(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut ipv6: *mut uint16_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut idx: size_t = 0;
    let mut piece: *mut uint16_t = ::core::ptr::null_mut::<uint16_t>();
    let mut compress: *mut uint16_t = ::core::ptr::null_mut::<uint16_t>();
    let mut num: uint16_t = 0;
    let mut swap: uint16_t = 0;
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut err_type: lxb_url_error_type_t = LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII;
    piece = ipv6;
    compress = ::core::ptr::null_mut::<uint16_t>();
    p = data;
    if p >= end {
        current_block = 14276879753920984490;
    } else {
        if *p as ::core::ffi::c_int == ':' as i32 {
            if p.offset(1 as ::core::ffi::c_int as isize) >= end
                || *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != ':' as i32
            {
                p = if p.offset(1 as ::core::ffi::c_int as isize) >= end {
                    p
                } else {
                    p.offset(1 as ::core::ffi::c_int as isize) as *const lxb_char_t
                };
                err_type = LXB_URL_ERROR_TYPE_IPV6_INVALID_COMPRESSION;
                current_block = 1226269988661470003;
            } else {
                p = p.offset(2 as ::core::ffi::c_int as isize);
                piece = piece.offset(1 as ::core::ffi::c_int as isize);
                compress = piece;
                current_block = 7746791466490516765;
            }
        } else {
            current_block = 7746791466490516765;
        }
        match current_block {
            1226269988661470003 => {}
            _ => {
                loop {
                    if !(p < end) {
                        current_block = 14276879753920984490;
                        break;
                    }
                    if piece
                        == ipv6.offset(8 as ::core::ffi::c_int as isize) as *mut uint16_t
                    {
                        err_type = LXB_URL_ERROR_TYPE_IPV6_TOO_MANY_PIECES;
                        current_block = 1226269988661470003;
                        break;
                    } else if *p as ::core::ffi::c_int == ':' as i32 {
                        if php_zend_type_core::ptr_is_present(compress.is_null()) {
                            err_type = LXB_URL_ERROR_TYPE_IPV6_MULTIPLE_COMPRESSION;
                            current_block = 1226269988661470003;
                            break;
                        } else {
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            piece = piece.offset(1 as ::core::ffi::c_int as isize);
                            compress = piece;
                        }
                    } else {
                        num = 0 as uint16_t;
                        i = 0 as size_t;
                        while i < 4 as size_t && p < end {
                            c = lexbor_str_res_map_hex[*p as usize];
                            if c as ::core::ffi::c_int == 0xff as ::core::ffi::c_int {
                                break;
                            }
                            num = ((num as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | c as ::core::ffi::c_int) as uint16_t;
                            p = p.offset(1 as ::core::ffi::c_int as isize);
                            i = i.wrapping_add(1 as size_t);
                        }
                        if p >= end {
                            let fresh28 = piece;
                            piece = piece.offset(1);
                            *fresh28 = num;
                            current_block = 14276879753920984490;
                            break;
                        } else if *p as ::core::ffi::c_int == '.' as i32 {
                            if php_zend_type_core::value_is_zero(i) {
                                err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT;
                                current_block = 1226269988661470003;
                                break;
                            } else {
                                p = p.offset(-(i as isize));
                                if piece
                                    > ipv6.offset(6 as ::core::ffi::c_int as isize)
                                        as *mut uint16_t
                                {
                                    err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_MANY_PIECES;
                                    current_block = 1226269988661470003;
                                    break;
                                } else {
                                    status = lxb_url_ipv4_in_ipv6_parse(
                                        parser,
                                        &raw mut p,
                                        end,
                                        &raw mut piece,
                                    );
                                    if status
                                        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
                                    {
                                        return status;
                                    }
                                    current_block = 14276879753920984490;
                                    break;
                                }
                            }
                        } else {
                            if *p as ::core::ffi::c_int == ':' as i32 {
                                p = p.offset(1 as ::core::ffi::c_int as isize);
                                if p >= end {
                                    err_type = LXB_URL_ERROR_TYPE_IPV6_INVALID_CODE_POINT;
                                    current_block = 1226269988661470003;
                                    break;
                                }
                            } else if p < end {
                                err_type = LXB_URL_ERROR_TYPE_IPV6_INVALID_CODE_POINT;
                                current_block = 1226269988661470003;
                                break;
                            }
                            let fresh29 = piece;
                            piece = piece.offset(1);
                            *fresh29 = num;
                        }
                    }
                }
            }
        }
    }
    match current_block {
        14276879753920984490 => {
            if php_zend_type_core::ptr_is_present(compress.is_null()) {
                num = piece.offset_from(compress) as ::core::ffi::c_long as uint16_t;
                i = 7 as size_t;
                while php_zend_type_core::value_is_nonzero(i)
                    && php_zend_type_core::value_is_positive(num as ::core::ffi::c_int)
                {
                    idx = (compress.offset_from(ipv6) as ::core::ffi::c_long
                        + num as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
                        as size_t;
                    swap = *ipv6.offset(idx as isize);
                    *ipv6.offset(idx as isize) = *ipv6.offset(i as isize);
                    *ipv6.offset(i as isize) = swap;
                    i = i.wrapping_sub(1 as size_t);
                    num = (num as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        as uint16_t;
                }
                current_block = 17233182392562552756;
            } else if piece.offset_from(ipv6) as ::core::ffi::c_long
                != 8 as ::core::ffi::c_long
            {
                err_type = LXB_URL_ERROR_TYPE_IPV6_TOO_FEW_PIECES;
                current_block = 1226269988661470003;
            } else {
                current_block = 17233182392562552756;
            }
            match current_block {
                1226269988661470003 => {}
                _ => return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t,
            }
        }
        _ => {}
    }
    status = lxb_url_log_append(parser, p, err_type);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_ipv4_in_ipv6_parse(
    mut parser: *mut lxb_url_parser_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut pieces: *mut *mut uint16_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut ipv4: int16_t = 0;
    let mut piece: *mut uint16_t = ::core::ptr::null_mut::<uint16_t>();
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut seen: ::core::ffi::c_uint = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut err_type: lxb_url_error_type_t = LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII;
    piece = *pieces;
    seen = 0 as ::core::ffi::c_uint;
    p = *data;
    's_24: loop {
        if !(p < end) {
            current_block = 8693738493027456495;
            break;
        }
        ipv4 = -(1 as ::core::ffi::c_int) as int16_t;
        if seen > 0 as ::core::ffi::c_uint {
            if *p as ::core::ffi::c_int == '.' as i32 && seen < 4 as ::core::ffi::c_uint
            {
                p = p.offset(1 as ::core::ffi::c_int as isize);
                if p >= end {
                    current_block = 8693738493027456495;
                    break;
                }
            } else {
                err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT;
                current_block = 7278751774937954616;
                break;
            }
        }
        loop {
            c = *p;
            if (c as ::core::ffi::c_int) < '0' as i32
                || c as ::core::ffi::c_int > '9' as i32
            {
                if !(ipv4 as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)) {
                    break;
                }
                err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT;
                current_block = 7278751774937954616;
                break 's_24;
            } else {
                if ipv4 as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
                    ipv4 = lexbor_str_res_map_num[c as usize] as int16_t;
                } else if php_zend_type_core::value_is_zero(ipv4 as ::core::ffi::c_int) {
                    err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT;
                    current_block = 7278751774937954616;
                    break 's_24;
                } else {
                    ipv4 = (ipv4 as ::core::ffi::c_int * 10 as ::core::ffi::c_int
                        + lexbor_str_res_map_num[c as usize] as ::core::ffi::c_int)
                        as int16_t;
                }
                if ipv4 as ::core::ffi::c_int > 255 as ::core::ffi::c_int {
                    err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_OUT_OF_RANGE_PART;
                    current_block = 7278751774937954616;
                    break 's_24;
                } else {
                    p = p.offset(1 as ::core::ffi::c_int as isize);
                    if !(p < end) {
                        break;
                    }
                }
            }
        }
        *piece = (*piece as ::core::ffi::c_int * 0x100 as ::core::ffi::c_int
            + ipv4 as ::core::ffi::c_int) as uint16_t;
        seen = seen.wrapping_add(1 as ::core::ffi::c_uint);
        if seen == 2 as ::core::ffi::c_uint || seen == 4 as ::core::ffi::c_uint {
            piece = piece.offset(1 as ::core::ffi::c_int as isize);
        }
    }
    match current_block {
        8693738493027456495 => {
            if seen != 4 as ::core::ffi::c_uint {
                err_type = LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_FEW_PARTS;
            } else {
                *pieces = piece;
                *data = p;
                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
            }
        }
        _ => {}
    }
    status = lxb_url_log_append(parser, p, err_type);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_opaque_host_parse(
    mut parser: *mut lxb_url_parser_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut host: *mut lxb_url_host_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if data == end {
        lxb_url_host_set_empty(host, mraw);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    p = data;
    while p < end {
        let fresh27 = p;
        p = p.offset(1);
        c = *fresh27;
        if (c as ::core::ffi::c_int) < 128 as ::core::ffi::c_int
            && lxb_url_map_forbidden_host_cp[c as usize] as ::core::ffi::c_int
                != 0xff as ::core::ffi::c_int
        {
            status = lxb_url_log_append(
                parser,
                p.offset(-(1 as ::core::ffi::c_int as isize)),
                LXB_URL_ERROR_TYPE_HOST_INVALID_CODE_POINT,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    (*host).type_0 = LXB_URL_HOST_TYPE_OPAQUE;
    return lxb_url_percent_encode_after_utf_8(
        data,
        end,
        &raw mut (*host).u.opaque,
        mraw,
        LXB_URL_MAP_C0,
        false_0 != 0,
    );
}
unsafe extern "C" fn lxb_url_percent_decode(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut opt: *mut lxb_url_host_opt_t,
) -> lxb_status_t {
    let mut c: lxb_char_t = 0;
    let mut dp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    status = lxb_url_str_init(
        str,
        mraw,
        (end.offset_from(data) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    p = data;
    dp = (*str).data;
    while p < end {
        let fresh24 = p;
        p = p.offset(1);
        c = *fresh24;
        if c as ::core::ffi::c_int != '%' as i32 {
            let fresh25 = dp;
            dp = dp.offset(1);
            *fresh25 = c;
        } else {
            if p.offset(2 as ::core::ffi::c_int as isize) <= end
                && lexbor_str_res_map_hex[*p.offset(0 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int
                && lexbor_str_res_map_hex[*p.offset(1 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int
            {
                c = ((lexbor_str_res_map_hex[*p.offset(0 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | lexbor_str_res_map_hex[*p.offset(1 as ::core::ffi::c_int as isize)
                        as usize] as ::core::ffi::c_int) as lxb_char_t;
                p = p.offset(2 as ::core::ffi::c_int as isize);
                if c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
                    *opt = ::core::mem::transmute::<
                        ::core::ffi::c_uint,
                        lxb_url_host_opt_t,
                    >(
                        *opt as ::core::ffi::c_uint
                            | LXB_URL_HOST_OPT_IDNA as ::core::ffi::c_int
                                as ::core::ffi::c_uint,
                    );
                }
            }
            let fresh26 = dp;
            dp = dp.offset(1);
            *fresh26 = c;
        }
    }
    *dp = '\0' as i32 as lxb_char_t;
    (*str).length = dp.offset_from((*str).data) as ::core::ffi::c_long as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_url_percent_decode_plus(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut c: lxb_char_t = 0;
    let mut dp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    status = lxb_url_str_init(
        str,
        mraw,
        (end.offset_from(data) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    p = data;
    dp = (*str).data;
    while p < end {
        let fresh38 = p;
        p = p.offset(1);
        c = *fresh38;
        if c as ::core::ffi::c_int != '%' as i32 {
            if c as ::core::ffi::c_int == '+' as i32 {
                c = ' ' as i32 as lxb_char_t;
            }
            let fresh39 = dp;
            dp = dp.offset(1);
            *fresh39 = c;
        } else {
            if p.offset(2 as ::core::ffi::c_int as isize) <= end
                && lexbor_str_res_map_hex[*p.offset(0 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int
                && lexbor_str_res_map_hex[*p.offset(1 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int
            {
                c = ((lexbor_str_res_map_hex[*p.offset(0 as ::core::ffi::c_int as isize)
                    as usize] as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | lexbor_str_res_map_hex[*p.offset(1 as ::core::ffi::c_int as isize)
                        as usize] as ::core::ffi::c_int) as lxb_char_t;
                p = p.offset(2 as ::core::ffi::c_int as isize);
            }
            let fresh40 = dp;
            dp = dp.offset(1);
            *fresh40 = c;
        }
    }
    *dp = '\0' as i32 as lxb_char_t;
    (*str).length = dp.offset_from((*str).data) as ::core::ffi::c_long as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_erase(mut url: *mut lxb_url_t) {
    if php_zend_type_core::ptr_is_absent(url.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*url).scheme.name.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).scheme.name, (*url).mraw, false_0 != 0);
    }
    match (*url).host.type_0 as ::core::ffi::c_uint {
        1 | 2 => {
            lexbor_str_destroy(&raw mut (*url).host.u.domain, (*url).mraw, false_0 != 0);
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present((*url).username.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).username, (*url).mraw, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present((*url).password.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).password, (*url).mraw, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present((*url).path.str_0.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).path.str_0, (*url).mraw, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present((*url).query.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present((*url).fragment.data.is_null()) {
        lexbor_str_destroy(&raw mut (*url).fragment, (*url).mraw, false_0 != 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_destroy(mut url: *mut lxb_url_t) -> *mut lxb_url_t {
    if php_zend_type_core::ptr_is_absent(url.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_t>();
    }
    lxb_url_erase(url);
    return lexbor_mraw_free((*url).mraw, url as *mut ::core::ffi::c_void)
        as *mut lxb_url_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_memory_destroy(mut url: *mut lxb_url_t) {
    lexbor_mraw_destroy((*url).mraw, true_0 != 0);
}
unsafe extern "C" fn lxb_url_path_part_by_index(
    mut url: *const lxb_url_t,
    mut index: size_t,
    mut out_length: *mut size_t,
) -> *const lxb_char_t {
    let mut i: size_t = 0;
    let mut length: size_t = 0;
    let mut begin: size_t = 0;
    let mut data: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    data = (*url).path.str_0.data;
    length = (*url).path.str_0.length;
    i = 0 as size_t;
    begin = 0 as size_t;
    while i < length {
        if *data.offset(i as isize) as ::core::ffi::c_int == '/' as i32 {
            if php_zend_type_core::value_is_zero(index) {
                *out_length = i.wrapping_sub(begin);
                return data.offset(begin as isize) as *const lxb_char_t;
            }
            index = index.wrapping_sub(1 as size_t);
            begin = i.wrapping_add(1 as size_t);
        }
        i = i.wrapping_add(1 as size_t);
    }
    *out_length = 0 as size_t;
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_href_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut href: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut origin_mraw: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    let tmp: [lxb_char_t; 1] = ::core::mem::transmute::<
        [u8; 1],
        [lxb_char_t; 1],
    >(*b"\0");
    if php_zend_type_core::ptr_is_absent(href.is_null()) {
        href = &raw const tmp as *const lxb_char_t;
        length = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    origin_mraw = (*parser).mraw;
    (*parser).mraw = (*url).mraw;
    status = lxb_url_parse_basic_h(
        parser,
        ::core::ptr::null_mut::<lxb_url_t>(),
        ::core::ptr::null::<lxb_url_t>(),
        href,
        length,
        LXB_URL_STATE__UNDEF,
        LXB_ENCODING_AUTO,
    );
    (*parser).mraw = origin_mraw;
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        (*parser).url = lxb_url_destroy((*parser).url);
    } else {
        lxb_url_erase(url);
        *url = *(*parser).url;
    }
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_protocol_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut protocol: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    let tmp: [lxb_char_t; 1] = ::core::mem::transmute::<
        [u8; 1],
        [lxb_char_t; 1],
    >(*b"\0");
    if php_zend_type_core::ptr_is_absent(protocol.is_null()) {
        protocol = &raw const tmp as *const lxb_char_t;
        length = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        protocol,
        length,
        LXB_URL_STATE_SCHEME_START_STATE,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_username_set(
    mut url: *mut lxb_url_t,
    mut username: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if lxb_url_cannot_have_user_pass_port(url) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    (*url).username.length = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(username.is_null()) || php_zend_type_core::value_is_zero(length) {
        lexbor_str_destroy(&raw mut (*url).username, (*url).mraw, false_0 != 0);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_url_percent_encode_after_utf_8(
        username,
        username.offset(length as isize),
        &raw mut (*url).username,
        (*url).mraw,
        LXB_URL_MAP_USERINFO,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_password_set(
    mut url: *mut lxb_url_t,
    mut password: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if lxb_url_cannot_have_user_pass_port(url) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    (*url).password.length = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(password.is_null()) || php_zend_type_core::value_is_zero(length) {
        lexbor_str_destroy(&raw mut (*url).password, (*url).mraw, false_0 != 0);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_url_percent_encode_after_utf_8(
        password,
        password.offset(length as isize),
        &raw mut (*url).password,
        (*url).mraw,
        LXB_URL_MAP_USERINFO,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_host_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut host: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_url_host_set_h(url, parser, host, length, LXB_URL_STATE_HOST_STATE);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_hostname_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut hostname: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_url_host_set_h(
        url,
        parser,
        hostname,
        length,
        LXB_URL_STATE_HOSTNAME_STATE,
    );
}
unsafe extern "C" fn lxb_url_host_set_h(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut host: *const lxb_char_t,
    mut length: size_t,
    mut override_state: lxb_url_state_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut old: lxb_url_host_t = lxb_url_host_t {
        type_0: LXB_URL_HOST_TYPE__UNDEF,
        u: C2RustUnnamed_3 { ipv6: [0; 8] },
    };
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    let tmp: [lxb_char_t; 1] = ::core::mem::transmute::<
        [u8; 1],
        [lxb_char_t; 1],
    >(*b"\0");
    if (*url).path.opaque {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent(host.is_null()) {
        host = &raw const tmp as *const lxb_char_t;
        length = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    old = (*url).host;
    memset(
        &raw mut (*url).host as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_url_host_t>() as size_t,
    );
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        host,
        length,
        override_state,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        lxb_url_host_destroy(&raw mut (*url).host, (*url).mraw);
        (*url).host = old;
    } else if override_state as ::core::ffi::c_uint
        == LXB_URL_STATE_HOSTNAME_STATE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*url).host.type_0 as ::core::ffi::c_uint
            == LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*url).host = old;
    } else {
        lxb_url_host_destroy(&raw mut old, (*url).mraw);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_port_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut port: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    if lxb_url_cannot_have_user_pass_port(url) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent(port.is_null()) || php_zend_type_core::value_is_zero(length) {
        (*url).port = 0 as uint16_t;
        (*url).has_port = false_0 != 0;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        port,
        length,
        LXB_URL_STATE_PORT_STATE,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_pathname_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut pathname: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    let tmp: [lxb_char_t; 1] = ::core::mem::transmute::<
        [u8; 1],
        [lxb_char_t; 1],
    >(*b"\0");
    if (*url).path.opaque {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent(pathname.is_null()) {
        pathname = &raw const tmp as *const lxb_char_t;
        length = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    (*url).path.length = 0 as size_t;
    (*url).path.str_0.length = 0 as size_t;
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        pathname,
        length,
        LXB_URL_STATE_PATH_START_STATE,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_search_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut search: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
    (*url).query.length = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(search.is_null()) || php_zend_type_core::value_is_zero(length) {
        lexbor_str_destroy(&raw mut (*url).query, (*url).mraw, false_0 != 0);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *search as ::core::ffi::c_int == '?' as i32 {
        search = search.offset(1 as ::core::ffi::c_int as isize);
        length = length.wrapping_sub(1 as size_t);
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        search,
        length,
        LXB_URL_STATE_QUERY_STATE,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_api_hash_set(
    mut url: *mut lxb_url_t,
    mut parser: *mut lxb_url_parser_t,
    mut hash: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut self_parser: lxb_url_parser_t = lxb_url_parser_t {
        url: ::core::ptr::null_mut::<lxb_url_t>(),
        mraw: ::core::ptr::null_mut::<lexbor_mraw_t>(),
        log: ::core::ptr::null_mut::<lexbor_plog_t>(),
        idna: ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        buffer: ::core::ptr::null_mut::<lxb_char_t>(),
    };
    lexbor_str_destroy(&raw mut (*url).fragment, (*url).mraw, false_0 != 0);
    (*url).fragment.length = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(hash.is_null()) || php_zend_type_core::value_is_zero(length) {
        lexbor_str_destroy(&raw mut (*url).fragment, (*url).mraw, false_0 != 0);
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *hash as ::core::ffi::c_int == '#' as i32 {
        hash = hash.offset(1 as ::core::ffi::c_int as isize);
        length = length.wrapping_sub(1 as size_t);
    }
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        parser = &raw mut self_parser;
        (*parser).log = ::core::ptr::null_mut::<lexbor_plog_t>();
        (*parser).idna = ::core::ptr::null_mut::<lxb_unicode_idna_t>();
        (*parser).buffer = ::core::ptr::null_mut::<lxb_char_t>();
    }
    status = lxb_url_parse_basic_h(
        parser,
        url,
        ::core::ptr::null::<lxb_url_t>(),
        hash,
        length,
        LXB_URL_STATE_FRAGMENT_STATE,
        LXB_ENCODING_AUTO,
    );
    if parser == &raw mut self_parser {
        lxb_url_parser_destroy(parser, false_0 != 0);
    }
    return status;
}
unsafe extern "C" fn lxb_url_serialize_body(
    mut idna: *mut lxb_unicode_idna_t,
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut exclude_fragment: bool,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut str: *const lexbor_str_t = ::core::ptr::null::<lexbor_str_t>();
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: [lxb_char_t; 128] = [0; 128];
    str = &raw const (*url).scheme.name;
    status = cb.expect("non-null function pointer")((*str).data, (*str).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect("non-null function pointer")(colon_str.data, colon_str.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*url).host.type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        status = cb
            .expect("non-null function pointer")(dsol_str.data, dsol_str.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if lxb_url_includes_credentials(url) {
            status = cb
                .expect(
                    "non-null function pointer",
                )((*url).username.data, (*url).username.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            if php_zend_type_core::value_is_nonzero((*url).password.length) {
                status = cb
                    .expect(
                        "non-null function pointer",
                    )(colon_str.data, colon_str.length, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
                status = cb
                    .expect(
                        "non-null function pointer",
                    )((*url).password.data, (*url).password.length, ctx);
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    return status;
                }
            }
            status = cb
                .expect("non-null function pointer")(at_str.data, at_str.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        if php_zend_type_core::ptr_is_present(idna.is_null()) {
            status = lxb_url_serialize_host_unicode(
                idna,
                &raw const (*url).host,
                cb,
                ctx,
            );
        } else {
            status = lxb_url_serialize_host(&raw const (*url).host, cb, ctx);
        }
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if (*url).has_port {
            status = cb
                .expect(
                    "non-null function pointer",
                )(colon_str.data, colon_str.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            p = (&raw mut buf as *mut lxb_char_t)
                .offset(
                    lexbor_conv_int64_to_data(
                        (*url).port as int64_t,
                        &raw mut buf as *mut lxb_char_t,
                        LXB_URL_BUFFER_NUM_SIZE as size_t,
                    ) as isize,
                );
            status = cb
                .expect(
                    "non-null function pointer",
                )(
                &raw mut buf as *mut lxb_char_t,
                p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long
                    as size_t,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    } else if !(*url).path.opaque && (*url).path.str_0.length > 1 as size_t {
        str = &raw const (*url).path.str_0;
        if *(*str).data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            && *(*str).data.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == '/' as i32
        {
            status = cb
                .expect("non-null function pointer")(dt_str.data, dt_str.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    }
    status = lxb_url_serialize_path(&raw const (*url).path, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present((*url).query.data.is_null()) {
        status = cb.expect("non-null function pointer")(qm_str.data, qm_str.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )((*url).query.data, (*url).query.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if !exclude_fragment && php_zend_type_core::ptr_is_present((*url).fragment.data.is_null()) {
        status = cb.expect("non-null function pointer")(hs_str.data, hs_str.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )((*url).fragment.data, (*url).fragment.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut exclude_fragment: bool,
) -> lxb_status_t {
    return lxb_url_serialize_body(
        ::core::ptr::null_mut::<lxb_unicode_idna_t>(),
        url,
        cb,
        ctx,
        exclude_fragment,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_idna(
    mut idna: *mut lxb_unicode_idna_t,
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut exclude_fragment: bool,
) -> lxb_status_t {
    return lxb_url_serialize_body(idna, url, cb, ctx, exclude_fragment);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_scheme(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut str: *const lexbor_str_t = &raw const (*url).scheme.name;
    return cb.expect("non-null function pointer")((*str).data, (*str).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_username(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    if lxb_url_includes_credentials(url) {
        return cb
            .expect(
                "non-null function pointer",
            )((*url).username.data, (*url).username.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_password(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    if lxb_url_includes_credentials(url) {
        return cb
            .expect(
                "non-null function pointer",
            )((*url).password.data, (*url).password.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_host(
    mut host: *const lxb_url_host_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    match (*host).type_0 as ::core::ffi::c_uint {
        1 | 2 => {
            return cb
                .expect(
                    "non-null function pointer",
                )((*host).u.domain.data, (*host).u.domain.length, ctx);
        }
        3 => return lxb_url_serialize_host_ipv4((*host).u.ipv4, cb, ctx),
        4 => {
            status = cb
                .expect("non-null function pointer")(ob_str.data, ob_str.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = lxb_url_serialize_host_ipv6(
                &raw const (*host).u.ipv6 as *const uint16_t,
                cb,
                ctx,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return cb
                .expect("non-null function pointer")(cb_str.data, cb_str.length, ctx);
        }
        _ => {}
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_host_unicode(
    mut idna: *mut lxb_unicode_idna_t,
    mut host: *const lxb_url_host_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut str: *const lexbor_str_t = ::core::ptr::null::<lexbor_str_t>();
    if (*host).type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE_DOMAIN as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*host).type_0 as ::core::ffi::c_uint
            != LXB_URL_HOST_TYPE_OPAQUE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_url_serialize_host(host, cb, ctx);
    }
    str = &raw const (*host).u.domain;
    return lxb_unicode_idna_to_unicode(
        idna,
        (*str).data,
        (*str).length,
        cb,
        ctx,
        (LXB_UNICODE_IDNA_FLAG_CHECK_BIDI as ::core::ffi::c_int
            | LXB_UNICODE_IDNA_FLAG_CHECK_JOINERS as ::core::ffi::c_int)
            as lxb_unicode_idna_flag_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_host_ipv4(
    mut ipv4: uint32_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: [lxb_char_t; 128] = [0; 128];
    p = &raw mut buf as *mut lxb_char_t;
    end = p.offset(LXB_URL_BUFFER_NUM_SIZE as isize);
    p = p
        .offset(
            lexbor_conv_int64_to_data(
                (ipv4 >> 24 as ::core::ffi::c_int) as uint8_t as int64_t,
                p,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as isize,
        );
    let fresh34 = p;
    p = p.offset(1);
    *fresh34 = '.' as i32 as lxb_char_t;
    p = p
        .offset(
            lexbor_conv_int64_to_data(
                (ipv4 >> 16 as ::core::ffi::c_int) as uint8_t as int64_t,
                p,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as isize,
        );
    let fresh35 = p;
    p = p.offset(1);
    *fresh35 = '.' as i32 as lxb_char_t;
    p = p
        .offset(
            lexbor_conv_int64_to_data(
                (ipv4 >> 8 as ::core::ffi::c_int) as uint8_t as int64_t,
                p,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as isize,
        );
    let fresh36 = p;
    p = p.offset(1);
    *fresh36 = '.' as i32 as lxb_char_t;
    p = p
        .offset(
            lexbor_conv_int64_to_data(
                ipv4 as uint8_t as int64_t,
                p,
                end.offset_from(p) as ::core::ffi::c_long as size_t,
            ) as isize,
        );
    *p = '\0' as i32 as lxb_char_t;
    return cb
        .expect(
            "non-null function pointer",
        )(
        &raw mut buf as *mut lxb_char_t,
        p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long as size_t,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_host_ipv6(
    mut ipv6: *const uint16_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ignore: bool = false;
    let mut i: size_t = 0;
    let mut count: size_t = 0;
    let mut tmp_count: size_t = 0;
    let mut compress: *const uint16_t = ::core::ptr::null::<uint16_t>();
    let mut tmp_compress: *const uint16_t = ::core::ptr::null::<uint16_t>();
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: [lxb_char_t; 128] = [0; 128];
    p = &raw mut buf as *mut lxb_char_t;
    end = p.offset(LXB_URL_BUFFER_NUM_SIZE as isize);
    count = 0 as size_t;
    tmp_count = (*ipv6.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as size_t;
    compress = ::core::ptr::null::<uint16_t>();
    tmp_compress = ipv6;
    i = 1 as size_t;
    while i < 8 as size_t {
        if php_zend_type_core::value_is_zero(*ipv6.offset(i as isize) as ::core::ffi::c_int) {
            if *ipv6.offset(i.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            {
                tmp_count = tmp_count.wrapping_add(1 as size_t);
            } else {
                tmp_count = 1 as size_t;
                tmp_compress = ipv6.offset(i as isize) as *const uint16_t;
            }
        } else if tmp_count > count {
            compress = tmp_compress;
            count = tmp_count;
        }
        i = i.wrapping_add(1);
    }
    if tmp_count > count {
        compress = tmp_compress;
        count = tmp_count;
    }
    if compress == ipv6.offset(1 as ::core::ffi::c_int as isize) as *const uint16_t
        && *ipv6.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
    {
        compress = ipv6;
    }
    if count < 2 as size_t {
        compress = ::core::ptr::null::<uint16_t>();
    }
    ignore = false_0 != 0;
    let mut current_block_43: u64;
    i = 0 as size_t;
    while i < 8 as size_t {
        if ignore {
            if php_zend_type_core::value_is_zero(*ipv6.offset(i as isize) as ::core::ffi::c_int)
            {
                current_block_43 = 14818589718467733107;
            } else {
                ignore = false_0 != 0;
                current_block_43 = 15897653523371991391;
            }
        } else {
            current_block_43 = 15897653523371991391;
        }
        match current_block_43 {
            15897653523371991391 => {
                if compress == ipv6.offset(i as isize) as *const uint16_t {
                    let fresh31 = p;
                    p = p.offset(1);
                    *fresh31 = ':' as i32 as lxb_char_t;
                    if php_zend_type_core::value_is_zero(i) {
                        let fresh32 = p;
                        p = p.offset(1);
                        *fresh32 = ':' as i32 as lxb_char_t;
                    }
                    i = i.wrapping_add(count.wrapping_sub(1 as size_t));
                    ignore = true_0 != 0;
                } else {
                    p = p
                        .offset(
                            lexbor_conv_dec_to_hex(
                                *ipv6.offset(i as isize) as uint32_t,
                                p,
                                end.offset_from(p) as ::core::ffi::c_long as size_t,
                                false_0 != 0,
                            ) as isize,
                        );
                    if i != 7 as size_t {
                        let fresh33 = p;
                        p = p.offset(1);
                        *fresh33 = ':' as i32 as lxb_char_t;
                    }
                }
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    *p = '\0' as i32 as lxb_char_t;
    return cb
        .expect(
            "non-null function pointer",
        )(
        &raw mut buf as *mut lxb_char_t,
        p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long as size_t,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_port(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut buf: [lxb_char_t; 128] = [0; 128];
    if (*url).has_port {
        p = (&raw mut buf as *mut lxb_char_t)
            .offset(
                lexbor_conv_int64_to_data(
                    (*url).port as int64_t,
                    &raw mut buf as *mut lxb_char_t,
                    LXB_URL_BUFFER_NUM_SIZE as size_t,
                ) as isize,
            );
        return cb
            .expect(
                "non-null function pointer",
            )(
            &raw mut buf as *mut lxb_char_t,
            p.offset_from(&raw mut buf as *mut lxb_char_t) as ::core::ffi::c_long
                as size_t,
            ctx,
        );
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_path(
    mut path: *const lxb_url_path_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return cb
        .expect(
            "non-null function pointer",
        )((*path).str_0.data, (*path).str_0.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_query(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_present((*url).query.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )((*url).query.data, (*url).query.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_serialize_fragment(
    mut url: *const lxb_url_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_present((*url).fragment.data.is_null()) {
        return cb
            .expect(
                "non-null function pointer",
            )((*url).fragment.data, (*url).fragment.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_clone(
    mut mraw: *mut lexbor_mraw_t,
    mut url: *const lxb_url_t,
) -> *mut lxb_url_t {
    let mut status: lxb_status_t = 0;
    let mut new_url: *mut lxb_url_t = ::core::ptr::null_mut::<lxb_url_t>();
    new_url = lexbor_mraw_calloc(mraw, ::core::mem::size_of::<lxb_url_t>() as size_t)
        as *mut lxb_url_t;
    if php_zend_type_core::ptr_is_absent(new_url.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_t>();
    }
    (*new_url).mraw = mraw;
    status = lxb_url_scheme_copy(
        &raw const (*url).scheme,
        &raw mut (*new_url).scheme,
        mraw,
    );
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        status = lxb_url_username_copy(
            &raw const (*url).username,
            &raw mut (*new_url).username,
            mraw,
        );
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            status = lxb_url_password_copy(
                &raw const (*url).password,
                &raw mut (*new_url).password,
                mraw,
            );
            if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                status = lxb_url_host_copy(
                    &raw const (*url).host,
                    &raw mut (*new_url).host,
                    mraw,
                );
                if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                    (*new_url).port = (*url).port;
                    (*new_url).has_port = (*url).has_port;
                    status = lxb_url_path_copy(url, new_url);
                    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                        status = lxb_url_query_copy(
                            &raw const (*url).query,
                            &raw mut (*new_url).query,
                            mraw,
                        );
                        if !(status
                            != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                        {
                            status = lxb_url_str_copy(
                                &raw const (*url).fragment,
                                &raw mut (*new_url).fragment,
                                mraw,
                            );
                            if !(status
                                != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t)
                            {
                                return new_url;
                            }
                        }
                    }
                }
            }
        }
    }
    lxb_url_destroy(new_url);
    return ::core::ptr::null_mut::<lxb_url_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_init(
    mut mraw: *mut lexbor_mraw_t,
    mut query: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_url_search_params_t {
    let mut status: lxb_status_t = 0;
    let mut sp: *mut lxb_url_search_params_t = ::core::ptr::null_mut::<
        lxb_url_search_params_t,
    >();
    sp = lexbor_mraw_calloc(
        mraw,
        ::core::mem::size_of::<lxb_url_search_params_t>() as size_t,
    ) as *mut lxb_url_search_params_t;
    if php_zend_type_core::ptr_is_absent(sp.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_search_params_t>();
    }
    (*sp).mraw = mraw;
    (*sp).length = 0 as size_t;
    status = lxb_url_search_params_parse(sp, query, length);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return lxb_url_search_params_destroy(sp);
    }
    return sp;
}
#[inline]
unsafe extern "C" fn lxb_url_search_params_entry(
    mut search_params: *mut lxb_url_search_params_t,
    mut last: *mut lxb_url_search_entry_t,
    mut mraw: *mut lexbor_mraw_t,
    mut query: *const lxb_char_t,
    mut p: *const lxb_char_t,
    mut status: *mut lxb_status_t,
) -> *mut lxb_url_search_entry_t {
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    entry = lexbor_mraw_calloc(
        mraw,
        ::core::mem::size_of::<lxb_url_search_entry_t>() as size_t,
    ) as *mut lxb_url_search_entry_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        *status = LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
            as lxb_status_t;
        return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    }
    (*last).next = entry;
    (*entry).prev = last;
    (*entry).next = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    (*search_params).length = (*search_params).length.wrapping_add(1 as size_t);
    *status = lxb_url_percent_decode_plus(query, p, &raw mut (*entry).name, mraw);
    return entry;
}
unsafe extern "C" fn lxb_url_search_params_parse(
    mut search_params: *mut lxb_url_search_params_t,
    mut query: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut c: lxb_char_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut mraw: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    let mut first: lxb_url_search_entry_t = lxb_url_search_entry {
        name: lexbor_str_t {
            data: ::core::ptr::null_mut::<lxb_char_t>(),
            length: 0,
        },
        value: lexbor_str_t {
            data: ::core::ptr::null_mut::<lxb_char_t>(),
            length: 0,
        },
        next: ::core::ptr::null_mut::<lxb_url_search_entry_t>(),
        prev: ::core::ptr::null_mut::<lxb_url_search_entry_t>(),
    };
    let mut last: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    if php_zend_type_core::ptr_is_absent(query.is_null()) || php_zend_type_core::value_is_zero(length) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if *query as ::core::ffi::c_int == '?' as i32 {
        query = query.offset(1 as ::core::ffi::c_int as isize);
        length = length.wrapping_sub(1 as size_t);
    }
    p = query;
    end = p.offset(length as isize);
    mraw = (*search_params).mraw;
    last = &raw mut first;
    (*last).next = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    (*last).prev = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    while p < end {
        let fresh37 = p;
        p = p.offset(1);
        c = *fresh37;
        if c as ::core::ffi::c_int == '=' as i32 {
            entry = lxb_url_search_params_entry(
                search_params,
                last,
                mraw,
                query,
                p.offset(-(1 as ::core::ffi::c_int as isize)),
                &raw mut status,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            last = entry;
            query = p;
            while p < end {
                c = *p;
                if c as ::core::ffi::c_int == '&' as i32 {
                    break;
                }
                p = p.offset(1 as ::core::ffi::c_int as isize);
            }
            status = lxb_url_percent_decode_plus(
                query,
                p,
                &raw mut (*entry).value,
                mraw,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            p = p.offset(1 as ::core::ffi::c_int as isize);
            query = p;
        } else if c as ::core::ffi::c_int == '&' as i32 {
            entry = lxb_url_search_params_entry(
                search_params,
                last,
                mraw,
                query,
                p.offset(-(1 as ::core::ffi::c_int as isize)),
                &raw mut status,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            last = entry;
            lexbor_str_init(&raw mut (*entry).value, mraw, 0 as size_t);
            if php_zend_type_core::ptr_is_absent((*entry).value.data.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            query = p;
        }
    }
    if query < p {
        entry = lxb_url_search_params_entry(
            search_params,
            last,
            mraw,
            query,
            p,
            &raw mut status,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        last = entry;
        lexbor_str_init(&raw mut (*entry).value, mraw, 0 as size_t);
        if php_zend_type_core::ptr_is_absent((*entry).value.data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    (*search_params).first = first.next;
    if php_zend_type_core::ptr_is_present(first.next.is_null()) {
        (*search_params).last = last;
        (*(*search_params).first).prev = ::core::ptr::null_mut::<
            lxb_url_search_entry_t,
        >();
    } else {
        (*search_params).last = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_destroy(
    mut search_params: *mut lxb_url_search_params_t,
) -> *mut lxb_url_search_params_t {
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut next: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut mraw: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    if php_zend_type_core::ptr_is_absent(search_params.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_search_params_t>();
    }
    entry = (*search_params).first;
    mraw = (*search_params).mraw;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        next = (*entry).next;
        lexbor_str_destroy(&raw mut (*entry).name, mraw, false_0 != 0);
        lexbor_str_destroy(&raw mut (*entry).value, mraw, false_0 != 0);
        lexbor_mraw_free(mraw, entry as *mut ::core::ffi::c_void);
        entry = next;
    }
    return lexbor_mraw_free(mraw, search_params as *mut ::core::ffi::c_void)
        as *mut lxb_url_search_params_t;
}
unsafe extern "C" fn lxb_url_search_params_entry_destroy(
    mut search_params: *mut lxb_url_search_params_t,
    mut entry: *mut lxb_url_search_entry_t,
) {
    let mut mraw: *mut lexbor_mraw_t = (*search_params).mraw;
    lexbor_str_destroy(&raw mut (*entry).name, mraw, false_0 != 0);
    lexbor_str_destroy(&raw mut (*entry).value, mraw, false_0 != 0);
    lexbor_mraw_free(mraw, entry as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn lxb_url_search_params_to_str(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(data.is_null()) || php_zend_type_core::value_is_zero(length) {
        lexbor_str_init(str, mraw, 0 as size_t);
    } else {
        lexbor_str_init_append(str, mraw, data, length);
    }
    return (if php_zend_type_core::ptr_is_present((*str).data.is_null()) {
        LXB_STATUS_OK as ::core::ffi::c_int
    } else {
        LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
    }) as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_append(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
) -> *mut lxb_url_search_entry_t {
    let mut status: lxb_status_t = 0;
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    entry = lexbor_mraw_calloc(
        (*search_params).mraw,
        ::core::mem::size_of::<lxb_url_search_entry_t>() as size_t,
    ) as *mut lxb_url_search_entry_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    }
    status = lxb_url_search_params_to_str(
        &raw mut (*entry).name,
        (*search_params).mraw,
        name,
        name_length,
    );
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        status = lxb_url_search_params_to_str(
            &raw mut (*entry).value,
            (*search_params).mraw,
            value,
            value_length,
        );
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            if php_zend_type_core::ptr_is_absent((*search_params).first.is_null()) {
                (*search_params).first = entry;
            }
            if php_zend_type_core::ptr_is_present((*search_params).last.is_null()) {
                (*(*search_params).last).next = entry;
            }
            (*entry).prev = (*search_params).last;
            (*entry).next = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
            (*search_params).last = entry;
            (*search_params).length = (*search_params).length.wrapping_add(1 as size_t);
            return entry;
        }
    }
    if php_zend_type_core::ptr_is_present((*entry).name.data.is_null()) {
        lexbor_mraw_free(
            (*search_params).mraw,
            (*entry).name.data as *mut ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_present((*entry).value.data.is_null()) {
        lexbor_mraw_free(
            (*search_params).mraw,
            (*entry).value.data as *mut ::core::ffi::c_void,
        );
    }
    lexbor_mraw_free((*search_params).mraw, entry as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
}
unsafe extern "C" fn lxb_url_search_params_delete_cb(
    mut sp: *mut lxb_url_search_params_t,
    mut entry: *mut lxb_url_search_entry_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    if (*sp).first == entry {
        (*sp).first = (*entry).next;
    }
    if (*sp).last == entry {
        (*sp).last = (*entry).prev;
    }
    if php_zend_type_core::ptr_is_present((*entry).next.is_null()) {
        (*(*entry).next).prev = (*entry).prev;
    }
    if php_zend_type_core::ptr_is_present((*entry).prev.is_null()) {
        (*(*entry).prev).next = (*entry).next;
    }
    lxb_url_search_params_entry_destroy(sp, entry);
    (*sp).length = (*sp).length.wrapping_sub(1 as size_t);
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_delete(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
) {
    lxb_url_search_params_match(
        search_params,
        name,
        name_length,
        value,
        value_length,
        Some(
            lxb_url_search_params_delete_cb
                as unsafe extern "C" fn(
                    *mut lxb_url_search_params_t,
                    *mut lxb_url_search_entry_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        NULL,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_get_entry(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_url_search_entry_t {
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    entry = (*search_params).first;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        str = &raw mut (*entry).name;
        if (*str).length == length
            && memcmp(
                (*str).data as *const ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                length,
            ) == 0 as ::core::ffi::c_int
        {
            return entry;
        }
        entry = (*entry).next;
    }
    return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_get(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *mut lexbor_str_t {
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    entry = lxb_url_search_params_get_entry(search_params, name, length);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lexbor_str_t>();
    }
    return &raw mut (*entry).value;
}
unsafe extern "C" fn lxb_url_search_params_get_all_cb(
    mut sp: *mut lxb_url_search_params_t,
    mut entry: *mut lxb_url_search_entry_t,
    mut context: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    let mut ctx: *mut lxb_url_search_params_ctx_t = context
        as *mut lxb_url_search_params_ctx_t;
    if (*ctx).out_length >= (*ctx).out_size {
        return LEXBOR_ACTION_STOP;
    }
    let ref mut fresh41 = *(*ctx).out_buf.offset((*ctx).out_length as isize);
    *fresh41 = &raw mut (*entry).value;
    (*ctx).out_length = (*ctx).out_length.wrapping_add(1 as size_t);
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_get_all(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
    mut out_buf: *mut *mut lexbor_str_t,
    mut out_size: size_t,
) -> size_t {
    let mut ctx: lxb_url_search_params_ctx_t = lxb_url_search_params_ctx_t {
        out_buf: ::core::ptr::null_mut::<*mut lexbor_str_t>(),
        out_length: 0,
        out_size: 0,
    };
    ctx.out_buf = out_buf;
    ctx.out_length = 0 as size_t;
    ctx.out_size = out_size;
    lxb_url_search_params_match(
        search_params,
        name,
        length,
        ::core::ptr::null::<lxb_char_t>(),
        0 as size_t,
        Some(
            lxb_url_search_params_get_all_cb
                as unsafe extern "C" fn(
                    *mut lxb_url_search_params_t,
                    *mut lxb_url_search_entry_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    return ctx.out_length;
}
unsafe extern "C" fn lxb_url_search_params_get_count_cb(
    mut sp: *mut lxb_url_search_params_t,
    mut entry: *mut lxb_url_search_entry_t,
    mut context: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    let mut count: *mut size_t = context as *mut size_t;
    *count = (*count).wrapping_add(1 as size_t);
    return LEXBOR_ACTION_OK;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_get_count(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> size_t {
    let mut count: size_t = 0 as size_t;
    lxb_url_search_params_match(
        search_params,
        name,
        length,
        ::core::ptr::null::<lxb_char_t>(),
        0 as size_t,
        Some(
            lxb_url_search_params_get_count_cb
                as unsafe extern "C" fn(
                    *mut lxb_url_search_params_t,
                    *mut lxb_url_search_entry_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut count as *mut ::core::ffi::c_void,
    );
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_match_entry(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
    mut entry: *mut lxb_url_search_entry_t,
) -> *mut lxb_url_search_entry_t {
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        entry = (*search_params).first;
    }
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        str = &raw mut (*entry).name;
        if (*str).length == name_length
            && memcmp(
                (*str).data as *const ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                name_length,
            ) == 0 as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                str = &raw mut (*entry).value;
                if (*str).length == value_length
                    && memcmp(
                        (*str).data as *const ::core::ffi::c_void,
                        value as *const ::core::ffi::c_void,
                        value_length,
                    ) == 0 as ::core::ffi::c_int
                {
                    return entry;
                }
            } else {
                return entry
            }
        }
        entry = (*entry).next;
    }
    return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_match(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
    mut cb: lxb_url_search_params_match_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut action: lexbor_action_t = LEXBOR_ACTION_OK;
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut next: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    entry = (*search_params).first;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        str = &raw mut (*entry).name;
        next = (*entry).next;
        if (*str).length == name_length
            && memcmp(
                (*str).data as *const ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                name_length,
            ) == 0 as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                str = &raw mut (*entry).value;
                if (*str).length == value_length
                    && memcmp(
                        (*str).data as *const ::core::ffi::c_void,
                        value as *const ::core::ffi::c_void,
                        value_length,
                    ) == 0 as ::core::ffi::c_int
                {
                    action = cb
                        .expect("non-null function pointer")(search_params, entry, ctx);
                    if action as ::core::ffi::c_uint
                        == LEXBOR_ACTION_STOP as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        return;
                    }
                }
            } else {
                action = cb
                    .expect("non-null function pointer")(search_params, entry, ctx);
                if action as ::core::ffi::c_uint
                    == LEXBOR_ACTION_STOP as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    return;
                }
            }
        }
        entry = next;
    }
}
unsafe extern "C" fn lxb_url_search_params_has_cb(
    mut sp: *mut lxb_url_search_params_t,
    mut entry: *mut lxb_url_search_entry_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lexbor_action_t {
    let mut is: *mut bool = ctx as *mut bool;
    *is = true_0 != 0;
    return LEXBOR_ACTION_STOP;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_has(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
) -> bool {
    let mut is: bool = false_0 != 0;
    lxb_url_search_params_match(
        search_params,
        name,
        name_length,
        value,
        value_length,
        Some(
            lxb_url_search_params_has_cb
                as unsafe extern "C" fn(
                    *mut lxb_url_search_params_t,
                    *mut lxb_url_search_entry_t,
                    *mut ::core::ffi::c_void,
                ) -> lexbor_action_t,
        ),
        &raw mut is as *mut ::core::ffi::c_void,
    );
    return is;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_set(
    mut search_params: *mut lxb_url_search_params_t,
    mut name: *const lxb_char_t,
    mut name_length: size_t,
    mut value: *const lxb_char_t,
    mut value_length: size_t,
) -> *mut lxb_url_search_entry_t {
    let mut current_block: u64;
    let mut changed: bool = false;
    let mut status: lxb_status_t = 0;
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    let mut str_name: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    let mut str_value: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    let mut mraw: *mut lexbor_mraw_t = ::core::ptr::null_mut::<lexbor_mraw_t>();
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut next: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut root: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    mraw = (*search_params).mraw;
    entry = (*search_params).first;
    changed = false_0 != 0;
    root = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    loop {
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            current_block = 2838571290723028321;
            break;
        }
        str = &raw mut (*entry).name;
        next = (*entry).next;
        if (*str).length == name_length
            && memcmp(
                (*str).data as *const ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                name_length,
            ) == 0 as ::core::ffi::c_int
        {
            if changed {
                lxb_url_search_params_delete_cb(search_params, entry, NULL);
                entry = next;
                continue;
            } else {
                str_name = (*entry).name;
                str_value = (*entry).value;
                status = lxb_url_search_params_to_str(
                    &raw mut (*entry).name,
                    mraw,
                    name,
                    name_length,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    current_block = 5272064768486493221;
                    break;
                }
                status = lxb_url_search_params_to_str(
                    &raw mut (*entry).value,
                    mraw,
                    value,
                    value_length,
                );
                if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                    lexbor_str_destroy(&raw mut (*entry).name, mraw, false_0 != 0);
                    current_block = 5272064768486493221;
                    break;
                } else {
                    lexbor_str_destroy(&raw mut str_name, mraw, false_0 != 0);
                    lexbor_str_destroy(&raw mut str_value, mraw, false_0 != 0);
                    changed = true_0 != 0;
                    root = entry;
                }
            }
        }
        entry = next;
    }
    match current_block {
        5272064768486493221 => {
            (*entry).name = str_name;
            (*entry).value = str_value;
            return ::core::ptr::null_mut::<lxb_url_search_entry_t>();
        }
        _ => {
            if !changed {
                return lxb_url_search_params_append(
                    search_params,
                    name,
                    name_length,
                    value,
                    value_length,
                );
            }
            return root;
        }
    };
}
#[inline]
unsafe extern "C" fn lxb_url_search_params_compare(
    mut first: *mut lxb_url_search_entry_t,
    mut second: *mut lxb_url_search_entry_t,
) -> ::core::ffi::c_int {
    return strcmp(
        (*first).name.data as *const ::core::ffi::c_char,
        (*second).name.data as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_sort(
    mut search_params: *mut lxb_url_search_params_t,
) {
    let mut root: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut new_root: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut node: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut current: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    root = (*search_params).first;
    if php_zend_type_core::ptr_is_absent(root.is_null()) {
        return;
    }
    node = root;
    root = (*root).next;
    (*node).next = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    new_root = node;
    while php_zend_type_core::ptr_is_present(root.is_null()) {
        node = root;
        root = (*root).next;
        if lxb_url_search_params_compare(node, new_root) < 0 as ::core::ffi::c_int {
            (*node).next = new_root;
            (*new_root).prev = node;
            new_root = node;
        } else {
            current = new_root;
            while php_zend_type_core::ptr_is_present((*current).next.is_null())
                && lxb_url_search_params_compare(node, (*current).next)
                    >= 0 as ::core::ffi::c_int
            {
                current = (*current).next;
            }
            (*node).next = (*current).next;
            if php_zend_type_core::ptr_is_present((*current).next.is_null()) {
                (*(*current).next).prev = node;
            }
            (*current).next = node;
            (*node).prev = current;
        }
    }
    (*new_root).prev = ::core::ptr::null_mut::<lxb_url_search_entry_t>();
    (*search_params).first = new_root;
    (*search_params).last = if php_zend_type_core::ptr_is_present((*node).next.is_null()) { (*node).next } else { node };
}
unsafe extern "C" fn lxb_url_search_params_length(
    mut str: *const lexbor_str_t,
) -> size_t {
    let mut length: size_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = (*str).data;
    end = p.offset((*str).length as isize);
    length = (*str).length;
    while p < end {
        let fresh50 = p;
        p = p.offset(1);
        if php_zend_type_core::flags_any_set(lxb_url_map[*fresh50 as usize] as ::core::ffi::c_int, LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int)
        {
            length = length.wrapping_add(2 as size_t);
        }
    }
    return length;
}
unsafe extern "C" fn lxb_url_search_params_to_buf(
    mut str: *const lexbor_str_t,
    mut buf: *mut lxb_char_t,
) -> *mut lxb_char_t {
    let mut c: lxb_char_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = (*str).data;
    end = p.offset((*str).length as isize);
    while p < end {
        c = *p;
        if c as ::core::ffi::c_int == ' ' as i32 {
            let fresh45 = buf;
            buf = buf.offset(1);
            *fresh45 = '+' as i32 as lxb_char_t;
        } else if php_zend_type_core::flags_any_set(lxb_url_map[c as usize] as ::core::ffi::c_int, LXB_URL_MAP_X_WWW_FORM as ::core::ffi::c_int)
        {
            let fresh46 = buf;
            buf = buf.offset(1);
            *fresh46 = '%' as i32 as lxb_char_t;
            let fresh47 = buf;
            buf = buf.offset(1);
            *fresh47 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                .offset(0 as ::core::ffi::c_int as isize) as lxb_char_t;
            let fresh48 = buf;
            buf = buf.offset(1);
            *fresh48 = *lexbor_str_res_char_to_two_hex_value[c as usize]
                .offset(1 as ::core::ffi::c_int as isize) as lxb_char_t;
        } else {
            let fresh49 = buf;
            buf = buf.offset(1);
            *fresh49 = c;
        }
        p = p.offset(1 as ::core::ffi::c_int as isize);
    }
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_url_search_params_serialize(
    mut search_params: *mut lxb_url_search_params_t,
    mut cb: lexbor_callback_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut entry: *mut lxb_url_search_entry_t = ::core::ptr::null_mut::<
        lxb_url_search_entry_t,
    >();
    let mut buf: [lxb_char_t; 1024] = [0; 1024];
    entry = (*search_params).first;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        buf[0 as ::core::ffi::c_int as usize] = '\0' as i32 as lxb_char_t;
        return cb
            .expect(
                "non-null function pointer",
            )(&raw mut buf as *mut lxb_char_t, 0 as size_t, ctx);
    }
    length = 0 as size_t;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        length = length
            .wrapping_add(lxb_url_search_params_length(&raw mut (*entry).name));
        length = length
            .wrapping_add(lxb_url_search_params_length(&raw mut (*entry).value));
        length = length.wrapping_add(2 as size_t);
        entry = (*entry).next;
    }
    if length < ::core::mem::size_of::<[lxb_char_t; 1024]>() as usize {
        p = &raw mut buf as *mut lxb_char_t;
    } else {
        p = lexbor_malloc(length) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    begin = p;
    entry = (*search_params).first;
    p = lxb_url_search_params_to_buf(&raw mut (*entry).name, p);
    let fresh42 = p;
    p = p.offset(1);
    *fresh42 = '=' as i32 as lxb_char_t;
    p = lxb_url_search_params_to_buf(&raw mut (*entry).value, p);
    entry = (*entry).next;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        let fresh43 = p;
        p = p.offset(1);
        *fresh43 = '&' as i32 as lxb_char_t;
        p = lxb_url_search_params_to_buf(&raw mut (*entry).name, p);
        let fresh44 = p;
        p = p.offset(1);
        *fresh44 = '=' as i32 as lxb_char_t;
        p = lxb_url_search_params_to_buf(&raw mut (*entry).value, p);
        entry = (*entry).next;
    }
    *p = '\0' as i32 as lxb_char_t;
    status = cb
        .expect(
            "non-null function pointer",
        )(begin, p.offset_from(begin) as ::core::ffi::c_long as size_t, ctx);
    if &raw mut buf as *mut lxb_char_t != begin {
        lexbor_free(begin as *mut ::core::ffi::c_void);
    }
    return status;
}
pub const LEXBOR_SWAR_ONES: size_t = (!(0 as ::core::ffi::c_int as size_t))
    .wrapping_div(0xff as size_t);
pub const LEXBOR_SWAR_IS_LITTLE_ENDIAN: ::core::ffi::c_uchar = 1;
#[inline]
unsafe extern "C" fn lexbor_swar_seek3(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut c1: lxb_char_t,
    mut c2: lxb_char_t,
    mut c3: lxb_char_t,
) -> *const lxb_char_t {
    let mut bytes: size_t = 0;
    let mut matches: size_t = 0;
    let mut t1: size_t = 0;
    let mut t2: size_t = 0;
    let mut t3: size_t = 0;
    if php_zend_type_core::value_is_nonzero(LEXBOR_SWAR_IS_LITTLE_ENDIAN) {
        while data.offset(::core::mem::size_of::<size_t>() as usize as isize) <= end {
            memcpy(
                &raw mut bytes as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                ::core::mem::size_of::<size_t>() as size_t,
            );
            t1 = bytes ^ LEXBOR_SWAR_ONES.wrapping_mul(c1 as size_t);
            t2 = bytes ^ LEXBOR_SWAR_ONES.wrapping_mul(c2 as size_t);
            t3 = bytes ^ LEXBOR_SWAR_ONES.wrapping_mul(c3 as size_t);
            matches = t1.wrapping_sub(LEXBOR_SWAR_ONES) & !t1
                & LEXBOR_SWAR_ONES.wrapping_mul(0x80 as size_t)
                | t2.wrapping_sub(LEXBOR_SWAR_ONES) & !t2
                    & LEXBOR_SWAR_ONES.wrapping_mul(0x80 as size_t)
                | t3.wrapping_sub(LEXBOR_SWAR_ONES) & !t3
                    & LEXBOR_SWAR_ONES.wrapping_mul(0x80 as size_t);
            if php_zend_type_core::value_is_nonzero(matches) {
                data = data
                    .offset(
                        ((matches.wrapping_sub(1 as size_t) & LEXBOR_SWAR_ONES)
                            .wrapping_mul(LEXBOR_SWAR_ONES)
                            >> (::core::mem::size_of::<size_t>() as usize)
                                .wrapping_mul(8 as usize)
                                .wrapping_sub(8 as usize))
                            .wrapping_sub(1 as size_t) as isize,
                    );
                break;
            } else {
                data = data.offset(::core::mem::size_of::<size_t>() as usize as isize);
            }
        }
    }
    return data;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: ::core::ffi::c_ulong =
    ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    mp_str = lexbor_str_t {
        data: b"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lh_str = lexbor_str_t {
        data: b"localhost\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    esc_str = lexbor_str_t {
        data: b"%26%23\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_url_scheme_res = [
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 0 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE__UNDEF,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"#unknown\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 0 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE__UNKNOWN,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"http\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 80 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_HTTP,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"https\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 443 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_HTTPS,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"ws\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 80 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_WS,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"wss\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 443 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_WSS,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"ftp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 21 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_FTP,
        },
        lxb_url_scheme_data_t {
            name: lexbor_str_t {
                data: b"file\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            port: 0 as uint16_t,
            type_0: LXB_URL_SCHEMEL_TYPE_FILE,
        },
    ];
    lxb_url_scheme_length = (::core::mem::size_of::<[lxb_url_scheme_data_t; 8]>()
        as size_t)
        .wrapping_div(::core::mem::size_of::<lxb_url_scheme_data_t>() as size_t);
    colon_str = lexbor_str_t {
        data: b":\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    dsol_str = lexbor_str_t {
        data: b"//\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    at_str = lexbor_str_t {
        data: b"@\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    dt_str = lexbor_str_t {
        data: b"/.\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    qm_str = lexbor_str_t {
        data: b"?\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    hs_str = lexbor_str_t {
        data: b"#\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    ob_str = lexbor_str_t {
        data: b"[\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    cb_str = lexbor_str_t {
        data: b"]\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
