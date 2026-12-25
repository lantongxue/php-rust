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
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
    static lxb_encoding_res_map: [lxb_encoding_data_t; 43];
    static lxb_encoding_res_shs_entities: [lexbor_shs_entry_t; 220];
    fn lxb_encoding_encode_iso_2022_jp_eof(
        ctx: *mut lxb_encoding_encode_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_2022_jp_eof_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
    ) -> int8_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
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
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_2022_JP_UNSET: C2RustUnnamed_0 = 7;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE: C2RustUnnamed_0 = 6;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE_START: C2RustUnnamed_0 = 5;
pub const LXB_ENCODING_DECODE_2022_JP_TRAIL: C2RustUnnamed_0 = 4;
pub const LXB_ENCODING_DECODE_2022_JP_LEAD: C2RustUnnamed_0 = 3;
pub const LXB_ENCODING_DECODE_2022_JP_KATAKANA: C2RustUnnamed_0 = 2;
pub const LXB_ENCODING_DECODE_2022_JP_ROMAN: C2RustUnnamed_0 = 1;
pub const LXB_ENCODING_DECODE_2022_JP_ASCII: C2RustUnnamed_0 = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[inline]
unsafe extern "C" fn lxb_encoding_encode_init(
    mut encode: *mut lxb_encoding_encode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_char_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        encode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_encode_t>() as size_t,
    );
    (*encode).buffer_out = buffer_out;
    (*encode).buffer_length = buffer_length;
    (*encode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_finish(
    mut encode: *mut lxb_encoding_encode_t,
) -> lxb_status_t {
    if (*(*encode).encoding_data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_encoding_encode_iso_2022_jp_eof(encode);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf(
    mut encode: *mut lxb_encoding_encode_t,
) -> *mut lxb_char_t {
    return (*encode).buffer_out;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_set(
    mut encode: *mut lxb_encoding_encode_t,
    mut buffer_out: *mut lxb_char_t,
    mut buffer_length: size_t,
) {
    (*encode).buffer_out = buffer_out;
    (*encode).buffer_length = buffer_length;
    (*encode).buffer_used = 0 as size_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_used_set(
    mut encode: *mut lxb_encoding_encode_t,
    mut buffer_used: size_t,
) {
    (*encode).buffer_used = buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_used(
    mut encode: *mut lxb_encoding_encode_t,
) -> size_t {
    return (*encode).buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_replace_set(
    mut encode: *mut lxb_encoding_encode_t,
    mut replace: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*encode).buffer_out.is_null()) || (*encode).buffer_length < length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    (*encode).replace_to = replace;
    (*encode).replace_len = length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_encode_buf_add_to(
    mut encode: *mut lxb_encoding_encode_t,
    mut data: *mut lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    if (*encode).buffer_used.wrapping_add(length) > (*encode).buffer_length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        (*encode).buffer_out.offset((*encode).buffer_used as isize) as *mut lxb_char_t
            as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        length,
    );
    (*encode).buffer_used = (*encode).buffer_used.wrapping_add(length);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_add_to(
    mut decode: *mut lxb_encoding_decode_t,
    mut data: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    if (*decode).buffer_used.wrapping_add(length) > (*decode).buffer_length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    memcpy(
        (*decode).buffer_out.offset((*decode).buffer_used as isize)
            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_codepoint_t>() as size_t).wrapping_mul(length),
    );
    (*decode).buffer_used = (*decode).buffer_used.wrapping_add(length);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_init(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_codepoint_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        decode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_decode_t>() as size_t,
    );
    (*decode).buffer_out = buffer_out;
    (*decode).buffer_length = buffer_length;
    (*decode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_finish(
    mut decode: *mut lxb_encoding_decode_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if (*decode).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if (*(*decode).encoding_data).encoding as ::core::ffi::c_uint
            == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*decode).u.iso_2022_jp.state
                == LXB_ENCODING_DECODE_2022_JP_ASCII as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        if php_zend_type_core::ptr_is_absent((*decode).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        status = lxb_encoding_decode_buf_add_to(
            decode,
            (*decode).replace_to,
            (*decode).replace_len,
        );
        if status == LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf(
    mut decode: *mut lxb_encoding_decode_t,
) -> *mut lxb_codepoint_t {
    return (*decode).buffer_out;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_set(
    mut decode: *mut lxb_encoding_decode_t,
    mut buffer_out: *mut lxb_codepoint_t,
    mut buffer_length: size_t,
) {
    (*decode).buffer_out = buffer_out;
    (*decode).buffer_length = buffer_length;
    (*decode).buffer_used = 0 as size_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_used_set(
    mut decode: *mut lxb_encoding_decode_t,
    mut buffer_used: size_t,
) {
    (*decode).buffer_used = buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_buf_used(
    mut decode: *mut lxb_encoding_decode_t,
) -> size_t {
    return (*decode).buffer_used;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_replace_set(
    mut decode: *mut lxb_encoding_decode_t,
    mut replace: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent((*decode).buffer_out.is_null()) || (*decode).buffer_length < length {
        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
    }
    (*decode).replace_to = replace;
    (*decode).replace_len = length;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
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
#[inline]
unsafe extern "C" fn lxb_encoding_encode_finish_single(
    mut encode: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
) -> int8_t {
    if (*(*encode).encoding_data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_encoding_encode_iso_2022_jp_eof_single(encode, data, end);
    }
    return 0 as int8_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_init_single(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(encoding_data.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    memset(
        decode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_encoding_decode_t>() as size_t,
    );
    (*decode).encoding_data = encoding_data;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_finish_single(
    mut decode: *mut lxb_encoding_decode_t,
) -> lxb_status_t {
    if (*decode).status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        if (*(*decode).encoding_data).encoding as ::core::ffi::c_uint
            == LXB_ENCODING_ISO_2022_JP as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*decode).u.iso_2022_jp.state
                == LXB_ENCODING_DECODE_2022_JP_ASCII as ::core::ffi::c_int
                    as ::core::ffi::c_uint
        {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_data_call_encode(
    mut encoding_data: *mut lxb_encoding_data_t,
    mut ctx: *mut lxb_encoding_encode_t,
    mut cp: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    return (*encoding_data).encode.expect("non-null function pointer")(ctx, cp, end);
}
#[inline]
unsafe extern "C" fn lxb_encoding_data_call_decode(
    mut encoding_data: *mut lxb_encoding_data_t,
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return (*encoding_data).decode.expect("non-null function pointer")(ctx, data, end);
}
#[inline]
unsafe extern "C" fn lxb_encoding_data_encoding(
    mut data: *mut lxb_encoding_data_t,
) -> lxb_encoding_t {
    return (*data).encoding;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_by_pre_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_encoding_data_t {
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    end = name.offset(length as isize);
    loop {
        match *name as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {}
            _ => {
                break;
            }
        }
        name = name.offset(1);
        if !(name < end) {
            break;
        }
    }
    while name < end {
        match *end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {}
            _ => {
                break;
            }
        }
        end = end.offset(-1);
    }
    if name == end {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_encoding_res_shs_entities as *const lexbor_shs_entry_t,
        name,
        end.offset_from(name) as ::core::ffi::c_long as size_t,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    return (*entry).value as *const lxb_encoding_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_prescan_validate(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> lxb_encoding_t {
    let mut data: *const lxb_encoding_data_t = ::core::ptr::null::<
        lxb_encoding_data_t,
    >();
    data = lxb_encoding_data_by_pre_name(name, length);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_ENCODING_DEFAULT;
    }
    if (*data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_UTF_16BE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*data).encoding as ::core::ffi::c_uint
            == LXB_ENCODING_UTF_16LE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_ENCODING_UTF_8;
    }
    if (*data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_X_USER_DEFINED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return LXB_ENCODING_WINDOWS_1252;
    }
    return (*data).encoding;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_prescan_validate(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_encoding_data_t {
    let mut data: *const lxb_encoding_data_t = ::core::ptr::null::<
        lxb_encoding_data_t,
    >();
    data = lxb_encoding_data_by_pre_name(name, length);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    if (*data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_UTF_16BE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*data).encoding as ::core::ffi::c_uint
            == LXB_ENCODING_UTF_16LE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_encoding_data(LXB_ENCODING_UTF_8);
    }
    if (*data).encoding as ::core::ffi::c_uint
        == LXB_ENCODING_X_USER_DEFINED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return lxb_encoding_data(LXB_ENCODING_WINDOWS_1252);
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_bom_sniff(
    mut begin: *const lxb_char_t,
    mut length: size_t,
) -> lxb_encoding_t {
    if length >= 3 as size_t {
        if *begin.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xef as ::core::ffi::c_int
            && *begin.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xbb as ::core::ffi::c_int
            && *begin.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xbf as ::core::ffi::c_int
        {
            return LXB_ENCODING_UTF_8;
        }
    }
    if length >= 2 as size_t {
        if *begin.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xfe as ::core::ffi::c_int
            && *begin.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xff as ::core::ffi::c_int
        {
            return LXB_ENCODING_UTF_16BE;
        }
        if *begin.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
            && *begin.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xfe as ::core::ffi::c_int
        {
            return LXB_ENCODING_UTF_16LE;
        }
    }
    return LXB_ENCODING_DEFAULT;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_utf_8_skip_bom(
    mut begin: *mut *const lxb_char_t,
    mut length: *mut size_t,
) {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if *length >= 3 as size_t {
        p = *begin;
        if *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xef as ::core::ffi::c_int
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xbb as ::core::ffi::c_int
            && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xbf as ::core::ffi::c_int
        {
            *begin = p.offset(3 as ::core::ffi::c_int as isize);
            *length = (*length).wrapping_sub(3 as size_t);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_utf_16be_skip_bom(
    mut begin: *mut *const lxb_char_t,
    mut length: *mut size_t,
) {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if *length >= 2 as size_t {
        p = *begin;
        if *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xfe as ::core::ffi::c_int
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xff as ::core::ffi::c_int
        {
            *begin = p.offset(2 as ::core::ffi::c_int as isize);
            *length = (*length).wrapping_sub(2 as size_t);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_utf_16le_skip_bom(
    mut begin: *mut *const lxb_char_t,
    mut length: *mut size_t,
) {
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if *length >= 2 as size_t {
        p = *begin;
        if *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0xfe as ::core::ffi::c_int
        {
            *begin = p.offset(2 as ::core::ffi::c_int as isize);
            *length = (*length).wrapping_sub(2 as size_t);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_encoding_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_encoding_res_shs_entities as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    return (*entry).value as *const lxb_encoding_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data(
    mut encoding: lxb_encoding_t,
) -> *const lxb_encoding_data_t {
    if encoding as ::core::ffi::c_uint
        >= LXB_ENCODING_LAST_ENTRY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<lxb_encoding_data_t>();
    }
    return (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
        .offset(encoding as isize) as *const lxb_encoding_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_function(
    mut encoding: lxb_encoding_t,
) -> lxb_encoding_encode_f {
    if encoding as ::core::ffi::c_uint
        >= LXB_ENCODING_LAST_ENTRY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return None;
    }
    return lxb_encoding_res_map[encoding as usize].encode;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_function(
    mut encoding: lxb_encoding_t,
) -> lxb_encoding_decode_f {
    if encoding as ::core::ffi::c_uint
        >= LXB_ENCODING_LAST_ENTRY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return None;
    }
    return lxb_encoding_res_map[encoding as usize].decode;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_init_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_char_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    return lxb_encoding_encode_init(encode, encoding_data, buffer_out, buffer_length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_finish_noi(
    mut encode: *mut lxb_encoding_encode_t,
) -> lxb_status_t {
    return lxb_encoding_encode_finish(encode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_buf_noi(
    mut encode: *mut lxb_encoding_encode_t,
) -> *mut lxb_char_t {
    return lxb_encoding_encode_buf(encode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_buf_set_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut buffer_out: *mut lxb_char_t,
    mut buffer_length: size_t,
) {
    lxb_encoding_encode_buf_set(encode, buffer_out, buffer_length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_buf_used_set_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut buffer_used: size_t,
) {
    lxb_encoding_encode_buf_used_set(encode, buffer_used);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_buf_used_noi(
    mut encode: *mut lxb_encoding_encode_t,
) -> size_t {
    return lxb_encoding_encode_buf_used(encode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_replace_set_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut replace: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_encoding_encode_replace_set(encode, replace, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_buf_add_to_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut data: *mut lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_encoding_encode_buf_add_to(encode, data, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_init_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
    mut buffer_out: *mut lxb_codepoint_t,
    mut buffer_length: size_t,
) -> lxb_status_t {
    return lxb_encoding_decode_init(decode, encoding_data, buffer_out, buffer_length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_finish_noi(
    mut decode: *mut lxb_encoding_decode_t,
) -> lxb_status_t {
    return lxb_encoding_decode_finish(decode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_buf_noi(
    mut decode: *mut lxb_encoding_decode_t,
) -> *mut lxb_codepoint_t {
    return lxb_encoding_decode_buf(decode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_buf_set_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut buffer_out: *mut lxb_codepoint_t,
    mut buffer_length: size_t,
) {
    lxb_encoding_decode_buf_set(decode, buffer_out, buffer_length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_buf_used_set_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut buffer_used: size_t,
) {
    lxb_encoding_decode_buf_used_set(decode, buffer_used);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_buf_used_noi(
    mut decode: *mut lxb_encoding_decode_t,
) -> size_t {
    return lxb_encoding_decode_buf_used(decode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_replace_set_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut replace: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_encoding_decode_replace_set(decode, replace, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_buf_add_to_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut data: *const lxb_codepoint_t,
    mut length: size_t,
) -> lxb_status_t {
    return lxb_encoding_decode_buf_add_to(decode, data, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_init_single_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut encoding_data: *const lxb_encoding_data_t,
) -> lxb_status_t {
    return lxb_encoding_encode_init_single(encode, encoding_data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_finish_single_noi(
    mut encode: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
) -> int8_t {
    return lxb_encoding_encode_finish_single(encode, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_init_single_noi(
    mut decode: *mut lxb_encoding_decode_t,
    mut encoding_data: *const lxb_encoding_data_t,
) -> lxb_status_t {
    return lxb_encoding_decode_init_single(decode, encoding_data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_finish_single_noi(
    mut decode: *mut lxb_encoding_decode_t,
) -> lxb_status_t {
    return lxb_encoding_decode_finish_single(decode);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_by_name_noi(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_encoding_data_t {
    return lxb_encoding_data_by_name(name, length);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_noi(
    mut encoding: lxb_encoding_t,
) -> *const lxb_encoding_data_t {
    return lxb_encoding_data(encoding);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_function_noi(
    mut encoding: lxb_encoding_t,
) -> lxb_encoding_encode_f {
    return lxb_encoding_encode_function(encoding);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_function_noi(
    mut encoding: lxb_encoding_t,
) -> lxb_encoding_decode_f {
    return lxb_encoding_decode_function(encoding);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_call_encode_noi(
    mut encoding_data: *mut lxb_encoding_data_t,
    mut ctx: *mut lxb_encoding_encode_t,
    mut cp: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    return lxb_encoding_data_call_encode(encoding_data, ctx, cp, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_call_decode_noi(
    mut encoding_data: *mut lxb_encoding_data_t,
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return lxb_encoding_data_call_decode(encoding_data, ctx, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_data_encoding_noi(
    mut data: *mut lxb_encoding_data_t,
) -> lxb_encoding_t {
    return lxb_encoding_data_encoding(data);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_encode_t_sizeof() -> size_t {
    return ::core::mem::size_of::<lxb_encoding_encode_t>() as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_t_sizeof() -> size_t {
    return ::core::mem::size_of::<lxb_encoding_decode_t>() as size_t;
}
