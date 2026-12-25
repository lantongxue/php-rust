extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lxb_unicode_normalizer_init(
        uc: *mut lxb_unicode_normalizer_t,
        form: lxb_unicode_form_t,
    ) -> lxb_status_t;
    fn lxb_unicode_normalizer_clean(uc: *mut lxb_unicode_normalizer_t);
    fn lxb_unicode_normalizer_destroy(
        uc: *mut lxb_unicode_normalizer_t,
        self_destroy: bool,
    ) -> *mut lxb_unicode_normalizer_t;
    fn lxb_unicode_normalize_cp(
        uc: *mut lxb_unicode_normalizer_t,
        cps: *const lxb_codepoint_t,
        length: size_t,
        cb: lexbor_serialize_cb_cp_f,
        ctx: *mut ::core::ffi::c_void,
        is_last: bool,
    ) -> lxb_status_t;
    fn lxb_unicode_quick_check_cp(
        uc: *mut lxb_unicode_normalizer_t,
        cps: *const lxb_codepoint_t,
        length: size_t,
        is_last: bool,
    ) -> bool;
    fn lxb_unicode_idna_type(cp: lxb_codepoint_t) -> lxb_unicode_idna_type_t;
    fn lxb_unicode_idna_entry_by_cp(
        cp: lxb_codepoint_t,
    ) -> *const lxb_unicode_idna_entry_t;
    fn lxb_unicode_idna_map(
        entry: *const lxb_unicode_idna_entry_t,
        out_length: *mut size_t,
    ) -> *const lxb_codepoint_t;
    fn lxb_punycode_encode_cp(
        cps: *const lxb_codepoint_t,
        length: size_t,
        cb: lxb_punycode_encode_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_punycode_decode_cp(
        data: *const lxb_codepoint_t,
        length: size_t,
        cb: lexbor_serialize_cb_cp_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_utf_8_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_utf_8_length(cp: lxb_codepoint_t) -> int8_t;
    fn lxb_encoding_decode_valid_utf_8_single(
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type lxb_codepoint_t = uint32_t;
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
pub type lexbor_serialize_cb_cp_f = Option<
    unsafe extern "C" fn(
        *const lxb_codepoint_t,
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
pub type lxb_unicode_quick_type_t = uint8_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_UNICODE_IDNA_VALID: C2RustUnnamed_0 = 5;
pub const LXB_UNICODE_IDNA_MAPPED: C2RustUnnamed_0 = 4;
pub const LXB_UNICODE_IDNA_IGNORED: C2RustUnnamed_0 = 3;
pub const LXB_UNICODE_IDNA_DISALLOWED: C2RustUnnamed_0 = 2;
pub const LXB_UNICODE_IDNA_DEVIATION: C2RustUnnamed_0 = 1;
pub const LXB_UNICODE_IDNA__UNDEF: C2RustUnnamed_0 = 0;
pub type lxb_unicode_idna_type_t = uint8_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_idna_entry_t {
    pub type_0: lxb_unicode_idna_type_t,
    pub length: uint8_t,
    pub index: uint16_t,
}
pub type lxb_unicode_idna_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_codepoint_t,
        size_t,
        *mut ::core::ffi::c_void,
        lxb_status_t,
    ) -> lxb_status_t,
>;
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
pub type lxb_unicode_form_t = ::core::ffi::c_uint;
pub const LXB_UNICODE_NFKD: lxb_unicode_form_t = 3;
pub const LXB_UNICODE_NFKC: lxb_unicode_form_t = 2;
pub const LXB_UNICODE_NFD: lxb_unicode_form_t = 1;
pub const LXB_UNICODE_NFC: lxb_unicode_form_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_idna_ctx_t {
    pub cb: lxb_unicode_idna_cb_f,
    pub context: *mut ::core::ffi::c_void,
    pub flags: lxb_unicode_idna_flag_t,
}
pub const LXB_ENCODING_DECODE_ERROR: C2RustUnnamed_2 = 2097151;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_idna_ascii_ctx_t {
    pub buffer: [lxb_char_t; 4096],
    pub p: *mut lxb_char_t,
    pub buf: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub flags: lxb_unicode_idna_flag_t,
}
pub const LXB_ENCODING_DECODE_MAX_CODEPOINT: C2RustUnnamed_2 = 1114111;
pub type lxb_punycode_encode_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> lxb_status_t,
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
pub type lxb_encoding_data_t = lxb_encoding_data;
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
    pub u: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub utf_8: lxb_encoding_ctx_utf_8_t,
    pub gb18030: lxb_encoding_ctx_gb18030_t,
    pub lead: ::core::ffi::c_uint,
    pub euc_jp: lxb_encoding_ctx_euc_jp_t,
    pub iso_2022_jp: lxb_encoding_ctx_2022_jp_t,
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
pub struct lxb_encoding_ctx_euc_jp_t {
    pub lead: lxb_char_t,
    pub is_jis0212: bool,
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
pub struct lxb_encoding_ctx_utf_8_t {
    pub need: ::core::ffi::c_uint,
    pub lower: lxb_char_t,
    pub upper: lxb_char_t,
}
pub type lxb_encoding_encode_single_f = Option<
    unsafe extern "C" fn(
        *mut lxb_encoding_encode_t,
        *mut *mut lxb_char_t,
        *const lxb_char_t,
        lxb_codepoint_t,
    ) -> int8_t,
>;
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
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_CONTINUE: C2RustUnnamed_2 = 3145727;
static mut prefix: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn lxb_unicode_flush_count_set(
    mut uc: *mut lxb_unicode_normalizer_t,
    mut count: size_t,
) {
    (*uc).flush_cp = count;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_create() -> *mut lxb_unicode_idna_t {
    return lexbor_malloc(::core::mem::size_of::<lxb_unicode_idna_t>() as size_t)
        as *mut lxb_unicode_idna_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_init(
    mut idna: *mut lxb_unicode_idna_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(idna.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_unicode_normalizer_init(&raw mut (*idna).normalizer, LXB_UNICODE_NFC);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_clean(mut idna: *mut lxb_unicode_idna_t) {
    lxb_unicode_normalizer_clean(&raw mut (*idna).normalizer);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_destroy(
    mut idna: *mut lxb_unicode_idna_t,
    mut self_destroy: bool,
) -> *mut lxb_unicode_idna_t {
    if php_zend_type_core::ptr_is_absent(idna.is_null()) {
        return ::core::ptr::null_mut::<lxb_unicode_idna_t>();
    }
    lxb_unicode_normalizer_destroy(&raw mut (*idna).normalizer, false_0 != 0);
    if self_destroy {
        return lexbor_free(idna as *mut ::core::ffi::c_void) as *mut lxb_unicode_idna_t;
    }
    return idna;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_realloc(
    mut buf: *mut lxb_codepoint_t,
    mut buffer: *const lxb_codepoint_t,
    mut buf_p: *mut *mut lxb_codepoint_t,
    mut buf_end: *mut *mut lxb_codepoint_t,
    mut len: size_t,
) -> *mut lxb_codepoint_t {
    let mut nlen: size_t = 0;
    let mut tmp: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    nlen = (((*buf_end).offset_from(buf) as ::core::ffi::c_long
        * 4 as ::core::ffi::c_long) as size_t)
        .wrapping_add(len);
    if buf == buffer as *mut lxb_codepoint_t {
        tmp = lexbor_malloc(
            nlen.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        ) as *mut lxb_codepoint_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_codepoint_t>();
        }
        memcpy(
            tmp as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            ((*buf_p).offset_from(buf) as ::core::ffi::c_long as size_t)
                .wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        );
    } else {
        tmp = lexbor_realloc(
            buf as *mut ::core::ffi::c_void,
            nlen.wrapping_mul(::core::mem::size_of::<lxb_codepoint_t>() as size_t),
        ) as *mut lxb_codepoint_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return lexbor_free(buf as *mut ::core::ffi::c_void) as *mut lxb_codepoint_t;
        }
    }
    *buf_p = tmp.offset((*buf_p).offset_from(buf) as ::core::ffi::c_long as isize);
    *buf_end = tmp.offset(nlen as isize);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_processing(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lxb_unicode_idna_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_processing_body(
        idna,
        data as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_processing_cp(
    mut idna: *mut lxb_unicode_idna_t,
    mut cps: *const lxb_codepoint_t,
    mut length: size_t,
    mut cb: lxb_unicode_idna_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_processing_body(
        idna,
        cps as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        true_0 != 0,
    );
}
unsafe extern "C" fn lxb_unicode_idna_processing_body(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const ::core::ffi::c_void,
    mut len: size_t,
    mut cb: lxb_unicode_idna_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
    mut is_cp: bool,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut need: bool = false;
    let mut i: size_t = 0;
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut buf: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut buf_p: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut buf_end: *mut lxb_codepoint_t = ::core::ptr::null_mut::<lxb_codepoint_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut type_0: lxb_unicode_idna_type_t = 0;
    let mut udata: *const lxb_unicode_idna_entry_t = ::core::ptr::null::<
        lxb_unicode_idna_entry_t,
    >();
    let mut maps: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut context: lxb_unicode_idna_ctx_t = lxb_unicode_idna_ctx_t {
        cb: None,
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        flags: LXB_UNICODE_IDNA_FLAG_UNDEF,
    };
    let mut buffer: [lxb_codepoint_t; 4096] = [0; 4096];
    buf = &raw mut buffer as *mut lxb_codepoint_t;
    buf_p = &raw mut buffer as *mut lxb_codepoint_t;
    buf_end = (&raw mut buffer as *mut lxb_codepoint_t)
        .offset(
            (::core::mem::size_of::<[lxb_codepoint_t; 4096]>() as usize)
                .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize)
                as isize,
        );
    p = data as *const lxb_char_t;
    len = (len as ::core::ffi::c_ulong)
        .wrapping_mul(
            (if php_zend_type_core::value_is_nonzero(is_cp as ::core::ffi::c_int) {
                ::core::mem::size_of::<lxb_codepoint_t>() as usize
            } else {
                1 as usize
            }) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    end = (data as *const lxb_char_t).offset(len as isize);
    loop {
        if !(p < end) {
            current_block = 8180496224585318153;
            break;
        }
        if is_cp {
            cp = *(p as *const lxb_codepoint_t);
            p = (p as *const lxb_codepoint_t).offset(1 as ::core::ffi::c_int as isize)
                as *const lxb_char_t;
        } else {
            cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
            if cp
                > LXB_ENCODING_DECODE_MAX_CODEPOINT as ::core::ffi::c_int
                    as lxb_codepoint_t
            {
                status = LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                    as lxb_status_t;
                current_block = 203044049838383462;
                break;
            }
        }
        type_0 = lxb_unicode_idna_type(cp);
        let mut current_block_31: u64;
        loop {
            match type_0 as ::core::ffi::c_int {
                3 => {
                    current_block_31 = 17184638872671510253;
                    break;
                }
                4 => {
                    udata = lxb_unicode_idna_entry_by_cp(cp);
                    maps = lxb_unicode_idna_map(udata, &raw mut length);
                    if buf_p.offset(length as isize) > buf_end {
                        buf = lxb_unicode_idna_realloc(
                            buf,
                            &raw mut buffer as *mut lxb_codepoint_t,
                            &raw mut buf_p,
                            &raw mut buf_end,
                            length,
                        );
                        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                            return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                as ::core::ffi::c_int as lxb_status_t;
                        }
                    }
                    i = 0 as size_t;
                    while i < length {
                        let fresh0 = buf_p;
                        buf_p = buf_p.offset(1);
                        *fresh0 = *maps.offset(i as isize);
                        i = i.wrapping_add(1);
                    }
                    current_block_31 = 17184638872671510253;
                    break;
                }
                1 => {
                    if flags as ::core::ffi::c_uint & LXB_UNICODE_IDNA_FLAG_TRANSITIONAL_PROCESSING
                            as ::core::ffi::c_int as ::core::ffi::c_uint != 0
                    {
                        type_0 = LXB_UNICODE_IDNA_MAPPED as ::core::ffi::c_int
                            as lxb_unicode_idna_type_t;
                    } else {
                        current_block_31 = 15677630909968573172;
                        break;
                    }
                }
                2 | 5 | _ => {
                    current_block_31 = 15677630909968573172;
                    break;
                }
            }
        }
        match current_block_31 {
            15677630909968573172 => {
                if buf_p >= buf_end {
                    buf = lxb_unicode_idna_realloc(
                        buf,
                        &raw mut buffer as *mut lxb_codepoint_t,
                        &raw mut buf_p,
                        &raw mut buf_end,
                        1 as size_t,
                    );
                    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                }
                let fresh1 = buf_p;
                buf_p = buf_p.offset(1);
                *fresh1 = cp;
            }
            _ => {}
        }
    }
    match current_block {
        8180496224585318153 => {
            context.cb = cb;
            context.context = ctx;
            context.flags = flags;
            need = lxb_unicode_quick_check_cp(
                &raw mut (*idna).normalizer,
                buf,
                buf_p.offset_from(buf) as ::core::ffi::c_long as size_t,
                true_0 != 0,
            );
            if need {
                lxb_unicode_flush_count_set(
                    &raw mut (*idna).normalizer,
                    UINT32_MAX as size_t,
                );
                status = lxb_unicode_normalize_cp(
                    &raw mut (*idna).normalizer,
                    buf,
                    buf_p.offset_from(buf) as ::core::ffi::c_long as size_t,
                    Some(
                        lxb_unicode_idna_norm_c_cb
                            as unsafe extern "C" fn(
                                *const lxb_codepoint_t,
                                size_t,
                                *mut ::core::ffi::c_void,
                            ) -> lxb_status_t,
                    ),
                    &raw mut context as *mut ::core::ffi::c_void,
                    true_0 != 0,
                );
            } else {
                status = lxb_unicode_idna_norm_c_cb(
                    buf,
                    buf_p.offset_from(buf) as ::core::ffi::c_long as size_t,
                    &raw mut context as *mut ::core::ffi::c_void,
                );
            }
        }
        _ => {}
    }
    if buf != &raw mut buffer as *mut lxb_codepoint_t {
        lexbor_free(buf as *mut ::core::ffi::c_void);
    }
    return status;
}
unsafe extern "C" fn lxb_unicode_idna_norm_c_cb(
    mut cps: *const lxb_codepoint_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut context: *mut lxb_unicode_idna_ctx_t = ctx as *mut lxb_unicode_idna_ctx_t;
    let mut p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    p = cps;
    end = cps.offset(len as isize);
    while p < end {
        if *p == 0x2e as lxb_codepoint_t {
            status = lxb_unicode_idna_norm_c_send(cps, p, context);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            cps = p.offset(1 as ::core::ffi::c_int as isize);
        }
        p = p.offset(1 as ::core::ffi::c_int as isize);
    }
    if p > cps
        || len >= 1 as size_t
            && *p.offset(-(1 as ::core::ffi::c_int) as isize)
                == '.' as i32 as lxb_codepoint_t
    {
        return lxb_unicode_idna_norm_c_send(cps, p, context);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_unicode_idna_norm_c_send(
    mut cps: *const lxb_codepoint_t,
    mut p: *const lxb_codepoint_t,
    mut context: *mut lxb_unicode_idna_ctx_t,
) -> lxb_status_t {
    let mut cr: bool = false;
    let mut status: lxb_status_t = 0;
    if p.offset_from(cps) as ::core::ffi::c_long >= 4 as ::core::ffi::c_long
        && (*cps.offset(0 as ::core::ffi::c_int as isize) == 0x78 as lxb_codepoint_t
            || *cps.offset(0 as ::core::ffi::c_int as isize) == 0x58 as lxb_codepoint_t)
        && (*cps.offset(1 as ::core::ffi::c_int as isize) == 0x6e as lxb_codepoint_t
            || *cps.offset(1 as ::core::ffi::c_int as isize) == 0x4e as lxb_codepoint_t)
        && *cps.offset(2 as ::core::ffi::c_int as isize) == 0x2d as lxb_codepoint_t
        && *cps.offset(3 as ::core::ffi::c_int as isize) == 0x2d as lxb_codepoint_t
    {
        cps = cps.offset(4 as ::core::ffi::c_int as isize);
        status = lxb_punycode_decode_cp(
            cps,
            p.offset_from(cps) as ::core::ffi::c_long as size_t,
            Some(
                lxb_unicode_idna_punycode_cb
                    as unsafe extern "C" fn(
                        *const lxb_codepoint_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            context as *mut ::core::ffi::c_void,
        );
        if status == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        cps = cps.offset(-(4 as ::core::ffi::c_int as isize));
    } else {
        status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    cr = lxb_unicode_idna_validity_criteria_cp(
        cps,
        p.offset_from(cps) as ::core::ffi::c_long as size_t,
        (*context).flags,
    );
    if !cr {
        return LXB_STATUS_ERROR_UNEXPECTED_RESULT as ::core::ffi::c_int as lxb_status_t;
    }
    return (*context)
        .cb
        .expect(
            "non-null function pointer",
        )(
        cps,
        p.offset_from(cps) as ::core::ffi::c_long as size_t,
        (*context).context,
        status,
    );
}
unsafe extern "C" fn lxb_unicode_idna_punycode_cb(
    mut cps: *const lxb_codepoint_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut cr: bool = false;
    let mut context: *mut lxb_unicode_idna_ctx_t = ctx as *mut lxb_unicode_idna_ctx_t;
    let mut asc: *mut lxb_unicode_idna_ascii_ctx_t = (*context).context
        as *mut lxb_unicode_idna_ascii_ctx_t;
    cr = lxb_unicode_idna_validity_criteria_cp(cps, len, (*asc).flags);
    if !cr {
        return LXB_STATUS_ERROR_UNEXPECTED_RESULT as ::core::ffi::c_int as lxb_status_t;
    }
    return (*context)
        .cb
        .expect(
            "non-null function pointer",
        )(
        cps,
        len,
        (*context).context,
        LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_to_ascii(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_to_ascii_body(
        idna,
        data as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_to_ascii_cp(
    mut idna: *mut lxb_unicode_idna_t,
    mut cps: *const lxb_codepoint_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_to_ascii_body(
        idna,
        cps as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        true_0 != 0,
    );
}
unsafe extern "C" fn lxb_unicode_idna_to_ascii_body(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const ::core::ffi::c_void,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
    mut is_cp: bool,
) -> lxb_status_t {
    let mut len: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut context: lxb_unicode_idna_ascii_ctx_t = lxb_unicode_idna_ascii_ctx_t {
        buffer: [0; 4096],
        p: ::core::ptr::null_mut::<lxb_char_t>(),
        buf: ::core::ptr::null_mut::<lxb_char_t>(),
        end: ::core::ptr::null::<lxb_char_t>(),
        flags: LXB_UNICODE_IDNA_FLAG_UNDEF,
    };
    context.p = &raw mut context.buffer as *mut lxb_char_t;
    context.buf = &raw mut context.buffer as *mut lxb_char_t;
    context.end = context
        .buf
        .offset(::core::mem::size_of::<[lxb_char_t; 4096]>() as usize as isize);
    context.flags = flags;
    if !is_cp {
        status = lxb_unicode_idna_processing(
            idna,
            data as *const lxb_char_t,
            length,
            Some(
                lxb_unicode_idna_to_ascii_cb
                    as unsafe extern "C" fn(
                        *const lxb_codepoint_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                        lxb_status_t,
                    ) -> lxb_status_t,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
            flags,
        );
    } else {
        status = lxb_unicode_idna_processing_cp(
            idna,
            data as *const lxb_codepoint_t,
            length,
            Some(
                lxb_unicode_idna_to_ascii_cb
                    as unsafe extern "C" fn(
                        *const lxb_codepoint_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                        lxb_status_t,
                    ) -> lxb_status_t,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
            flags,
        );
    }
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        if context.p > context.buf {
            context.p = context.p.offset(-(1 as ::core::ffi::c_int as isize));
        }
        len = context.p.offset_from(context.buf) as ::core::ffi::c_long as size_t;
        status = cb.expect("non-null function pointer")(context.buf, len, ctx);
    }
    if context.buf != &raw mut context.buffer as *mut lxb_char_t {
        lexbor_free(context.buf as *mut ::core::ffi::c_void);
    }
    return status;
}
unsafe extern "C" fn lxb_unicode_idna_to_ascii_cb(
    mut part: *const lxb_codepoint_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut status: lxb_status_t,
) -> lxb_status_t {
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lxb_punycode_encode_cp(
        part,
        len,
        Some(
            lxb_unicode_idna_ascii_puny_cb
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                    bool,
                ) -> lxb_status_t,
        ),
        ctx,
    );
}
unsafe extern "C" fn lxb_unicode_idna_ascii_puny_cb(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut unchanged: bool,
) -> lxb_status_t {
    let mut nlen: size_t = 0;
    let mut tmp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut asc: *mut lxb_unicode_idna_ascii_ctx_t = ctx
        as *mut lxb_unicode_idna_ascii_ctx_t;
    if (*asc).p.offset(length as isize).offset(6 as ::core::ffi::c_int as isize)
        > (*asc).end as *mut lxb_char_t
    {
        nlen = (((*asc).end.offset_from((*asc).buf) as ::core::ffi::c_long
            * 4 as ::core::ffi::c_long) as size_t)
            .wrapping_add(length)
            .wrapping_add(6 as size_t);
        if (*asc).buf == &raw mut (*asc).buffer as *mut lxb_char_t {
            tmp = lexbor_malloc(nlen) as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            memcpy(
                tmp as *mut ::core::ffi::c_void,
                (*asc).buf as *const ::core::ffi::c_void,
                (*asc).p.offset_from((*asc).buf) as ::core::ffi::c_long as size_t,
            );
        } else {
            tmp = lexbor_realloc((*asc).buf as *mut ::core::ffi::c_void, nlen)
                as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
        (*asc).p = tmp
            .offset((*asc).p.offset_from((*asc).buf) as ::core::ffi::c_long as isize);
        (*asc).buf = tmp;
        (*asc).end = tmp.offset(nlen as isize);
    }
    if !unchanged {
        memcpy(
            (*asc).p as *mut ::core::ffi::c_void,
            prefix.data as *const ::core::ffi::c_void,
            prefix.length,
        );
        (*asc).p = (*asc).p.offset(4 as ::core::ffi::c_int as isize);
    }
    memcpy(
        (*asc).p as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        length,
    );
    (*asc).p = (*asc).p.offset(length as isize);
    let fresh2 = (*asc).p;
    (*asc).p = (*asc).p.offset(1);
    *fresh2 = '.' as i32 as lxb_char_t;
    *(*asc).p = 0 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_validity_criteria(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut flags: lxb_unicode_idna_flag_t,
) -> bool {
    return lxb_unicode_idna_validity_criteria_h(
        data as *const ::core::ffi::c_void,
        length,
        flags,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_validity_criteria_cp(
    mut data: *const lxb_codepoint_t,
    mut length: size_t,
    mut flags: lxb_unicode_idna_flag_t,
) -> bool {
    return lxb_unicode_idna_validity_criteria_h(
        data as *const ::core::ffi::c_void,
        length,
        flags,
        true_0 != 0,
    );
}
unsafe extern "C" fn lxb_unicode_idna_validity_criteria_h(
    mut data: *const ::core::ffi::c_void,
    mut length: size_t,
    mut flags: lxb_unicode_idna_flag_t,
    mut is_cp: bool,
) -> bool {
    let mut len: size_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut cps: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut type_0: lxb_unicode_idna_type_t = 0;
    p = data as *const lxb_char_t;
    len = length
        .wrapping_mul(
            (if php_zend_type_core::value_is_nonzero(is_cp as ::core::ffi::c_int) {
                ::core::mem::size_of::<lxb_codepoint_t>() as size_t
            } else {
                1 as size_t
            }),
        );
    end = (data as *const lxb_char_t).offset(len as isize);
    if flags as ::core::ffi::c_uint & LXB_UNICODE_IDNA_FLAG_CHECK_HYPHENS as ::core::ffi::c_int
            as ::core::ffi::c_uint != 0
    {
        if is_cp {
            cps = data as *const lxb_codepoint_t;
            if length > 4 as size_t {
                if *cps.offset(3 as ::core::ffi::c_int as isize)
                    == 0x2d as lxb_codepoint_t
                    || *cps.offset(4 as ::core::ffi::c_int as isize)
                        == 0x2d as lxb_codepoint_t
                {
                    return false_0 != 0;
                }
            }
            if length >= 1 as size_t {
                if *cps.offset(0 as ::core::ffi::c_int as isize)
                    == 0x2d as lxb_codepoint_t
                    || *cps.offset(length.wrapping_sub(1 as size_t) as isize)
                        == 0x2d as lxb_codepoint_t
                {
                    return false_0 != 0;
                }
            }
        } else {
            if length > 4 as size_t {
                if *p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0x2d as ::core::ffi::c_int
                    || *p.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 0x2d as ::core::ffi::c_int
                {
                    return false_0 != 0;
                }
            }
            if length >= 1 as size_t {
                if *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0x2d as ::core::ffi::c_int
                    || *p.offset(-(1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int == 0x2d as ::core::ffi::c_int
                {
                    return false_0 != 0;
                }
            }
        }
    } else if length >= 4 as size_t {
        if is_cp {
            cps = data as *const lxb_codepoint_t;
            if (*cps.offset(0 as ::core::ffi::c_int as isize) == 0x78 as lxb_codepoint_t
                || *cps.offset(0 as ::core::ffi::c_int as isize)
                    == 0x58 as lxb_codepoint_t)
                && (*cps.offset(1 as ::core::ffi::c_int as isize)
                    == 0x6e as lxb_codepoint_t
                    || *cps.offset(1 as ::core::ffi::c_int as isize)
                        == 0x4e as lxb_codepoint_t)
                && *cps.offset(2 as ::core::ffi::c_int as isize)
                    == 0x2d as lxb_codepoint_t
                && *cps.offset(3 as ::core::ffi::c_int as isize)
                    == 0x2d as lxb_codepoint_t
            {
                return false_0 != 0;
            }
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0x78 as ::core::ffi::c_int
            || *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x58 as ::core::ffi::c_int)
            && (*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x6e as ::core::ffi::c_int
                || *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0x4e as ::core::ffi::c_int)
            && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x2d as ::core::ffi::c_int
            && *p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x2d as ::core::ffi::c_int
        {
            return false_0 != 0
        }
    }
    while p < end {
        if !is_cp {
            cp = lxb_encoding_decode_valid_utf_8_single(&raw mut p, end);
            if cp == LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t {
                return false_0 != 0;
            }
        } else {
            cp = *(p as *const lxb_codepoint_t);
            p = (p as *const lxb_codepoint_t).offset(1 as ::core::ffi::c_int as isize)
                as *const lxb_char_t;
        }
        if cp == 0x2e as lxb_codepoint_t {
            return false_0 != 0;
        }
        type_0 = lxb_unicode_idna_type(cp);
        let mut current_block_54: u64;
        match type_0 as ::core::ffi::c_int {
            5 => {
                current_block_54 = 12497913735442871383;
            }
            1 => {
                if flags as ::core::ffi::c_uint & LXB_UNICODE_IDNA_FLAG_TRANSITIONAL_PROCESSING as ::core::ffi::c_int
                        as ::core::ffi::c_uint == 0
                {
                    current_block_54 = 12497913735442871383;
                } else {
                    current_block_54 = 8627222238459850899;
                }
            }
            2 | 3 | 4 | _ => {
                current_block_54 = 8627222238459850899;
            }
        }
        match current_block_54 {
            8627222238459850899 => return false_0 != 0,
            _ => {}
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_to_unicode(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_to_unicode_body(
        idna,
        data as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        false_0 != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_unicode_idna_to_unicode_cp(
    mut idna: *mut lxb_unicode_idna_t,
    mut cps: *const lxb_codepoint_t,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
) -> lxb_status_t {
    return lxb_unicode_idna_to_unicode_body(
        idna,
        cps as *const ::core::ffi::c_void,
        length,
        cb,
        ctx,
        flags,
        true_0 != 0,
    );
}
unsafe extern "C" fn lxb_unicode_idna_to_unicode_body(
    mut idna: *mut lxb_unicode_idna_t,
    mut data: *const ::core::ffi::c_void,
    mut length: size_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut flags: lxb_unicode_idna_flag_t,
    mut is_cp: bool,
) -> lxb_status_t {
    let mut len: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut context: lxb_unicode_idna_ascii_ctx_t = lxb_unicode_idna_ascii_ctx_t {
        buffer: [0; 4096],
        p: ::core::ptr::null_mut::<lxb_char_t>(),
        buf: ::core::ptr::null_mut::<lxb_char_t>(),
        end: ::core::ptr::null::<lxb_char_t>(),
        flags: LXB_UNICODE_IDNA_FLAG_UNDEF,
    };
    context.p = &raw mut context.buffer as *mut lxb_char_t;
    context.buf = &raw mut context.buffer as *mut lxb_char_t;
    context.end = context
        .buf
        .offset(::core::mem::size_of::<[lxb_char_t; 4096]>() as usize as isize);
    context.flags = flags;
    if !is_cp {
        status = lxb_unicode_idna_processing(
            idna,
            data as *const lxb_char_t,
            length,
            Some(
                lxb_unicode_idna_to_unicode_cb
                    as unsafe extern "C" fn(
                        *const lxb_codepoint_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                        lxb_status_t,
                    ) -> lxb_status_t,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
            flags,
        );
    } else {
        status = lxb_unicode_idna_processing_cp(
            idna,
            data as *const lxb_codepoint_t,
            length,
            Some(
                lxb_unicode_idna_to_unicode_cb
                    as unsafe extern "C" fn(
                        *const lxb_codepoint_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                        lxb_status_t,
                    ) -> lxb_status_t,
            ),
            &raw mut context as *mut ::core::ffi::c_void,
            flags,
        );
    }
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        if context.p > context.buf {
            context.p = context.p.offset(-(1 as ::core::ffi::c_int as isize));
        }
        len = context.p.offset_from(context.buf) as ::core::ffi::c_long as size_t;
        status = cb.expect("non-null function pointer")(context.buf, len, ctx);
    }
    if context.buf != &raw mut context.buffer as *mut lxb_char_t {
        lexbor_free(context.buf as *mut ::core::ffi::c_void);
    }
    return status;
}
unsafe extern "C" fn lxb_unicode_idna_to_unicode_cb(
    mut part: *const lxb_codepoint_t,
    mut len: size_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut status: lxb_status_t,
) -> lxb_status_t {
    let mut res: int8_t = 0;
    let mut length: size_t = 0;
    let mut nlen: size_t = 0;
    let mut tmp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut p: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut end: *const lxb_codepoint_t = ::core::ptr::null::<lxb_codepoint_t>();
    let mut asc: *mut lxb_unicode_idna_ascii_ctx_t = ctx
        as *mut lxb_unicode_idna_ascii_ctx_t;
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    p = part;
    end = part.offset(len as isize);
    length = 0 as size_t;
    while p < end {
        let fresh3 = p;
        p = p.offset(1);
        res = lxb_encoding_encode_utf_8_length(*fresh3);
        if php_zend_type_core::value_is_zero(res as ::core::ffi::c_int) {
            return LXB_STATUS_ERROR_UNEXPECTED_DATA as ::core::ffi::c_int
                as lxb_status_t;
        }
        length = length.wrapping_add(res as size_t);
    }
    if (*asc).p.offset(length as isize).offset(2 as ::core::ffi::c_int as isize)
        > (*asc).end as *mut lxb_char_t
    {
        nlen = (((*asc).end.offset_from((*asc).buf) as ::core::ffi::c_long
            * 4 as ::core::ffi::c_long) as size_t)
            .wrapping_add(length)
            .wrapping_add(2 as size_t);
        if (*asc).buf == &raw mut (*asc).buffer as *mut lxb_char_t {
            tmp = lexbor_malloc(nlen) as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
            memcpy(
                tmp as *mut ::core::ffi::c_void,
                (*asc).buf as *const ::core::ffi::c_void,
                (*asc).p.offset_from((*asc).buf) as ::core::ffi::c_long as size_t,
            );
        } else {
            tmp = lexbor_realloc((*asc).buf as *mut ::core::ffi::c_void, nlen)
                as *mut lxb_char_t;
            if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
                return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                    as lxb_status_t;
            }
        }
        (*asc).p = tmp
            .offset((*asc).p.offset_from((*asc).buf) as ::core::ffi::c_long as isize);
        (*asc).buf = tmp;
        (*asc).end = tmp.offset(nlen as isize);
    }
    p = part;
    while p < end {
        let fresh4 = p;
        p = p.offset(1);
        lxb_encoding_encode_utf_8_single(
            ::core::ptr::null_mut::<lxb_encoding_encode_t>(),
            &raw mut (*asc).p,
            (*asc).end,
            *fresh4,
        );
    }
    let fresh5 = (*asc).p;
    (*asc).p = (*asc).p.offset(1);
    *fresh5 = '.' as i32 as lxb_char_t;
    *(*asc).p = 0 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn run_static_initializers() {
    prefix = lexbor_str_t {
        data: b"xn--\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
